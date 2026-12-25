//! Porkbun's DNS through its API v3, with the key pair carried in every call's JSON body as the
//! catalog entry says (`apikey`, `secretapikey`; every call a POST). Read from Porkbun's API
//! reference (OpenAPI 3.145, https://porkbun.com/api/json/v3/spec; https://porkbun.com/llms/dns;
//! https://porkbun.com/llms-full.txt) on 2026-12-21:
//!
//! - `POST /domain/listAll` with `{"domain": name}` lists that one domain when the account holds
//!   it, with `apiAccess` 1 when the domain is opted in to API access, 0 when not;
//! - `POST /dns/retrieve/{domain}` lists the domain's records: `id` (a string), `name` (the full
//!   name), `type`, `content`, `ttl` (a string);
//! - `POST /dns/create/{domain}` takes `name` relative to the domain (blank for the domain
//!   itself), `type`, `content` and `ttl` (the account's minimum, typically 600) and answers the
//!   new `id`; `POST /dns/edit/{domain}/{id}` and `POST /dns/delete/{domain}/{id}` change and
//!   delete one record;
//! - an answer is `{"status": "SUCCESS", …}`, a refusal `{"status": "ERROR", "code", "message"}`,
//!   HTTP 400 for bad keys and bad input (not 401), 403 for a key limited away from the domain,
//!   429 with `Retry-After` when throttled.
//!
//! Porkbun keeps no proxied records here. A CNAME is exclusive at its name (`RECORD_CONFLICT`).
//! A write is saved even when the domain's nameservers point elsewhere (Porkbun warns, and the
//! records are not answered); the zone is said to be listed, not active, for that reason. An
//! error is said in Porkbun's own codes, never with the keys.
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
//! None: the keys are the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "porkbun";
/// The time to live it sets: Porkbun's usual account minimum.
pub const TTL: u64 = 600;

/// Porkbun's codes that mean the keys are refused, or may not reach this domain.
const REFUSALS: [&str; 10] = [
    "API_KEY_REQUIRED",
    "INVALID_API_KEYS_001",
    "INVALID_API_KEYS_002",
    "MISSING_SECRETAPIKEY",
    "INVALID_USER",
    "INVALID_TOKEN",
    "API_ACCESS_DISABLED",
    "DOMAIN_NOT_ALLOWED",
    "INSUFFICIENT_SCOPE",
    "IP_NOT_ALLOWED",
];

const NEXT: &str = "Make a key with the DNS permission, limited to the domain, at porkbun.com/account/api, turn on API access for the domain (Domain Management, the domain's Details, API Access), and connect the key pair again.";

pub struct Porkbun {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Porkbun { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Porkbun {
    /// One call: the answer, or Porkbun's refusal in its own words.
    async fn call(&self, path: &str, body: Value) -> Result<Value, ZoneError> {
        let answer = self
            .api
            .send(Method::POST, path, &[], Body::Json(body))
            .await
            .map_err(ZoneError::Failed)?;
        let json = answer.json();
        if answer.status.is_success() && json["status"] == "SUCCESS" {
            return Ok(json);
        }
        let code = json["code"].as_str().unwrap_or_default();
        let said = match (code, json["message"].as_str()) {
            ("", Some(message)) => message.to_string(),
            (code, Some(message)) => format!("{code} {message}"),
            (code, None) => code.to_string(),
        };
        Err(not_done(
            &self.api,
            &answer,
            &said,
            REFUSALS.contains(&code),
            NEXT,
        ))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let listed = self
                .call("/domain/listAll", json!({ "domain": candidate }))
                .await?;
            let Some(domain) = listed["domains"].as_array().and_then(|domains| {
                domains
                    .iter()
                    .find(|domain| domain["domain"].as_str().map(plain) == Some(candidate.clone()))
            }) else {
                continue;
            };
            let opted_in = match &domain["apiAccess"] {
                Value::Number(number) => number.as_u64() == Some(1),
                Value::String(text) => text == "1",
                other => other.as_bool() == Some(true),
            };
            if !opted_in {
                return Err(ZoneError::Refused(format!(
                    "Porkbun says {candidate} is not opted in to API access. Turn it on in Domain Management, the domain's Details, API Access (or Opt In All Domains at porkbun.com/account/api), then check again."
                )));
            }
            return Ok(Some(Found {
                id: candidate.clone(),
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
                &format!("/dns/retrieve/{}", segment("Porkbun", &zone.id)?),
                json!({}),
            )
            .await?;
        let records = answer["records"]
            .as_array()
            .ok_or_else(|| failed("Porkbun's list of records was not a list."))?;
        let mut out = Vec::new();
        for record in records {
            let record = record_of(record, &zone.name)?;
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
    }

    /// The body Porkbun takes for a record: its name relative to the domain.
    fn body_of(zone: &Found, record: &NewRecord<'_>) -> Result<Value, ZoneError> {
        let name = relative(record.name, &zone.name)
            .ok_or_else(|| failed(format!("{} is not in the zone {}.", record.name, zone.name)))?;
        Ok(json!({ "name": name, "type": record.kind, "content": record.content, "ttl": TTL }))
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let path = format!("/dns/create/{}", segment("Porkbun", &zone.id)?);
        self.call(&path, Self::body_of(zone, &record)?).await?;
        Ok(())
    }

    async fn edit(&self, zone: &Found, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let path = format!(
            "/dns/edit/{}/{}",
            segment("Porkbun", &zone.id)?,
            segment("Porkbun", id)?
        );
        self.call(&path, Self::body_of(zone, &record)?).await?;
        Ok(())
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let path = format!(
            "/dns/delete/{}/{}",
            segment("Porkbun", &zone.id)?,
            segment("Porkbun", id)?
        );
        self.call(&path, json!({})).await?;
        Ok(())
    }
}

impl Adapter for Porkbun {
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
        Box::pin(self.edit(zone, id, record))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.remove(zone, id))
    }
}

/// A record as Porkbun answers it: its id a string (a number on create only), its name full.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("Porkbun answered a record without its {field}.")))
    };
    let id = match &value["id"] {
        Value::Number(number) => number.to_string(),
        other => other
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed("Porkbun answered a record without its id."))?,
    };
    Ok(Record {
        id: segment("Porkbun", &id)?,
        kind: text("type")?.to_ascii_uppercase(),
        name: absolute(&text("name")?, zone),
        content: text("content")?,
        proxied: false,
    })
}
