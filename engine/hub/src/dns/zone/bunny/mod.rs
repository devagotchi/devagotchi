//! Bunny DNS through the bunny.net API, with an API key sent as the catalog entry says (the
//! `AccessKey` header). Read on 2026-12-23 from bunny.net's two OpenAPI files
//! (https://bunny.net/docs/api-reference/core/openapi.json and the newer
//! https://core-api-public-docs.b-cdn.net/docs/v3/public.json), its documentation
//! (https://bunny.net/docs/reference/bunnynet-api-overview, `.../docs/dns/records.md`,
//! `.../docs/dns/nameservers.md`, `.../docs/cdn/cdn-acceleration.md`,
//! `.../docs/account/scoped-api-keys.md`) and its own CLI (https://github.com/BunnyWay/cli,
//! `packages/cli/src/commands/dns/`), using only the calls both files document:
//!
//! - `GET /dnszone?search=&page=&perPage=` lists the account's zones (`Items`, `HasMoreItems`;
//!   `perPage` 5 to 1000), each with its `Id` (a number), `Domain` and `NameserversDetected`;
//!   the zone of a name is the one whose `Domain` is the name or its nearest parent exactly, as
//!   bunny.net's CLI matches it;
//! - `GET /dnszone/{id}` answers the zone with its `Records` (404 when the account has none):
//!   each an `Id`, a `Type` (a number: 0 A, 1 AAAA, 2 CNAME, 3 TXT, 4 MX, 5 Redirect, 6 Flatten,
//!   7 Pull Zone, 8 SRV, 9 CAA, 10 PTR, 11 Script, 12 NS, 13 SVCB, 14 HTTPS, 15 TLSA), a `Name`
//!   relative to the zone (empty for the zone itself), a `Value`, a `Ttl` and `Accelerated`;
//! - `PUT /dnszone/{zoneId}/records` adds a record (201), `POST /dnszone/{zoneId}/records/{id}`
//!   updates one (204), `DELETE` on it deletes it (204; 409 "The DNS Zone is being modified by
//!   another request. Retry shortly.", tried again here as a throttled call is);
//! - a refusal is 401 "The request authorization failed" with no documented body; a write
//!   bunny.net does not take is 400 with `{ErrorKey, Field, Message}` (no example values given).
//!
//! An accelerated record (CDN Acceleration: bunny.net's CDN answers for the name, "a secure
//! proxy to your origin") is read as proxied; every record is written with `Accelerated` false,
//! DNS only. No default TTL is documented: a new record is sent without one, as the CLI sends
//! "default"; an update carries the record's other fields as they are, as the CLI does, since
//! the reference does not say which an update leaves alone. TXT values are sent unquoted, as the
//! CLI's presets send them, and read as bunny.net answers them. No rate limit is documented. An
//! error is said in bunny.net's own words, never with the key.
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
//! `crate::providers::vendor` (the call), `super::model`.

use reqwest::{Method, StatusCode};
use serde_json::{Map, Value, json};

