//! Vultr DNS through Vultr's API v2, with a personal API key sent as the catalog entry says (a
//! bearer token). Vultr's API reference (https://www.vultr.com/api/) answers an automated reader
//! with a browser check, so it was read on 2026-12-23 as Vultr publishes it in its own repository
//! (https://github.com/vultr/vultr-mcp, `openapi.json`, taken from vultr.com/api on 2026-11-10),
//! beside Vultr's Go client (https://github.com/vultr/govultr, `domain.go`, `domain_record.go`,
//! `govultr.go`) and its DNS and API pages (https://docs.vultr.com/products/network/dns/,
//! https://docs.vultr.com/support/platform/api/what-rate-limits-apply-to-the-vultr-api.md):
//!
//! - `GET /v2/domains/{dns-domain}` answers `{"domain": {"domain", "date_created", "dns_sec"}}`
//!   when the account holds it, 404 when not;
//! - `GET /v2/domains/{dns-domain}/records?name=&per_page=&cursor=` lists the records (`records`,
//!   each with a string `id`, its `type`, `name` and `data`), `name` filtering by the name relative
//!   to the domain (empty for the domain itself), `per_page` at most 500, the next page's cursor in
//!   `meta.links.next` (empty on the last);
//! - `POST /v2/domains/{dns-domain}/records` (`name`, `type`, `data`) answers 201 with the record,
//!   `PATCH /v2/domains/{dns-domain}/records/{record-id}` (the fields to change; the rest keep
//!   their values) 204, `DELETE` 204;
//! - a 4xx answer is a JSON object with an `error` text (govultr reads `error` and `status`): 401
//!   without valid credentials, 403 not allowed, 404 nothing found, 429 past 30 calls a second per
//!   IP address, with `Retry-After`.
//!
//! Not confirmed (the entry's gaps): the words of each refusal; what a call from an address the
//! key's Access Control List does not allow is answered (a 401 or 403 is said as a refusal whose
//! next step names the list); what is answered for a record beside a CNAME; the default TTL a
//! record created without one gets (none is sent, so Vultr's default applies); whether TXT data
//! is quoted (it is sent plain). Vultr has no proxied records, and says nothing of a domain's
//! state, so the zone is said to be listed. An error is said in Vultr's own words, never with the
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

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "vultr";
/// The most items Vultr answers a page.
const PER_PAGE: &str = "500";
/// The most pages read of one name's records, so a list that never ends is an error.
const MAX_PAGES: usize = 100;

const NEXT: &str = "Make a personal API key in the Vultr Console (your user name, Manage User, API Access), make sure its Access Control List allows this server's address, and connect it again.";

pub struct Vultr {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Vultr { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Vultr {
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

    /// Vultr's refusal in its own words: the answer's `error`.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = json["error"].as_str().unwrap_or_default();
        not_done(&self.api, answer, said, false, NEXT)
    }

    fn domain_path(name: &str) -> Result<String, ZoneError> {
        Ok(format!("/v2/domains/{}", segment("Vultr", name)?))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let answer = self
                .call(Method::GET, &Self::domain_path(&candidate)?, &[], None)
                .await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let Some(held) = json["domain"]["domain"].as_str().map(plain) else {
                return Err(failed("Vultr answered a domain without its name."));
            };
            if held != candidate {
                return Err(failed(format!(
                    "Vultr answered the domain {held} when asked for {candidate}."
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

    fn records_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!("{}/records", Self::domain_path(&zone.id)?))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let Some(filter) = relative(&name, &zone.name) else {
            return Err(failed(format!("{name} is not in the zone {}.", zone.name)));
        };
        let path = Self::records_path(zone)?;
        let mut out = Vec::new();
        let mut cursor = String::new();
        for _ in 0..MAX_PAGES {
            let mut query = vec![("name", filter.as_str()), ("per_page", PER_PAGE)];
            if !cursor.is_empty() {
                query.push(("cursor", cursor.as_str()));
            }
            let answer = self.call(Method::GET, &path, &query, None).await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let records = json["records"]
                .as_array()
                .ok_or_else(|| failed("Vultr's list of records was not a list."))?;
            for record in records {
                let record = record_of(record, &zone.name)?;
                if record.name == name {
                    out.push(record);
                }
            }
            match json["meta"]["links"]["next"].as_str() {
                Some("") | None => return Ok(out),
                Some(next) => cursor = next.to_string(),
            }
        }
        Err(failed(format!(
            "Vultr's list of records at {name} ran past {MAX_PAGES} pages."
        )))
    }

    /// The record's name as Vultr takes it: relative to the domain, empty for the domain itself.
    fn name_of(zone: &Found, record: &NewRecord<'_>) -> Result<String, ZoneError> {
        relative(record.name, &zone.name)
            .ok_or_else(|| failed(format!("{} is not in the zone {}.", record.name, zone.name)))
    }

    async fn write(
        &self,
        method: Method,
        zone: &Found,
        id: Option<&str>,
        body: Option<Value>,
    ) -> Result<(), ZoneError> {
        let mut path = Self::records_path(zone)?;
        if let Some(id) = id {
            path.push('/');
            path.push_str(&segment("Vultr", id)?);
        }
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = Self::name_of(zone, &record)?;
        let body = json!({ "name": name, "type": record.kind, "data": record.content });
        self.write(Method::POST, zone, None, Some(body)).await
    }

    async fn change(&self, zone: &Found, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = Self::name_of(zone, &record)?;
        let body = json!({ "name": name, "data": record.content });
        self.write(Method::PATCH, zone, Some(id), Some(body)).await
    }
}

impl Adapter for Vultr {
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
        Box::pin(self.write(Method::DELETE, zone, Some(id), None))
    }
}

/// A record as Vultr answers it: a string for its id, its name relative to the domain (or in
/// full, as some of Vultr's examples show it).
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("Vultr answered a record without its {field}.")))
    };
    Ok(Record {
        id: text("id")?,
        kind: text("type")?.to_ascii_uppercase(),
        name: absolute(&text("name")?, zone),
        content: text("data")?,
        proxied: false,
    })
}
