//! Hetzner's DNS through the Hetzner Cloud API (zones in a Hetzner Console project), with the
//! project's token sent as the catalog entry says (a bearer token). Read from Hetzner's API
//! reference (the OpenAPI file https://docs.hetzner.cloud/cloud.spec.json, rendered at
//! https://docs.hetzner.cloud/reference/cloud; https://docs.hetzner.com/networking/dns/) on
//! 2026-12-21:
//!
//! - `GET /zones?name=` finds a zone by its exact name: `id` (a number), `mode` (`primary` or
//!   `secondary`), `authoritative_nameservers.delegation_status` (`valid`, `invalid`, `lame`,
//!   `unregistered`, `partially-valid`, `unknown`);
//! - records are record sets, named relative to the zone (`@` for the zone itself) and a type:
//!   `GET /zones/{zone}/rrsets?name=` lists a name's sets, each with `records: [{value}]`;
//! - `POST /zones/{zone}/rrsets/{name}/{type}/actions/add_records` adds values (making the set
//!   when it has none), `.../set_records` overwrites them, `.../remove_records` removes them
//!   (deleting the set when it is left empty); each answers an action (`running`, `success`,
//!   `error`) that is waited upon at `GET /actions/{id}` before the change counts as made;
//! - a refusal is `{"error": {"code", "message", "details"}}`: 401 `unauthorized`, 403
//!   `forbidden` (a Read token), 422 `incorrect_zone_mode` on a secondary zone, 423 `locked`,
//!   429 `rate_limit_exceeded` (3,600 an hour a project).
//!
//! A record's id here is its set's type and value (`value_id`). Hetzner has no proxied records;
//! a CNAME cannot share a name with another record. An error is said in Hetzner's own codes,
//! never with the token.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`open`], for `super::ADAPTERS`.
//!
//! # Settings
//!
//! None: the token is the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use std::time::Duration;

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{
    ACTIVE, Found, LISTED, NewRecord, Record, ZoneError, absolute, of_value_id, plain, relative,
    segment, value_id, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "hetzner";
/// How often an action is asked after, and how many times, before the hub stops waiting.
const POLL: Duration = Duration::from_millis(250);
const POLLS: u32 = 40;

const NEXT: &str = "Make an API token with Read & Write in the Hetzner Console project that holds the zone (Security, API tokens) and connect it again.";

pub struct Hetzner {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Hetzner { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Hetzner {
    /// One call: the answer, or Hetzner's refusal in its own words.
    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Value, ZoneError> {
        let answer = self
            .api
            .send(method, path, query, body.map_or(Body::Empty, Body::Json))
            .await
            .map_err(ZoneError::Failed)?;
        if answer.status.is_success() {
            return Ok(answer.json());
        }
        Err(self.refusal(&answer))
    }

    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = [
            json["error"]["code"].as_str(),
            json["error"]["message"].as_str(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let answer = self
                .call(Method::GET, "/zones", &[("name", candidate.as_str())], None)
                .await?;
            let Some(zone) = answer["zones"].as_array().and_then(|zones| {
                zones
                    .iter()
                    .find(|zone| zone["name"].as_str().map(plain) == Some(candidate.clone()))
            }) else {
                continue;
            };
            if zone["mode"] == "secondary" {
                return Err(failed(format!(
                    "Hetzner keeps {candidate} as a secondary zone, copied from other nameservers: its records are changed there, not through Hetzner's API."
                )));
            }
            let id = zone["id"]
                .as_u64()
                .ok_or_else(|| failed("Hetzner answered a zone without its id."))?;
            let status = match zone["authoritative_nameservers"]["delegation_status"].as_str() {
                Some("valid") => ACTIVE.to_string(),
                None | Some("unknown") => LISTED.to_string(),
                Some(other) => format!("delegation {other}"),
            };
            return Ok(Some(Found {
                id: id.to_string(),
                name: candidate,
                status,
            }));
        }
        Ok(None)
    }

    /// A name relative to the zone, as Hetzner names a set: `@` for the zone itself.
    fn set_name(zone: &Found, name: &str) -> Result<String, ZoneError> {
        match relative(name, &zone.name) {
            Some(name) if name.is_empty() => Ok("@".into()),
            Some(name) => Ok(name),
            None => Err(failed(format!("{name} is not in the zone {}.", zone.name))),
        }
    }

    /// The values of the set `kind` at `name`; empty when there is none.
    async fn values(&self, zone: &Found, name: &str, kind: &str) -> Result<Vec<String>, ZoneError> {
        Ok(self
            .list(zone, name)
            .await?
            .into_iter()
            .filter(|record| record.kind == kind)
            .map(|record| record.content)
            .collect())
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let set = Self::set_name(zone, name)?;
        let path = format!("/zones/{}/rrsets", segment("Hetzner", &zone.id)?);
        let answer = self
            .call(
                Method::GET,
                &path,
                &[("name", set.as_str()), ("per_page", "50")],
                None,
            )
            .await?;
        let sets = answer["rrsets"]
            .as_array()
            .ok_or_else(|| failed("Hetzner's list of record sets was not a list."))?;
        let name = plain(name);
        let mut out = Vec::new();
        for set in sets {
            let (Some(set_name), Some(kind)) = (set["name"].as_str(), set["type"].as_str()) else {
                return Err(failed(
                    "Hetzner answered a record set without its name or type.",
                ));
            };
            if absolute(set_name, &zone.name) != name {
                continue;
            }
            for record in set["records"].as_array().into_iter().flatten() {
                let value = record["value"]
                    .as_str()
                    .ok_or_else(|| failed("Hetzner answered a record without its value."))?;
                out.push(Record {
                    id: value_id(&name, kind, value),
                    kind: kind.to_ascii_uppercase(),
                    name: name.clone(),
                    content: value.to_string(),
                    proxied: false,
                });
            }
        }
        Ok(out)
    }

    /// One action on the set `kind` at `name`, waited upon until Hetzner says it is done.
    async fn act(
        &self,
        zone: &Found,
        name: &str,
        kind: &str,
        action: &str,
        values: &[String],
    ) -> Result<(), ZoneError> {
        let path = format!(
            "/zones/{}/rrsets/{}/{}/actions/{action}",
            segment("Hetzner", &zone.id)?,
            segment("Hetzner", &Self::set_name(zone, name)?)?,
            segment("Hetzner", kind)?
        );
        let records: Vec<Value> = values
            .iter()
            .map(|value| json!({ "value": value }))
            .collect();
        let answer = self
            .call(
                Method::POST,
                &path,
                &[],
                Some(json!({ "records": records })),
            )
            .await?;
        self.wait(&answer["action"]).await
    }

    /// An action Hetzner started, asked after until it succeeds or fails.
    async fn wait(&self, action: &Value) -> Result<(), ZoneError> {
        let mut action = action.clone();
        for _ in 0..POLLS {
            match action["status"].as_str() {
                Some("success") => return Ok(()),
                Some("error") => {
                    let said = [
                        action["error"]["code"].as_str(),
                        action["error"]["message"].as_str(),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ");
                    return Err(failed(self.api.scrub(&format!(
                        "Hetzner's {} did not finish: {said}.",
                        action["command"].as_str().unwrap_or("change")
                    ))));
                }
                _ => {}
            }
            let id = action["id"]
                .as_u64()
                .ok_or_else(|| failed("Hetzner answered a change without its action."))?;
            tokio::time::sleep(POLL).await;
            action = self
                .call(Method::GET, &format!("/actions/{id}"), &[], None)
                .await?["action"]
                .clone();
        }
        Err(failed(
            "Hetzner had not finished the change after ten seconds; read the records again to see whether it was made.",
        ))
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let values = [record.content.to_string()];
        self.act(zone, record.name, record.kind, "add_records", &values)
            .await
    }

    async fn replace(
        &self,
        zone: &Found,
        id: &str,
        record: NewRecord<'_>,
    ) -> Result<(), ZoneError> {
        let (_, _, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to change."))?;
        let mut values: Vec<String> = self
            .values(zone, record.name, record.kind)
            .await?
            .into_iter()
            .filter(|value| value != old && value != record.content)
            .collect();
        values.push(record.content.to_string());
        self.act(zone, record.name, record.kind, "set_records", &values)
            .await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let (name, kind, value) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to delete."))?;
        self.act(zone, name, kind, "remove_records", &[value.to_string()])
            .await
    }
}

impl Adapter for Hetzner {
    fn find<'a>(&'a self, name: &'a str) -> Pending<'a, Option<Found>> {
        Box::pin(self.find_zone(name))
    }

    fn records<'a>(&'a self, zone: &'a Found, name: &'a str) -> Pending<'a, Vec<Record>> {
        Box::pin(self.list(zone, name))
    }

    fn create<'a>(&'a self, zone: &'a Found, record: NewRecord<'a>) -> Pending<'a, ()> {
        Box::pin(self.add(zone, record))
    }

    fn overwrite<'a>(
        &'a self,
        zone: &'a Found,
        id: &'a str,
        record: NewRecord<'a>,
    ) -> Pending<'a, ()> {
        Box::pin(self.replace(zone, id, record))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.remove(zone, id))
    }
}
