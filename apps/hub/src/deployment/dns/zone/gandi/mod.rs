//! Gandi's LiveDNS through its API v5, with a Personal Access Token sent as the catalog entry says
//! (a bearer token; Gandi's older API key, `Authorization: Apikey`, is deprecated and not taken).
//! Read from Gandi's API reference on 2026-12-23: https://api.gandi.net/docs/livedns/,
//! https://api.gandi.net/docs/authentication/ and https://api.gandi.net/docs/reference/ (Gandi
//! publishes no OpenAPI file):
//!
//! - `GET /v5/livedns/domains/{fqdn}` answers the domain (`fqdn`, `domain_records_href`,
//!   `automatic_snapshots`) when LiveDNS holds it; what it answers when not is not documented, and
//!   a 404 is taken as not held;
//! - records are record sets, a name relative to the domain (`@` for the domain itself, written
//!   `%40` in a path) and a type holding `rrset_values`, with an optional `rrset_ttl` (300 to
//!   2,592,000): `GET .../domains/{fqdn}/records/{rrset_name}` lists a name's sets (`rrset_name`,
//!   `rrset_type`, `rrset_values`, `rrset_ttl`, `rrset_href`); `GET .../records/{rrset_name}/
//!   {rrset_type}` answers one set, 404 when the name and type hold none;
//! - `POST .../records/{rrset_name}/{rrset_type}` makes a set (201; 200 when the same set is there
//!   already; 409 when the name and type hold another), `PUT` on it overwrites its values (201),
//!   `DELETE` removes it (204);
//! - a refusal is `{"cause", "code", "message", "object"}` (no example values are given): 401 for
//!   a wrong API key, 403 for a token that has expired, lacks a permission or does not exist;
//!   calls are limited to 1,000 a minute from one IP address, with no throttling answer
//!   documented (a 429 is tried again as any vendor's).
//!
//! LiveDNS keeps record sets: a record's id here is its set's name, type and value (`value_id`),
//! and each change rewrites the set from what was just read. TXT values are sent quoted, as the
//! reference's create examples send them, and read as Gandi answers them. A new set takes Gandi's
//! own default TTL (none is documented); a changed set keeps its own. Gandi has no proxied
//! records. An error is said in Gandi's own words, never with the token.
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
    Found, LISTED, NewRecord, Record, ZoneError, absolute, of_value_id, plain, relative, segment,
    value_id, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "gandi";

const NEXT: &str = "Make a Personal Access Token in Gandi Admin (Organizations, the organization that holds the domain, Sharing, Create a token) with the permission to manage its DNS records, for the whole organization or this domain, and connect it again.";

