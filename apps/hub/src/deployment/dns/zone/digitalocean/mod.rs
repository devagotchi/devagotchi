//! DigitalOcean's DNS through its API v2, with a personal access token sent as the catalog entry
//! says (a bearer token). Read from DigitalOcean's API reference (the public OpenAPI file,
//! https://github.com/digitalocean/openapi, `specification/resources/domains/`;
//! https://docs.digitalocean.com/reference/api/reference/domains/ and
//! `.../domain-records/`; https://docs.digitalocean.com/products/networking/dns/details/limits/)
//! on 2026-12-21:
//!
//! - `GET /v2/domains/{domain}` answers the domain when the account holds it, 404 `not_found`
//!   when not;
//! - `GET /v2/domains/{domain}/records?name=` lists a name's records: `name` is the fully
//!   qualified name in the query, while each record's `name` is relative (`@` for the domain
//!   itself); `id` is a number, `data` the content; `per_page` at most 200;
//! - `POST /v2/domains/{domain}/records` (`type`, relative `name`, `data`, `ttl`, at least 30)
//!   answers 201, `PUT /v2/domains/{domain}/records/{id}` 200, `DELETE` 204;
//! - a refusal is `{"id": "unauthorized", "message": "Unable to authenticate you."}` and the
//!   like, 401 for a bad token, 403 for a missing scope, 429 with `retry-after` past the burst
//!   limit (250 a minute, 5,000 an hour, per token).
//!
//! DigitalOcean has no proxied records. A CNAME cannot share a name with another record (422).
//! The domain's state is not answered (only whether the account holds it), so the zone is said
//! to be listed. An error is said in DigitalOcean's own words, never with the token.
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
    Found, LISTED, NewRecord, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "digitalocean";
/// The time to live it sets: DigitalOcean's own default in its examples.
pub const TTL: u64 = 1800;

const NEXT: &str = "Make a personal access token with the domain read, create, update and delete scopes (Control Panel, API, Tokens) and connect it again.";

pub struct DigitalOcean {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(DigitalOcean { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl DigitalOcean {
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

    /// DigitalOcean's refusal in its own words.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = [json["id"].as_str(), json["message"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let path = format!("/v2/domains/{}", segment("DigitalOcean", &candidate)?);
            let answer = self.call(Method::GET, &path, &[], None).await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            if answer.json()["domain"]["name"].as_str().map(plain) == Some(candidate.clone()) {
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
            "/v2/domains/{}/records",
            segment("DigitalOcean", &zone.id)?
        ))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let answer = self
            .call(
                Method::GET,
                &Self::records_path(zone)?,
                &[("name", name.as_str()), ("per_page", "200")],
                None,
            )
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let records = json["domain_records"]
            .as_array()
            .ok_or_else(|| failed("DigitalOcean's list of records was not a list."))?;
        let mut out = Vec::new();
        for record in records {
            let record = record_of(record, &zone.name)?;
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
    }

    fn body_of(zone: &Found, record: &NewRecord<'_>) -> Result<Value, ZoneError> {
        let name = match relative(record.name, &zone.name) {
            Some(name) if name.is_empty() => "@".to_string(),
            Some(name) => name,
            None => {
                return Err(failed(format!(
                    "{} is not in the zone {}.",
                    record.name, zone.name
                )));
            }
        };
        Ok(json!({ "type": record.kind, "name": name, "data": record.content, "ttl": TTL }))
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
            path.push_str(&segment("DigitalOcean", id)?);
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

impl Adapter for DigitalOcean {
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

/// A record as DigitalOcean answers it: a number for its id, its name relative to the domain.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field].as_str().map(str::to_string).ok_or_else(|| {
            failed(format!(
                "DigitalOcean answered a record without its {field}."
            ))
        })
    };
    let id = value["id"]
        .as_u64()
        .ok_or_else(|| failed("DigitalOcean answered a record without its id."))?;
    Ok(Record {
        id: id.to_string(),
        kind: text("type")?.to_ascii_uppercase(),
        name: absolute(&text("name")?, zone),
        content: text("data")?,
        proxied: false,
    })
}
