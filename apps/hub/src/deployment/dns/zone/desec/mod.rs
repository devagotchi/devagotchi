//! deSEC's DNS through its API v1, with a token sent as the catalog entry says
//! (`Authorization: Token <secret>`). Read from deSEC's documentation on 2026-12-23
//! (https://desec.readthedocs.io/en/latest/dns/domains.html, `.../dns/rrsets.html`,
//! `.../auth/tokens.html`, `.../auth/account.html`, `.../endpoint-reference.html`,
//! `.../rate-limits.html`; deSEC publishes no OpenAPI file), and where it is silent from its
//! own source the same day (https://github.com/desec-io/desec-stack, `api/desecapi/`
//! `authentication.py`, `permissions.py`, `exception_handlers.py`, `serializers/records.py`):
//!
//! - `GET /api/v1/domains/?owns_qname={name}` answers a list holding the account's domain
//!   responsible for the name (its authoritative zone), or an empty list; a domain has its
//!   `name`, its `minimum_ttl` (the smallest TTL its sets may have, set by deSEC) and its
//!   `status.nameserver_status` (`correctly_delegated`, `multi_provider`, `other_provider`,
//!   `not_delegated`, `error`, or null before its first check);
//! - `GET /api/v1/domains/{name}/` answers one domain, 404 when the account has none;
//! - records are RRsets: a `subname` relative to the domain (empty for the domain itself, `@` in
//!   a path), a `type`, `records` in presentation format (a name with its trailing dot, a TXT
//!   quoted) and a `ttl` (mandatory when a set is made, at least `minimum_ttl`, at most 86400):
//!   `GET .../rrsets/?subname=` lists a name's sets (500 at most without a cursor),
//!   `GET .../rrsets/{subname}/{type}/` answers one (404 when none), `POST .../rrsets/` makes one
//!   (201), `PATCH .../rrsets/{subname}/{type}/` changes its records (200; `[]` deletes it, 204),
//!   `DELETE` on it removes it (204, also when there was none);
//! - a refusal is `{"detail", "code"}`: "Invalid token." (`authentication_failed`) for a wrong,
//!   expired or out-of-subnet token, "Insufficient token permissions." (`forbidden`) for a write
//!   the token's policies do not allow; a value deSEC does not take is 400 with each field's
//!   words (a CNAME beside another set: "RRset with conflicting type present at same subname: …
//!   (No other RRsets are allowed alongside CNAME.)"); a limit passed is 429 with `Retry-After`
//!   (writes 2 a second, 15 a minute, 100 an hour, 300 a day per domain; reads 10 a second, 50 a
//!   minute; 2,000 requests a day per account).
//!
//! Not confirmed by the documentation: the status of a refused token (the source raises the web
//! framework's `AuthenticationFailed`, 401 for a token scheme; 401 and 403 are both refusals
//! here) and the words of a 404. deSEC keeps record sets: a record's id here is its set's name,
//! type and value (`value_id`), and each change rewrites the set from what was just read. A new
//! set takes [`TTL`], or the domain's `minimum_ttl` when that is higher; a changed set keeps its
//! own. deSEC has no proxied records. An error is said in deSEC's own words, never with the token.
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
    ACTIVE, Found, LISTED, NewRecord, PENDING, Record, ZoneError, absolute, of_value_id, plain,
    relative, segment, value_id,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "desec";
/// The time to live a new set is given: the one deSEC's documentation calls "a common choice",
/// raised to the domain's own minimum when that is higher.
pub const TTL: u64 = 3600;

const NEXT: &str = "Make a token at desec.io (Token Management, Generate New Token) whose policies, if it has any, let it write these names, and connect it again.";

