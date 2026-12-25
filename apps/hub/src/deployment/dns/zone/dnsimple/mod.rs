//! DNSimple's zones through its API v2, with an account access token sent as the catalog entry
//! says (a bearer token), every path under the account the token names. Read on 2026-12-23 from
//! DNSimple's API reference (https://developer.dnsimple.com/v2/, its OpenAPI file
//! https://developer.dnsimple.com/v2/openapi.json, https://developer.dnsimple.com/v2/identity/,
//! https://developer.dnsimple.com/v2/zones/, https://developer.dnsimple.com/v2/zones/records/)
//! and its help pages (https://support.dnsimple.com/articles/api-access-token/,
//! https://support.dnsimple.com/articles/api-access-token-permissions/,
//! https://support.dnsimple.com/articles/api-rate-limit/,
//! https://support.dnsimple.com/articles/cname-record/,
//! https://support.dnsimple.com/articles/txt-record-format/):
//!
//! - `GET /v2/whoami` answers `data.account` (its `id`) for an account token and `data.user`
//!   for a user token; the account id is in every other path, "even when you use an account
//!   token";
//! - `GET /v2/{account}/zones/{zone}` (the zone's name or id) answers the zone (`name`,
//!   `active`: whether DNS services are active for it, `secondary`), 404 when the account has
//!   none;
//! - `GET /v2/{account}/zones/{zone}/records` lists records (`name` "equal to given string",
//!   `type`), each `id` (a number), `name` relative to the zone (empty for the zone itself),
//!   `type`, `content`, `ttl`; 30 a page by default, `per_page` at most 100, `page`, and a
//!   `pagination` object (`current_page`, `per_page`, `total_entries`, `total_pages`);
//! - `POST .../records` (`name`, `type`, `content`; `ttl` 3600 by default) answers 201,
//!   `PATCH .../records/{id}` (any of its fields) 200, `DELETE` 204;
//! - an error is `{"message"}` and, for a 400, `errors` by field: 401 "Authentication failed",
//!   403 "Permission Denied. Required Scope: zones:{zone_name}:write." for a scoped token, 402
//!   for an account not in good standing, 404 "Not Found"; 429 past 2,400 calls an hour per
//!   account ("quota exceeded") or after too many failed authentications (up to an hour), with
//!   `Retry-After`, `X-RateLimit-Limit`, `X-RateLimit-Remaining` and `X-RateLimit-Reset`.
//!
//! A TXT record is sent as its plain text: DNSimple quotes it, escapes quotes in it and splits
//! it into 255-character strings; `Record.content` is what the API answers. A CNAME cannot share
//! its name with another record. Records are made with DNSimple's default TTL and an overwrite
//! changes only the content. DNSimple has no proxied records; an ALIAS or URL record is read as
//! its type and left alone. Not confirmed by the docs: that the API refuses a record beside a
//! CNAME (and in what words), whether a TXT value is answered quoted, and how an empty `name`
//! filters (the zone itself is read without the filter, every page). DNSimple does not say
//! whether the registrar delegates to a zone, so an active zone is said to be listed, one whose
//! DNS services are off [`INACTIVE`]. Never the token in an error.
//!
//! # Owns
//!
//! The token's account id, asked once per opened adapter.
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

use std::sync::Mutex;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "dnsimple";
/// A zone's state when DNSimple says its DNS services are not active (its records not served).
pub const INACTIVE: &str = "inactive";
/// The most records a page holds.
const PER_PAGE: &str = "100";
/// The most pages read of one list.
const PAGES: u64 = 100;

const NEXT: &str = "Make an account access token in DNSimple (the account's API & Access: a scoped token with Zones: Full access, or a classic token) and connect it again.";

pub struct Dnsimple {
    api: Vendor,
    /// The token's account id, once `/v2/whoami` has said it.
    account: Mutex<Option<String>>,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Dnsimple {
        api,
        account: Mutex::new(None),
    })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// The words of a 400's `errors`, by field: `{"content": ["is invalid"]}` or
