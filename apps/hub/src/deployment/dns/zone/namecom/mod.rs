//! name.com's DNS through its CORE API v1, with the account's username and an API token sent as
//! the catalog entry says (HTTP Basic). Read from name.com's API reference on 2026-12-23: the
//! OpenAPI file https://namedotcom-cdn.name.tools/api-info/namecom.api.yaml ("name.com Core
//! API" 1.37.0: `GetDomain`, `ListRecords`, `CreateRecord`, `UpdateRecord`, `DeleteRecord`,
//! `Hello`), https://docs.name.com/api/v1/overview.md,
//! https://docs.name.com/api/v1/reference/dns/list-records.md and
//! https://docs.name.com/guides/getting-started.md. CORE v1 is the version name.com calls its
//! latest; API v4 is still supported but gets no new features, and is not used here.
//!
//! - `GET /core/v1/domains/{domainName}` answers a domain in the account (`domainName`,
//!   `nameservers`), 404 `Not Found` when it is not there;
//! - `GET /core/v1/domains/{domainName}/records` lists the domain's records whole (no filter by
//!   name; `perPage` at most 1,000, `page`, and `nextPage` while there are more), each `id` (a
//!   number), `host` (relative: `""` or `@` for the domain itself), `fqdn` (ending in a dot),
//!   `type`, `answer`, `ttl`;
//! - `POST .../records` (`host`, `type`, `answer`, `ttl`, at least 300) answers the record,
//!   `PUT .../records/{id}` overwrites it (all of host, type, answer and ttl), `DELETE` 204;
//! - a refusal is `{"message", "details"}`: 401 `Unauthorized` for a wrong username or token, 403
//!   `Permission denied` (two-factor authentication on without API access, or the other
//!   environment's token), 404 `Not Found`, 400 `Invalid Argument` or `Bad Request`, 429 `Rate
//!   Limit Exceeded` past 20 a second or 3,000 an hour (with `X-RateLimit-Reset`, a time, not a
//!   `Retry-After`).
//!
//! name.com has no proxied records. name.com manages a domain's records only on its default
//! nameservers; its answer for a domain names its nameservers, not whether they are name.com's,
//! so the zone is said to be listed. TXT text is sent as it is. An error is said in name.com's own
//! words, never with the token.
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
//! None: the username and token are the caller's.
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
pub const ID: &str = "namecom";
/// The time to live it sets: name.com's minimum (it documents no default).
pub const TTL: u64 = 300;
/// The most records name.com answers a page.
const PER_PAGE: &str = "1000";
/// The most pages read before the hub stops, as a domain that large is not one it keeps.
const PAGES: u32 = 20;

const NEXT: &str = "Issue a production API token in name.com (Account Settings, Security, API Tokens), give it with your name.com username, turn on name.com API Access there if the account uses two-factor authentication, and connect it again.";

pub struct NameCom {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(NameCom { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl NameCom {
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

    /// name.com's refusal in its own words: its message and details.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = [json["message"].as_str(), json["details"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(": ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let path = format!("/core/v1/domains/{}", segment("name.com", &candidate)?);
            let answer = self.call(Method::GET, &path, &[], None).await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let Some(domain) = json["domainName"].as_str() else {
                return Err(failed("name.com answered a domain without its name."));
            };
            if plain(domain) == candidate {
                return Ok(Some(Found {
                    id: candidate.clone(),
                    name: candidate,
                    status: LISTED.into(),
                }));
            }
        }
        Ok(None)
    }

    fn records_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!(
            "/core/v1/domains/{}/records",
            segment("name.com", &zone.id)?
        ))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let path = Self::records_path(zone)?;
        let mut out = Vec::new();
        let mut page = 1u32;
        loop {
            let at = page.to_string();
            let answer = self
                .call(
                    Method::GET,
                    &path,
                    &[("perPage", PER_PAGE), ("page", at.as_str())],
                    None,
                )
                .await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let records = json["records"]
                .as_array()
                .ok_or_else(|| failed("name.com's list of records was not a list."))?;
            for record in records {
                let record = record_of(record, &zone.name)?;
                if record.name == name {
                    out.push(record);
                }
            }
            match json["nextPage"].as_u64() {
                None => return Ok(out),
                Some(next) if next <= u64::from(page) => {
                    return Err(failed(
                        "name.com answered a next page of records that is not after this one.",
                    ));
                }
                Some(_) if page >= PAGES => {
                    return Err(failed(format!(
                        "name.com answered more than {PAGES} pages of records for {}: the hub reads no further.",
                        zone.name
                    )));
                }
                Some(next) => page = next as u32,
            }
        }
    }

    fn body_of(zone: &Found, record: &NewRecord<'_>) -> Result<Value, ZoneError> {
        let host = match relative(record.name, &zone.name) {
            Some(host) if host.is_empty() => "@".to_string(),
            Some(host) => host,
            None => {
                return Err(failed(format!(
                    "{} is not in the zone {}.",
                    record.name, zone.name
                )));
            }
        };
        Ok(json!({ "host": host, "type": record.kind, "answer": record.content, "ttl": TTL }))
    }

    async fn write(
        &self,
        method: Method,
        zone: &Found,
        id: Option<&str>,
        record: Option<NewRecord<'_>>,
    ) -> Result<(), ZoneError> {
        let mut path = Self::records_path(zone)?;
        if let Some(id) = id {
            path.push('/');
            path.push_str(&segment("name.com", id)?);
        }
        let body = match record {
            Some(record) => Some(Self::body_of(zone, &record)?),
            None => None,
        };
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }
}

impl Adapter for NameCom {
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

/// A record as name.com answers it: a number for its id, its full name in `fqdn` (or, failing
/// that, its `host` relative to the domain).
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("name.com answered a record without its {field}.")))
    };
    let id = value["id"]
        .as_u64()
        .ok_or_else(|| failed("name.com answered a record without its id."))?;
    let name = match value["fqdn"].as_str() {
        Some(fqdn) => plain(fqdn),
        None => absolute(value["host"].as_str().unwrap_or_default(), zone),
    };
    Ok(Record {
        id: id.to_string(),
        kind: text("type")?.to_ascii_uppercase(),
        name,
        content: text("answer")?,
        proxied: false,
    })
}