pub struct Desec {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Desec { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// A value as deSEC takes it, in presentation format: a CNAME's target with its trailing dot, a
/// TXT record's text quoted (deSEC requires the quotes).
fn sent(kind: &str, content: &str) -> String {
    let quoted = content.len() > 1 && content.starts_with('"') && content.ends_with('"');
    match kind {
        "CNAME" if !content.ends_with('.') => format!("{content}."),
        "TXT" if !quoted => format!("\"{}\"", content.replace('\\', "\\\\").replace('"', "\\\"")),
        _ => content.to_string(),
    }
}

/// A value as a record shows it: a CNAME's target without its trailing dot, anything else as
/// deSEC answered it.
fn shown(kind: &str, value: &str) -> String {
    match kind {
        "CNAME" => value.trim_end_matches('.').to_string(),
        _ => value.to_string(),
    }
}

/// deSEC's words in an answer: its `detail`, each field's messages (a list for a bulk write),
/// and its `code`.
fn words(value: &Value) -> Vec<String> {
    match value {
        Value::String(text) => vec![text.clone()],
        Value::Array(items) => items.iter().flat_map(words).collect(),
        Value::Object(fields) => {
            let mut out = Vec::new();
            for (key, value) in fields.iter().filter(|(key, _)| *key != "code") {
                let said = words(value);
                if key == "detail" || key == "non_field_errors" {
                    out.extend(said);
                } else {
                    out.extend(said.into_iter().map(|text| format!("{key}: {text}")));
                }
            }
            if let Some(code) = fields.get("code").and_then(Value::as_str) {
                out.push(format!("({code})"));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// The zone's state from whom the parent zone delegates the domain to, as deSEC last saw it.
fn state(nameserver_status: &Value) -> &'static str {
    match nameserver_status.as_str() {
        Some("correctly_delegated" | "multi_provider") => ACTIVE,
        Some("other_provider" | "not_delegated") => PENDING,
        _ => LISTED,
    }
}

impl Desec {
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

    /// deSEC's refusal in its own words.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        not_done(
            &self.api,
            answer,
            &words(&answer.json()).join(" "),
            false,
            NEXT,
        )
    }

    /// The account's domain responsible for `name`, as deSEC names it (`owns_qname`).
    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let name = plain(name);
        let answer = self
            .call(
                Method::GET,
                "/api/v1/domains/",
                &[("owns_qname", name.as_str())],
                None,
            )
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let domains = json
            .as_array()
            .ok_or_else(|| failed("deSEC's list of domains was not a list."))?;
        let Some(domain) = domains.first() else {
            return Ok(None);
        };
        let zone = domain["name"]
            .as_str()
            .map(plain)
            .ok_or_else(|| failed("deSEC answered a domain without its name."))?;
        if relative(&name, &zone).is_none() {
            return Err(failed(format!(
                "deSEC answered {zone} as the domain of {name}, which is not in it."
            )));
        }
        Ok(Some(Found {
            id: zone.clone(),
            status: state(&domain["status"]["nameserver_status"]).into(),
            name: zone,
        }))
    }

    /// A name relative to the domain, as deSEC names a set's `subname`: empty for the domain.
    fn subname(zone: &Found, name: &str) -> Result<String, ZoneError> {
        relative(name, &zone.name)
            .ok_or_else(|| failed(format!("{name} is not in the zone {}.", zone.name)))
    }

    fn domain_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!("/api/v1/domains/{}/", segment("deSEC", &zone.id)?))
    }

