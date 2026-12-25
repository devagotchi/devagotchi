//! Akamai Cloud's (Linode's) DNS Manager through its API v4, with a personal access token sent as
//! the catalog entry says (a bearer token). Read from Linode's OpenAPI file
//! (https://github.com/linode/linode-api-openapi, `openapi.json`, version 4.229.1) and its
//! reference pages (https://techdocs.akamai.com/linode-api/reference/get-domains,
//! `.../get-domain-records`, `.../post-domain-record`, `.../put-domain-record`,
//! `.../delete-domain-record`, `.../errors`, `.../pagination`, `.../rate-limits`) on 2026-12-23:
//!
//! - `GET /v4/domains?page=&page_size=` lists the account's domains (`data`, each with a numeric
//!   `id`, its `domain`, `status` `active` or `disabled`, `type` `master` or `slave`), `page_size`
//!   25 to 500, and says how many `pages` there are. The API filters only through an `X-Filter`
//!   header, which this call does not send, so the domains are listed and matched by name;
//! - `GET /v4/domains/{domainId}/records?page=&page_size=` lists a domain's records the same way,
//!   each with a numeric `id`, its `type`, its `name` relative to the domain and its `target`;
//! - `POST /v4/domains/{domainId}/records` (`type`, `name`, `target`) answers 200 with the record;
//!   `PUT /v4/domains/{domainId}/records/{recordId}` (the fields to change) 200; `DELETE` 200 `{}`;
//! - an error is `{"errors": [{"field", "reason"}]}`: 401 a token that is invalid or expired, 403
//!   a token without the access, 404 a domain or record that does not exist, 429 past the rate
//!   limit (200 a minute for a GET that lists, 1600 for the rest, per user) with `Retry-After`.
//!
//! Not confirmed (the entry's gaps): the words of each refusal; what is answered for a record
//! beside a CNAME (a CNAME's hostname "must be unique"); that a record sent without `ttl_sec`
//! takes Linode's Default (24 hours); the name of a record at the domain itself for other types
//! than A, AAAA, CAA and MX; whether TXT text is quoted. A record is sent without a TTL, so
//! Linode's Default applies; at the domain itself an A or AAAA record names the domain (its
//! documented FQDN), any other an empty name. Linode has no proxied records. A domain Linode
//! renders (`active`) is not known to be delegated to it, so the zone is said to be listed. An
//! error is said in Linode's own words, never with the token.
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

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "linode";
/// The most items Linode answers a page.
const PAGE_SIZE: &str = "500";
/// The most pages read of one list (250,000 items), so a list that never ends is an error.
const MAX_PAGES: u64 = 500;

const NEXT: &str = "Make a personal access token in Cloud Manager (your username, API Tokens, Create a Personal Access Token) with Domains set to Read/Write, and connect it again.";

pub struct Linode {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Linode { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Linode {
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

    /// Linode's refusal in its own words: each error's field and reason.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = json["errors"]
            .as_array()
            .map(|errors| {
                errors
                    .iter()
                    .filter_map(|error| {
                        let reason = error["reason"].as_str()?;
                        Some(match error["field"].as_str() {
                            Some(field) if !field.is_empty() => format!("{field}: {reason}"),
                            _ => reason.to_string(),
                        })
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .unwrap_or_default();
        not_done(&self.api, answer, &said, false, NEXT)
    }

    /// Every item of a list Linode answers in pages, page after page.
    async fn every(&self, path: &str, what: &str) -> Result<Vec<Value>, ZoneError> {
        let mut out = Vec::new();
        let mut page = 1u64;
        loop {
            let number = page.to_string();
            let query = [("page", number.as_str()), ("page_size", PAGE_SIZE)];
            let answer = self.call(Method::GET, path, &query, None).await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let (Some(items), Some(pages)) = (json["data"].as_array(), json["pages"].as_u64())
            else {
                return Err(failed(format!(
                    "Linode's list of {what} was not a page of a list."
                )));
            };
            out.extend(items.iter().cloned());
            if page >= pages {
                return Ok(out);
            }
            if page >= MAX_PAGES {
                return Err(failed(format!(
                    "Linode's list of {what} ran past {MAX_PAGES} pages."
                )));
            }
            page += 1;
        }
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let domains = self.every("/v4/domains", "domains").await?;
        for candidate in zone_candidates(&plain(name)) {
            let held = domains
                .iter()
                .find(|domain| domain["domain"].as_str().map(plain) == Some(candidate.clone()));
            let Some(domain) = held else { continue };
            let id = domain["id"]
                .as_u64()
                .ok_or_else(|| failed("Linode answered a domain without its id."))?;
            let status = match domain["status"].as_str() {
                Some("active") => LISTED.to_string(),
                Some(other) => other.to_string(),
                None => return Err(failed("Linode answered a domain without its status.")),
            };
            return Ok(Some(Found {
                id: id.to_string(),
                name: candidate,
                status,
            }));
        }
        Ok(None)
    }

    fn records_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!(
            "/v4/domains/{}/records",
            segment("Linode", &zone.id)?
        ))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let mut out = Vec::new();
        for record in self.every(&Self::records_path(zone)?, "records").await? {
            let record = record_of(&record, &zone.name)?;
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
    }

    /// The record's name as Linode takes it: relative to the domain; at the domain itself, the
    /// domain's own name for A and AAAA (its hostname or FQDN), empty for any other type.
    fn name_of(zone: &Found, record: &NewRecord<'_>) -> Result<String, ZoneError> {
        match relative(record.name, &zone.name) {
            Some(name) if name.is_empty() && matches!(record.kind, "A" | "AAAA") => {
                Ok(zone.name.clone())
            }
            Some(name) => Ok(name),
            None => Err(failed(format!(
                "{} is not in the zone {}.",
                record.name, zone.name
            ))),
        }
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
            path.push_str(&segment("Linode", id)?);
        }
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = Self::name_of(zone, &record)?;
        let body = json!({ "type": record.kind, "name": name, "target": record.content });
        self.write(Method::POST, zone, None, Some(body)).await
    }

    async fn change(&self, zone: &Found, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = Self::name_of(zone, &record)?;
        let body = json!({ "name": name, "target": record.content });
        self.write(Method::PUT, zone, Some(id), Some(body)).await
    }
}

impl Adapter for Linode {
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

/// A record as Linode answers it: a number for its id, its name relative to the domain.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("Linode answered a record without its {field}.")))
    };
    let id = value["id"]
        .as_u64()
        .ok_or_else(|| failed("Linode answered a record without its id."))?;
    Ok(Record {
        id: id.to_string(),
        kind: text("type")?.to_ascii_uppercase(),
        name: absolute(&text("name")?, zone),
        content: text("target")?,
        proxied: false,
    })
}
