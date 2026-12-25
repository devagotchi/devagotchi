//! IONOS's hosting DNS through its DNS API v1, with the key sent as the catalog entry says
//! (`X-API-Key: {public_prefix}.{secret}`). Read from IONOS's DNS API (the OpenAPI file
//! https://developer.hosting.ionos.com/assets/kms-swagger-specs/dns.yaml, version 1.0.2, which
//! https://developer.hosting.ionos.com/docs/dns renders; the getting-started page,
//! https://developer.hosting.ionos.com/docs/getstarted) on 2026-12-21:
//!
//! - `GET /v1/zones` lists the account's zones: `id`, `name`, `type` (`NATIVE` or `SLAVE`);
//! - `GET /v1/zones/{zone}?recordName=` answers the zone with its records at that full name:
//!   `id`, `name` (the full name), `type`, `content`, `ttl`, `prio`, `disabled`;
//! - `POST /v1/zones/{zone}/records` takes a list of records (full `name`, `type`, `content`,
//!   `ttl`, 3600 recommended, `prio`, `disabled`) and answers 201 with them;
//!   `PUT /v1/zones/{zone}/records/{id}` changes one record's `content`, `ttl`, `prio` and
//!   `disabled` (never its name or type); `DELETE /v1/zones/{zone}/records/{id}` answers 200;
//! - a refusal is a list of `{code, message}` (`UNAUTHORIZED` at 401, `INVALID_RECORD` at 400,
//!   `RECORD_NOT_FOUND` at 404), and 429 `{"message": "API rate limit exceeded"}` past 1,200
//!   calls an hour a key.
//!
//! IONOS has no proxied records; a CNAME cannot share a name with another record. A record IONOS
//! disabled (for a conflict with one of its services) is read like any other. A secondary
//! (`SLAVE`) zone's records are changed where it is copied from. The zone's state is not
//! answered, so it is said to be listed. An error is said in IONOS's own codes, never with the
//! key.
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
//! None: the key is the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{Found, LISTED, NewRecord, Record, ZoneError, plain, segment, zone_candidates};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "ionos";
/// The time to live it sets: what IONOS recommends.
pub const TTL: u64 = 3600;

const NEXT: &str = "Sign up for API access to Hosting Services on the IONOS account, make a key at developer.hosting.ionos.com/keys, and connect its public prefix and secret again.";

pub struct Ionos {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Ionos { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Ionos {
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

    /// IONOS's refusal in its own words: a list of `{code, message}`, or one `{message}`.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let one = |error: &Value| {
            [error["code"].as_str(), error["message"].as_str()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let said = match &json {
            Value::Array(errors) => errors.iter().map(one).collect::<Vec<_>>().join("; "),
            other => one(other),
        };
        not_done(&self.api, answer, &said, false, NEXT)
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let zones = self.call(Method::GET, "/v1/zones", &[], None).await?;
        let zones = zones
            .as_array()
            .ok_or_else(|| failed("IONOS's list of zones was not a list."))?;
        for candidate in zone_candidates(&plain(name)) {
            let Some(zone) = zones
                .iter()
                .find(|zone| zone["name"].as_str().map(plain) == Some(candidate.clone()))
            else {
                continue;
            };
            if zone["type"] == "SLAVE" {
                return Err(failed(format!(
                    "IONOS keeps {candidate} as a secondary zone: its records are changed where it is copied from."
                )));
            }
            let id = zone["id"]
                .as_str()
                .ok_or_else(|| failed("IONOS answered a zone without its id."))?;
            return Ok(Some(Found {
                id: segment("IONOS", id)?,
                name: candidate,
                status: LISTED.into(),
            }));
        }
        Ok(None)
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let answer = self
            .call(
                Method::GET,
                &format!("/v1/zones/{}", segment("IONOS", &zone.id)?),
                &[("recordName", name.as_str())],
                None,
            )
            .await?;
        let mut out = Vec::new();
        for record in answer["records"].as_array().into_iter().flatten() {
            let text = |field: &str| {
                record[field]
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| failed(format!("IONOS answered a record without its {field}.")))
            };
            let record = Record {
                id: segment("IONOS", &text("id")?)?,
                kind: text("type")?.to_ascii_uppercase(),
                name: plain(&text("name")?),
                content: text("content")?,
                proxied: false,
            };
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = plain(record.name);
        let body = json!([{ "name": name, "type": record.kind,
            "content": record.content, "ttl": TTL, "prio": 0, "disabled": false }]);
        let made = self
            .call(
                Method::POST,
                &format!("/v1/zones/{}/records", segment("IONOS", &zone.id)?),
                &[],
                Some(body),
            )
            .await?;
        // IONOS answers the records it made: an answer without this one made nothing.
        let held = made.as_array().into_iter().flatten().any(|made| {
            made["name"].as_str().map(plain).as_deref() == Some(name.as_str())
                && made["content"] == record.content
        });
        if held {
            Ok(())
        } else {
            Err(failed(format!(
                "IONOS answered 201 but listed no {} {} at {name} among the records it made.",
                record.kind, record.content
            )))
        }
    }

    async fn change(&self, zone: &Found, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let body = json!({ "content": record.content, "ttl": TTL, "prio": 0, "disabled": false });
        self.call(Method::PUT, &self.record_path(zone, id)?, &[], Some(body))
            .await?;
        Ok(())
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        self.call(Method::DELETE, &self.record_path(zone, id)?, &[], None)
            .await?;
        Ok(())
    }

    fn record_path(&self, zone: &Found, id: &str) -> Result<String, ZoneError> {
        Ok(format!(
            "/v1/zones/{}/records/{}",
            segment("IONOS", &zone.id)?,
            segment("IONOS", id)?
        ))
    }
}

impl Adapter for Ionos {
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
        Box::pin(self.change(zone, id, record))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.remove(zone, id))
    }
}