    fn set_path(zone: &Found, name: &str, kind: &str) -> Result<String, ZoneError> {
        let subname = match Self::subname(zone, name)? {
            subname if subname.is_empty() => "@".to_string(),
            subname => subname,
        };
        Ok(format!(
            "{}rrsets/{}/{}/",
            Self::domain_path(zone)?,
            segment("deSEC", &subname)?,
            segment("deSEC", kind)?
        ))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let subname = Self::subname(zone, &name)?;
        let path = format!("{}rrsets/", Self::domain_path(zone)?);
        let answer = self
            .call(Method::GET, &path, &[("subname", subname.as_str())], None)
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let sets = json
            .as_array()
            .ok_or_else(|| failed("deSEC's list of record sets was not a list."))?;
        let mut out = Vec::new();
        for set in sets {
            let (Some(at), Some(kind)) = (set["subname"].as_str(), set["type"].as_str()) else {
                return Err(failed(
                    "deSEC answered a record set without its subname or type.",
                ));
            };
            if absolute(at, &zone.name) != name {
                continue;
            }
            let kind = kind.to_ascii_uppercase();
            for value in values_of(set)? {
                out.push(Record {
                    id: value_id(&name, &kind, &value),
                    kind: kind.clone(),
                    name: name.clone(),
                    content: shown(&kind, &value),
                    proxied: false,
                });
            }
        }
        Ok(out)
    }

    /// The values of the set `kind` at `name`, when there is one.
    async fn set(
        &self,
        zone: &Found,
        name: &str,
        kind: &str,
    ) -> Result<Option<Vec<String>>, ZoneError> {
        let answer = self
            .call(Method::GET, &Self::set_path(zone, name, kind)?, &[], None)
            .await?;
        if answer.status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        values_of(&answer.json()).map(Some)
    }

    /// The time to live of a new set: [`TTL`], or the domain's minimum when that is higher.
    async fn ttl(&self, zone: &Found) -> Result<u64, ZoneError> {
        let answer = self
            .call(Method::GET, &Self::domain_path(zone)?, &[], None)
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let minimum = answer.json()["minimum_ttl"]
            .as_u64()
            .ok_or_else(|| failed("deSEC answered the domain without its minimum TTL."))?;
        Ok(TTL.max(minimum))
    }

    /// One write; its answer refused in deSEC's words.
    async fn write(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<(), ZoneError> {
        let answer = self.call(method, path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }

    /// The set `kind` at `name` made to hold `values`.
    async fn put_values(
        &self,
        zone: &Found,
        (name, kind): (&str, &str),
        values: &[String],
    ) -> Result<(), ZoneError> {
        let path = Self::set_path(zone, name, kind)?;
        self.write(Method::PATCH, &path, Some(json!({ "records": values })))
            .await
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let value = sent(record.kind, record.content);
        match self.set(zone, record.name, record.kind).await? {
            None => {
                let ttl = self.ttl(zone).await?;
                let body = json!({ "subname": Self::subname(zone, record.name)?,
                    "type": record.kind, "records": [value], "ttl": ttl });
                let path = format!("{}rrsets/", Self::domain_path(zone)?);
                self.write(Method::POST, &path, Some(body)).await
            }
            Some(values) if values.contains(&value) => Ok(()),
            Some(mut values) => {
                values.push(value);
                self.put_values(zone, (record.name, record.kind), &values)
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
        let value = sent(kind, record.content);
        let mut values = self
            .set(zone, name, kind)
            .await?
            .ok_or_else(|| failed(format!("deSEC no longer holds {kind} at {name}.")))?;
        values.retain(|held| held != old && held != &value);
        values.push(value);
        self.put_values(zone, (name, kind), &values).await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to delete."))?;
        let Some(mut values) = self.set(zone, name, kind).await? else {
            return Err(failed(format!("deSEC no longer holds {kind} at {name}.")));
        };
        values.retain(|held| held != old);
        if values.is_empty() {
            let path = Self::set_path(zone, name, kind)?;
            return self.write(Method::DELETE, &path, None).await;
        }
        self.put_values(zone, (name, kind), &values).await
    }
}

/// A set's `records`, each a value in presentation format.
fn values_of(set: &Value) -> Result<Vec<String>, ZoneError> {
    set["records"]
        .as_array()
        .ok_or_else(|| failed("deSEC answered a record set without its records."))?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| failed("deSEC answered a record that is not text."))
        })
        .collect()
}

impl Adapter for Desec {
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