/// `{"content": {"errors": ["is invalid"]}}`.
fn field_errors(errors: &Value) -> String {
    let Some(errors) = errors.as_object() else {
        return String::new();
    };
    let mut out = Vec::new();
    for (field, why) in errors {
        let list = why.as_array().or_else(|| why["errors"].as_array());
        let words: Vec<&str> = list
            .map(|items| items.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if !words.is_empty() {
            out.push(format!("{field}: {}", words.join(", ")));
        }
    }
    out.join("; ")
}

impl Dnsimple {
    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Answer, ZoneError> {
        self.api
            .send(method, path, query, body.map_or(Body::Empty, Body::Json))
            .await
            .map_err(ZoneError::Failed)
    }

    /// DNSimple's refusal in its own words: its `message`, and a 400's `errors` by field.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let mut said = json["message"].as_str().unwrap_or_default().to_string();
        let fields = field_errors(&json["errors"]);
        if !fields.is_empty() {
            said = format!("{said} ({fields})");
        }
        not_done(&self.api, answer, said.trim(), false, NEXT)
    }

    /// The token's account id: asked of `/v2/whoami` once.
    async fn account(&self) -> Result<String, ZoneError> {
        if let Some(id) = self.account.lock().expect("account lock").clone() {
            return Ok(id);
        }
        let answer = self.call(Method::GET, "/v2/whoami", &[], None).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let data = &json["data"];
        let Some(id) = data["account"]["id"].as_u64() else {
            if data["user"].is_object() {
                return Err(ZoneError::Refused(format!(
                    "{} took the token as a user's, not an account's: the hub works in the one account an account token names. {NEXT}",
                    self.api.name()
                )));
            }
            return Err(failed("DNSimple's whoami named no account."));
        };
        let id = id.to_string();
        *self.account.lock().expect("account lock") = Some(id.clone());
        Ok(id)
    }

    /// The account's zones' path.
    async fn zones(&self) -> Result<String, ZoneError> {
        let account = self.account().await?;
        Ok(format!("/v2/{}/zones", segment(self.api.name(), &account)?))
    }

    async fn records_path(&self, zone: &Found) -> Result<String, ZoneError> {
        Ok(format!(
            "{}/{}/records",
            self.zones().await?,
            segment(self.api.name(), &zone.id)?
        ))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let zones = self.zones().await?;
        for candidate in zone_candidates(&plain(name)) {
            let path = format!("{zones}/{}", segment(self.api.name(), &candidate)?);
            let answer = self.call(Method::GET, &path, &[], None).await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let zone = &json["data"];
            let held = zone["name"]
                .as_str()
                .ok_or_else(|| failed("DNSimple answered a zone without its name."))?;
            if plain(held) != candidate {
                continue;
            }
            let status = match zone["active"].as_bool() {
                Some(true) => LISTED,
                Some(false) => INACTIVE,
                None => {
                    return Err(failed(
                        "DNSimple answered a zone without saying whether it is active.",
                    ));
                }
            };
            return Ok(Some(Found {
                id: candidate.clone(),
                name: candidate,
                status: status.into(),
            }));
        }
        Ok(None)
    }

    /// Every record at exactly `name`, every page read.
    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let sub = relative(&name, &zone.name)
            .ok_or_else(|| failed(format!("{name} is not in the zone {}.", zone.name)))?;
        let path = self.records_path(zone).await?;
        let mut out = Vec::new();
        for page in 1..=PAGES {
            let page_number = page.to_string();
            let mut query = vec![("per_page", PER_PAGE), ("page", page_number.as_str())];
            if !sub.is_empty() {
                query.push(("name", sub.as_str()));
            }
            let answer = self.call(Method::GET, &path, &query, None).await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let records = json["data"]
                .as_array()
                .ok_or_else(|| failed("DNSimple's list of records was not a list."))?;
            for record in records {
                let record = record_of(record, &zone.name)?;
                if record.name == name {
                    out.push(record);
                }
            }
            let pages = json["pagination"]["total_pages"]
                .as_u64()
                .ok_or_else(|| failed("DNSimple's list of records came without its pages."))?;
            if page >= pages {
                return Ok(out);
            }
        }
        Err(failed(format!(
            "DNSimple answered more than {PAGES} pages of records."
        )))
    }

    async fn write(
        &self,
        method: Method,
        zone: &Found,
        id: Option<&str>,
        body: Option<Value>,
    ) -> Result<(), ZoneError> {
        let mut path = self.records_path(zone).await?;
        if let Some(id) = id {
            path.push('/');
            path.push_str(&segment(self.api.name(), id)?);
        }
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = relative(record.name, &zone.name)
            .ok_or_else(|| failed(format!("{} is not in the zone {}.", record.name, zone.name)))?;
        let body = json!({ "name": name, "type": record.kind, "content": record.content });
        self.write(Method::POST, zone, None, Some(body)).await
    }
}

impl Adapter for Dnsimple {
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
        let body = json!({ "content": record.content });
        Box::pin(self.write(Method::PATCH, zone, Some(id), Some(body)))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.write(Method::DELETE, zone, Some(id), None))
    }
}

/// A record as DNSimple answers it: a number for its id, its name relative to the zone.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("DNSimple answered a record without its {field}.")))
    };
    let id = value["id"]
        .as_u64()
        .ok_or_else(|| failed("DNSimple answered a record without its id."))?;
    Ok(Record {
        id: id.to_string(),
        kind: text("type")?.to_ascii_uppercase(),
        name: absolute(&text("name")?, zone),
        content: text("content")?,
        proxied: false,
    })
}