pub struct Gandi {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Gandi { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One record set as LiveDNS holds it.
struct Set {
    values: Vec<String>,
    ttl: Option<u64>,
}

/// A value as it is sent: a TXT record's text quoted, as the reference's examples send it.
fn sent(kind: &str, content: &str) -> String {
    if kind == "TXT" && !(content.len() > 1 && content.starts_with('"') && content.ends_with('"')) {
        format!("\"{}\"", content.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        content.to_string()
    }
}

impl Gandi {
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

    /// Gandi's refusal in its own words: its cause and message.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = [json["cause"].as_str(), json["message"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    /// A candidate refused is not yet the answer: its parent may be the domain the token
    /// reaches. The refusal is said only when no candidate is found.
    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let mut refused = None;
        for candidate in zone_candidates(&plain(name)) {
            let path = format!("/v5/livedns/domains/{}", segment("Gandi", &candidate)?);
            let answer = self.call(Method::GET, &path, &[], None).await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if answer.refused() {
                if refused.is_none() {
                    refused = Some(self.refusal(&answer));
                }
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let Some(fqdn) = json["fqdn"].as_str() else {
                return Err(failed("Gandi answered a domain without its fqdn."));
            };
            if plain(fqdn) == candidate {
                return Ok(Some(Found {
                    id: candidate.clone(),
                    name: candidate,
                    status: LISTED.into(),
                }));
            }
        }
        match refused {
            Some(refusal) => Err(refusal),
            None => Ok(None),
        }
    }

    /// A name relative to the domain, as LiveDNS names a set: `@` for the domain itself.
    fn set_name(zone: &Found, name: &str) -> Result<String, ZoneError> {
        match relative(name, &zone.name) {
            Some(name) if name.is_empty() => Ok("@".into()),
            Some(name) => Ok(name),
            None => Err(failed(format!("{name} is not in the zone {}.", zone.name))),
        }
    }

    fn records_path(zone: &Found, name: &str) -> Result<String, ZoneError> {
        Ok(format!(
            "/v5/livedns/domains/{}/records/{}",
            segment("Gandi", &zone.id)?,
            segment("Gandi", &Self::set_name(zone, name)?)?
        ))
    }

    fn set_path(zone: &Found, name: &str, kind: &str) -> Result<String, ZoneError> {
        Ok(format!(
            "{}/{}",
            Self::records_path(zone, name)?,
            segment("Gandi", kind)?
        ))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let answer = self
            .call(Method::GET, &Self::records_path(zone, name)?, &[], None)
            .await?;
        if answer.status == StatusCode::NOT_FOUND {
            return Ok(Vec::new());
        }
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let sets = json
            .as_array()
            .ok_or_else(|| failed("Gandi's list of record sets was not a list."))?;
        let name = plain(name);
        let mut out = Vec::new();
        for set in sets {
            let (Some(set_name), Some(kind)) =
                (set["rrset_name"].as_str(), set["rrset_type"].as_str())
            else {
                return Err(failed(
                    "Gandi answered a record set without its name or type.",
                ));
            };
            if absolute(set_name, &zone.name) != name {
                continue;
            }
            let values = set["rrset_values"]
                .as_array()
                .ok_or_else(|| failed("Gandi answered a record set without its values."))?;
            for value in values {
                let value = value
                    .as_str()
                    .ok_or_else(|| failed("Gandi answered a value that is not text."))?;
                out.push(Record {
                    id: value_id(&name, &kind.to_ascii_uppercase(), value),
                    kind: kind.to_ascii_uppercase(),
                    name: name.clone(),
                    content: value.to_string(),
                    proxied: false,
                });
            }
        }
        Ok(out)
    }

    /// The set `kind` at `name`, when there is one.
    async fn set(&self, zone: &Found, name: &str, kind: &str) -> Result<Option<Set>, ZoneError> {
        let answer = self
            .call(Method::GET, &Self::set_path(zone, name, kind)?, &[], None)
            .await?;
        if answer.status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let values = json["rrset_values"]
            .as_array()
            .ok_or_else(|| failed("Gandi answered a record set without its values."))?
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| failed("Gandi answered a value that is not text."))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Set {
            values,
            ttl: json["rrset_ttl"].as_u64(),
        }))
    }

    /// One write to the set `kind` at `name`: `values` (none: the set deleted).
    async fn write(
        &self,
        method: Method,
        zone: &Found,
        (name, kind): (&str, &str),
        values: &[String],
        ttl: Option<u64>,
    ) -> Result<(), ZoneError> {
        let body = (method != Method::DELETE).then(|| match ttl {
            Some(ttl) => json!({ "rrset_values": values, "rrset_ttl": ttl }),
            None => json!({ "rrset_values": values }),
        });
        let answer = self
            .call(method, &Self::set_path(zone, name, kind)?, &[], body)
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let value = sent(record.kind, record.content);
        let at = (record.name, record.kind);
        match self.set(zone, record.name, record.kind).await? {
            None => self.write(Method::POST, zone, at, &[value], None).await,
            Some(set) if set.values.contains(&value) => Ok(()),
            Some(mut set) => {
                set.values.push(value);
                self.write(Method::PUT, zone, at, &set.values, set.ttl)
                    .await
            }
        }
    }

    async fn replace(
        &self,
        zone: &Found,
        id: &str,
        record: NewRecord<'_>,
    ) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to change."))?;
        let value = sent(record.kind, record.content);
        let mut set = self
            .set(zone, name, kind)
            .await?
            .ok_or_else(|| failed(format!("Gandi no longer holds {kind} at {name}.")))?;
        set.values.retain(|held| held != old && held != &value);
        set.values.push(value);
        self.write(Method::PUT, zone, (name, kind), &set.values, set.ttl)
            .await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to delete."))?;
        let Some(mut set) = self.set(zone, name, kind).await? else {
            return Err(failed(format!("Gandi no longer holds {kind} at {name}.")));
        };
        if set.values.iter().all(|held| held == old) {
            return self
                .write(Method::DELETE, zone, (name, kind), &[], None)
                .await;
        }
        set.values.retain(|held| held != old);
        self.write(Method::PUT, zone, (name, kind), &set.values, set.ttl)
            .await
    }
}

impl Adapter for Gandi {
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
