//! Cloudflare's DNS through its API v4, with the API token the operator made from Cloudflare's
//! "Edit zone DNS" template, sent as the catalog entry says (a bearer token) to its base. Read
//! from Cloudflare's API reference on 2026-12-21:
//!
//! - `GET /zones?name=` lists the zones the token reaches by name (`name` matches exactly)
//!   (https://developers.cloudflare.com/api/resources/zones/methods/list/);
//! - `GET /zones/{zone}/dns_records?name=` lists a name's records (`name` is the alias of
//!   `name.exact`, case-insensitive; the full name, in Punycode)
//!   (https://developers.cloudflare.com/api/resources/dns/subresources/records/methods/list/);
//! - `POST /zones/{zone}/dns_records`, `PUT /zones/{zone}/dns_records/{id}` (overwrite) and
//!   `DELETE /zones/{zone}/dns_records/{id}`, with `type`, `name`, `content`, `ttl` (1 is
//!   automatic) and `proxied`
//!   (https://developers.cloudflare.com/api/resources/dns/subresources/records/methods/create/,
//!   `.../methods/update/`, `.../methods/delete/`);
//! - every answer is `{success, errors: [{code, message}], messages, result}`.
//!
//! A/AAAA records cannot share a name with a CNAME there, so a CNAME is deleted before an address
//! takes its name. Not confirmed by the reference: whether a token from that template alone (DNS
//! Write on one zone) may list its zone, which `GET /zones` documents under Zone Read; a refusal
//! there says to add Zone › Zone › Read. An error is said in Cloudflare's own words and codes,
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

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{Found, NewRecord, Record, ZoneError, plain, segment, zone_candidates};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "cloudflare";

/// What to do when Cloudflare refuses the token.
const NEXT: &str = "Make one from the \"Edit zone DNS\" template with Zone › Zone › Read added, limited to the domain, at dash.cloudflare.com/profile/api-tokens, and connect it again.";

/// Cloudflare's API, as one token reaches it.
pub struct Cloudflare {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Cloudflare { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Cloudflare {
    /// One call: its `result`, or Cloudflare's refusal in its own words.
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
        let json = answer.json();
        if !answer.status.is_success() || json["success"] != Value::Bool(true) {
            return Err(not_done(&self.api, &answer, &errors_of(&json), false, NEXT));
        }
        Ok(json["result"].clone())
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let result = self
                .call(
                    Method::GET,
                    "/zones",
                    &[("name", candidate.as_str()), ("per_page", "5")],
                    None,
                )
                .await
                .map_err(|error| match error {
                    ZoneError::Refused(message) => ZoneError::Refused(format!(
                        "{message} Listing its zones takes Zone › Zone › Read beside Zone › DNS › Edit."
                    )),
                    other => other,
                })?;
            let zones = result
                .as_array()
                .ok_or_else(|| failed("Cloudflare's list of zones was not a list."))?;
            if let Some(zone) = zones.iter().find(|zone| {
                zone["name"].as_str().map(plain).as_deref() == Some(candidate.as_str())
            }) {
                return Ok(Some(Found {
                    id: id_of(zone)?,
                    name: candidate,
                    // Cloudflare's own words: `active`, `pending` (its nameservers not yet set),
                    // `initializing`, `moved`.
                    status: zone["status"].as_str().unwrap_or("unknown").to_string(),
                }));
            }
        }
        Ok(None)
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let result = self
            .call(
                Method::GET,
                &format!("/zones/{}/dns_records", segment("Cloudflare", &zone.id)?),
                &[("name", name.as_str()), ("per_page", "100")],
                None,
            )
            .await?;
        let records = result
            .as_array()
            .ok_or_else(|| failed("Cloudflare's list of records was not a list."))?;
        records
            .iter()
            .map(record_of)
            // `name` is an exact match there; this holds the answer to it.
            .filter(|record| match record {
                Ok(record) => record.name == name,
                Err(_) => true,
            })
            .collect()
    }

    async fn write(
        &self,
        method: Method,
        zone: &Found,
        id: Option<&str>,
        record: Option<NewRecord<'_>>,
    ) -> Result<(), ZoneError> {
        let mut path = format!("/zones/{}/dns_records", segment("Cloudflare", &zone.id)?);
        if let Some(id) = id {
            path.push('/');
            path.push_str(&segment("Cloudflare", id)?);
        }
        let result = self
            .call(method, &path, &[], record.map(|record| body_of(&record)))
            .await?;
        if record.is_some() {
            record_of(&result)?;
        }
        Ok(())
    }
}

impl Adapter for Cloudflare {
    fn find<'a>(&'a self, name: &'a str) -> Pending<'a, Option<Found>> {
        Box::pin(self.find_zone(name))
    }

    fn records<'a>(&'a self, zone: &'a Found, name: &'a str) -> Pending<'a, Vec<Record>> {
        Box::pin(self.list(zone, name))
    }

    fn create<'a>(&'a self, zone: &'a Found, record: NewRecord<'a>) -> Pending<'a, ()> {
        Box::pin(self.write(Method::POST, zone, None, Some(record)))
    }

    fn overwrite<'a>(
        &'a self,
        zone: &'a Found,
        id: &'a str,
        record: NewRecord<'a>,
    ) -> Pending<'a, ()> {
        Box::pin(self.write(Method::PUT, zone, Some(id), Some(record)))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.write(Method::DELETE, zone, Some(id), None))
    }
}

/// A record as Cloudflare takes it: DNS only, automatic time to live.
fn body_of(record: &NewRecord<'_>) -> Value {
    json!({
        "type": record.kind,
        "name": record.name,
        "content": record.content,
        "ttl": 1,
        "proxied": false,
    })
}

/// Cloudflare's errors, as `code message; code message`, or nothing.
fn errors_of(answer: &Value) -> String {
    answer["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|error| {
            let message = error["message"].as_str().unwrap_or("no message");
            match error["code"].as_u64() {
                Some(code) => format!("{code} {message}"),
                None => message.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn id_of(value: &Value) -> Result<String, ZoneError> {
    let id = value["id"]
        .as_str()
        .ok_or_else(|| failed("Cloudflare answered something without an id."))?;
    segment("Cloudflare", id)
}

fn record_of(value: &Value) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("Cloudflare answered a record without its {field}.")))
    };
    Ok(Record {
        id: id_of(value)?,
        kind: text("type")?.to_ascii_uppercase(),
        name: plain(&text("name")?),
        content: text("content")?,
        proxied: value["proxied"].as_bool().unwrap_or(false),
    })
}
