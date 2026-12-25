//! GoDaddy's DNS through its Domains API v3, with a Personal Access Token sent as the catalog
//! entry says (a bearer token; the Classic `sso-key` does not work with v3). Read from GoDaddy's
//! developer documentation (the OpenAPI file https://developer.godaddy.com/openapi/domains-v3.json,
//! version 3.1.0; https://developer.godaddy.com/docs/api-users/auth,
//! https://developer.godaddy.com/docs/api-users/domains/manage/dns,
//! https://developer.godaddy.com/docs/api-users/errors,
//! https://developer.godaddy.com/docs/api-users/rate-limits) on 2026-12-21:
//!
//! - `GET /domain-names/{domain}` answers a domain the account holds, with its `nameServers`
//!   (GoDaddy answers its DNS only while they are its own, `*.domaincontrol.com`);
//! - `GET /zones/{zone}/dns-records?name=` lists a name's records: `recordId` (opaque, stable
//!   across updates), `name` relative to the zone (`@` for the zone itself), `type`, `data`,
//!   `ttl`; at most 100 a page;
//! - `POST /zones/{zone}/dns-records` (201), `PUT /zones/{zone}/dns-records/{recordId}` (200,
//!   every field: `name`, `type`, `data`, `ttl` from 600 to 86400) and `DELETE` (204);
//! - a refusal is `{"name": "…", "message": "…", "correlationId"}` (v3) or `{"code", "message"}`
//!   (older answers): 401 `UNAUTHORIZED`; 403 `UNABLE_TO_AUTHENTICATE` for a missing scope, or a
//!   code like `ACCOUNT_NOT_ELIGIBLE` when the account may not use domain management (it must
//!   hold at least one domain, or be on a plan that grants it); 429 past the rate limit, with
//!   `Retry-After`, sometimes with no body.
//!
//! GoDaddy has no proxied records. Whether a CNAME may share a name with another record is not
//! documented; a refusal is said in GoDaddy's own words, never with the token.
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

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::model::{
    ACTIVE, Found, LISTED, NewRecord, PENDING, Record, ZoneError, absolute, plain, relative,
    segment, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "godaddy";
/// The time to live it sets: GoDaddy's minimum.
pub const TTL: u64 = 600;

const NEXT: &str = "Make a Personal Access Token with domains.domain:read and domains.dns:update at developer.godaddy.com/personal-access-token and connect it again. GoDaddy lets an account use domain management through its API only when it holds at least one domain or is on a plan that grants it.";

pub struct GoDaddy {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(GoDaddy { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl GoDaddy {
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

    /// GoDaddy's refusal in its own words, in either of its shapes.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let code = json["name"].as_str().or(json["code"].as_str());
        let said = [code, json["message"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let path = format!("/domain-names/{}", segment("GoDaddy", &candidate)?);
            let answer = self.call(Method::GET, &path, &[], None).await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let domain = answer.json();
            if domain["domain"].as_str().map(plain) != Some(candidate.clone()) {
                continue;
            }
            let servers: Vec<String> = domain["nameServers"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|server| server.as_str().map(plain))
                .collect();
            let status = if servers.is_empty() {
                LISTED
            } else if servers
                .iter()
                .all(|server| server.ends_with(".domaincontrol.com"))
            {
                ACTIVE
            } else {
                PENDING
            };
            return Ok(Some(Found {
                id: candidate.clone(),
                name: candidate,
                status: status.into(),
            }));
        }
        Ok(None)
    }

    fn records_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!(
            "/zones/{}/dns-records",
            segment("GoDaddy", &zone.id)?
        ))
    }

    /// A name as GoDaddy names a record: relative to the zone, `@` for the zone itself.
    fn relative_name(zone: &Found, name: &str) -> Result<String, ZoneError> {
        match relative(name, &zone.name) {
            Some(name) if name.is_empty() => Ok("@".into()),
            Some(name) => Ok(name),
            None => Err(failed(format!("{name} is not in the zone {}.", zone.name))),
        }
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let relative = Self::relative_name(zone, name)?;
        let answer = self
            .call(
                Method::GET,
                &Self::records_path(zone)?,
                &[("name", relative.as_str()), ("pageSize", "100")],
                None,
            )
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let items = json["items"]
            .as_array()
            .ok_or_else(|| failed("GoDaddy's list of records was not a list."))?;
        let name = plain(name);
        let mut out = Vec::new();
        for item in items {
            let text = |field: &str| {
                item[field].as_str().map(str::to_string).ok_or_else(|| {
                    failed(format!("GoDaddy answered a record without its {field}."))
                })
            };
            let record = Record {
                id: segment("GoDaddy", &text("recordId")?)?,
                kind: text("type")?.to_ascii_uppercase(),
                name: absolute(&text("name")?, &zone.name),
                content: text("data")?,
                proxied: false,
            };
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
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
            path.push_str(&segment("GoDaddy", id)?);
        }
        let body = match record {
            Some(record) => Some(json!({ "name": Self::relative_name(zone, record.name)?,
                "type": record.kind, "data": record.content, "ttl": TTL })),
            None => None,
        };
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }
}

impl Adapter for GoDaddy {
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