use super::model::{
    ACTIVE, Found, LISTED, NewRecord, PENDING, Record, ZoneError, absolute, plain, relative,
    segment, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "bunny";

const NEXT: &str = "Make a scoped API key in the bunny.net dashboard (Account, Scoped API keys, Create API Key) with the DNS Zone permissions to read and update this zone, and connect it again.";

/// Record types by the number bunny.net gives each, as its reference names them.
const TYPES: [&str; 16] = [
    "A", "AAAA", "CNAME", "TXT", "MX", "REDIRECT", "FLATTEN", "PULLZONE", "SRV", "CAA", "PTR",
    "SCRIPT", "NS", "SVCB", "HTTPS", "TLSA",
];

/// The fields of a record an update carries as they are (the reference's `UpdateDnsRecordModel`,
/// as bunny.net's CLI seeds an update from the record it changes).
const KEPT: [&str; 17] = [
    "Type",
    "Ttl",
    "Name",
    "Weight",
    "Priority",
    "Flags",
    "Tag",
    "Port",
    "Disabled",
    "Comment",
    "MonitorType",
    "GeolocationLatitude",
    "GeolocationLongitude",
    "LatencyZone",
    "SmartRoutingType",
    "EnviromentalVariables",
    "AutoSslIssuance",
];

/// How many zones or records one page holds: the reference's most.
const PAGE: &str = "1000";

pub struct Bunny {
    api: Vendor,
}

/// A throttled call, or a delete met while another request changes the zone ("Retry shortly").
fn throttled(answer: &Answer) -> bool {
    matches!(
        answer.status,
        StatusCode::TOO_MANY_REQUESTS | StatusCode::CONFLICT
    )
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Bunny {
        api: api.throttled_when(throttled),
    })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// A type's name from its number; a number the reference does not name, as RFC 3597 writes one.
fn kind_of(number: u64) -> String {
    usize::try_from(number)
        .ok()
        .and_then(|index| TYPES.get(index))
        .map_or_else(|| format!("TYPE{number}"), |kind| kind.to_string())
}

fn number_of(kind: &str) -> Result<usize, ZoneError> {
    TYPES
        .iter()
        .position(|known| *known == kind)
        .ok_or_else(|| failed(format!("bunny.net takes no {kind} record here.")))
}

impl Bunny {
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

    /// bunny.net's refusal in its own words: its error key, field and message, when it gives
    /// them (a 401 gives none: its status says it).
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let said = [
            json["ErrorKey"].as_str(),
            json["Field"].as_str(),
            json["Message"].as_str(),
        ]
        .into_iter()
        .flatten()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    /// The zone whose domain is `name` or its nearest parent.
    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            if let Some(found) = self.zone_named(&candidate).await? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    /// The zone whose domain is exactly `domain`, searched for page by page.
    async fn zone_named(&self, domain: &str) -> Result<Option<Found>, ZoneError> {
        let mut page = 1u32;
        loop {
            let at = page.to_string();
            let query = [("search", domain), ("page", at.as_str()), ("perPage", PAGE)];
            let answer = self.call(Method::GET, "/dnszone", &query, None).await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let zones = json["Items"]
                .as_array()
                .ok_or_else(|| failed("bunny.net's list of DNS zones was not a list."))?;
            for zone in zones {
                if zone["Domain"].as_str().map(plain).as_deref() != Some(domain) {
                    continue;
                }
                let id = zone["Id"]
                    .as_u64()
                    .ok_or_else(|| failed("bunny.net answered a DNS zone without its Id."))?;
                let status = match zone["NameserversDetected"].as_bool() {
                    Some(true) => ACTIVE,
                    Some(false) => PENDING,
                    None => LISTED,
                };
                return Ok(Some(Found {
                    id: id.to_string(),
                    name: domain.to_string(),
                    status: status.into(),
                }));
            }
            if json["HasMoreItems"].as_bool() != Some(true) {
                return Ok(None);
            }
            page += 1;
        }
    }

    fn zone_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!("/dnszone/{}", segment("bunny.net", &zone.id)?))
    }

    fn record_path(zone: &Found, id: &str) -> Result<String, ZoneError> {
        Ok(format!(
            "{}/records/{}",
            Self::zone_path(zone)?,
            segment("bunny.net", id)?
        ))
    }

    /// Every record of the zone, as bunny.net answers them.
    async fn all(&self, zone: &Found) -> Result<Vec<Value>, ZoneError> {
        let answer = self
            .call(Method::GET, &Self::zone_path(zone)?, &[], None)
            .await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let mut json = answer.json();
        match json["Records"].take() {
            Value::Array(records) => Ok(records),
            _ => Err(failed(
                "bunny.net answered the DNS zone without its records.",
            )),
        }
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let mut out = Vec::new();
        for record in self.all(zone).await? {
            let record = record_of(&record, &zone.name)?;
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
    }

    /// A name relative to the zone, as bunny.net names a record: empty for the zone itself.
    fn relative_name(zone: &Found, name: &str) -> Result<String, ZoneError> {
        relative(name, &zone.name)
            .ok_or_else(|| failed(format!("{name} is not in the zone {}.", zone.name)))
    }

    /// One write; its answer refused in bunny.net's words.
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

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let body = json!({
            "Type": number_of(record.kind)?,
            "Name": Self::relative_name(zone, record.name)?,
            "Value": record.content,
            "Accelerated": false,
        });
        let path = format!("{}/records", Self::zone_path(zone)?);
        self.write(Method::PUT, &path, Some(body)).await
    }

    /// The record `id` given `record`'s value, DNS only, its other fields as they are.
    async fn replace(
        &self,
        zone: &Found,
        id: &str,
        record: NewRecord<'_>,
    ) -> Result<(), ZoneError> {
        let held = self
            .all(zone)
            .await?
            .into_iter()
            .find(|held| held["Id"].as_u64().map(|held| held.to_string()).as_deref() == Some(id))
            .ok_or_else(|| failed(format!("bunny.net no longer holds the record {id}.")))?;
        let mut body = Map::new();
        for field in KEPT {
            if let Some(value) = held.get(field).filter(|value| !value.is_null()) {
                body.insert(field.to_string(), value.clone());
            }
        }
        body.insert("Type".into(), json!(number_of(record.kind)?));
        body.insert("Value".into(), json!(record.content));
        body.insert("Accelerated".into(), json!(false));
        let path = Self::record_path(zone, id)?;
        self.write(Method::POST, &path, Some(Value::Object(body)))
            .await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let path = Self::record_path(zone, id)?;
        self.write(Method::DELETE, &path, None).await
    }
}

impl Adapter for Bunny {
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

/// A record as bunny.net answers it: a number for its id and its type, its name relative to the
/// zone, accelerated when its CDN answers for it.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let number = |field: &str| {
        value[field]
            .as_u64()
            .ok_or_else(|| failed(format!("bunny.net answered a record without its {field}.")))
    };
    let id = number("Id")?;
    let kind = kind_of(number("Type")?);
    let name = value["Name"].as_str().unwrap_or_default();
    Ok(Record {
        id: id.to_string(),
        kind,
        name: absolute(name, zone),
        content: value["Value"].as_str().unwrap_or_default().to_string(),
        proxied: value["Accelerated"].as_bool().unwrap_or(false),
    })
}
