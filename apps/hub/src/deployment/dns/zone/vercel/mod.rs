//! Vercel's DNS through its REST API, with an access token sent as the catalog entry says (a
//! bearer token), and the team's ID (`teamId`) on every call when the account names one. Read
//! from Vercel's reference on 2026-12-23 (its OpenAPI file, https://vercel.com/openapi.json;
//! https://vercel.com/docs/rest-api/domains/get-information-for-a-single-domain,
//! https://vercel.com/docs/rest-api/dns/list-existing-dns-records, `.../create-a-dns-record`,
//! `.../update-an-existing-dns-record`, `.../delete-a-dns-record`,
//! https://vercel.com/docs/rest-api/errors, https://vercel.com/docs/limits,
//! https://vercel.com/docs/accounts/access-tokens,
//! https://vercel.com/docs/domains/managing-dns-records,
//! https://vercel.com/docs/domains/working-with-nameservers):
//!
//! - `GET /v5/domains/{domain}` answers the domain (`name`, `serviceType`: `zeit.world` when
//!   Vercel handles its DNS, `external` when it is handled elsewhere, `na` when the service is not
//!   available), 404 `not_found` "Domain name not found" when the account holds no such domain,
//!   403 `forbidden` "You don't have access to" the domain, with `domain`, when another account or
//!   team holds it;
//! - `GET /v5/domains/{domain}/records?limit=` lists the domain's records (20 without `limit`),
//!   each `id`, `name` (relative: empty for the domain itself), `type`, `value`, `ttl`, and a
//!   `pagination.next` timestamp that, given as `until`, asks the next page;
//! - `POST /v2/domains/{domain}/records` (`name`, `type`, `value`, `ttl` from 60, its default)
//!   answers 200 with the new record's `uid`; `PATCH /v1/domains/records/{recordId}` changes one;
//!   `DELETE /v2/domains/{domain}/records/{recordId}` removes one (200, `{}`);
//! - a refusal is `{"error": {"code", "message"}}`: a wrong, expired or deleted token is 403
//!   `forbidden` "Not authorized" with `invalidToken`; over a rate limit (50 record creations
//!   and 50 updates a minute per owner, 50 lists a minute per domain), 429 `rate_limited` with
//!   `Retry-After` in seconds and the `X-RateLimit-*` headers.
//!
//! Vercel has no proxied records. A CNAME is not valid at the apex or beside other records at its
//! name (Managing DNS Records); the words of that refusal are not documented, and Vercel's own
//! are repeated. TXT goes as plain text. Records Vercel makes itself for a domain on its
//! nameservers are read like any other; it refuses their delete. A domain another team holds is
//! not taken for this account's zone: its parent is asked, and when none is the account's, that
//! refusal is said with the next step (the team's scope or ID). Not confirmed: how large `limit`
//! may be. An error is said in Vercel's own words, never with the token.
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
//! None: the token and the team are the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::model::{
    ACTIVE, Found, NewRecord, PENDING, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "vercel";
/// The time to live it sets: Vercel's default.
pub const TTL: u64 = 60;
/// How many records a page is asked for.
const PAGE: &str = "100";
/// The most pages read of one domain's records.
const PAGES: usize = 100;

const NEXT: &str = "Make an access token on the Account Tokens page (your account's Settings) scoped to the team that holds the domain, or give the team's ID with a Full Account token, and connect it again.";

pub struct Vercel {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Vercel { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// Vercel's "Domain forbidden": another account or team holds the domain; not a refused token.
fn held_elsewhere(answer: &Answer) -> bool {
    let error = &answer.json()["error"];
    answer.status == StatusCode::FORBIDDEN
        && error["domain"].is_string()
        && error["invalidToken"] != true
        && error["missingToken"] != true
}

/// A domain's `serviceType` as a zone's state.
fn state(service: &str) -> String {
    match service {
        "zeit.world" => ACTIVE.into(),
        "external" => PENDING.into(),
        "na" => "not available".into(),
        other => other.into(),
    }
}

impl Vercel {
    /// The team every call is made on behalf of, when the account names one.
    fn team(&self) -> Option<String> {
        self.api
            .filled("{team_id}")
            .ok()
            .map(|team| team.trim().to_string())
            .filter(|team| !team.is_empty())
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Answer, ZoneError> {
        let team = self.team();
        let mut pairs = query.to_vec();
        if let Some(team) = &team {
            pairs.push(("teamId", team.as_str()));
        }
        self.api
            .send(method, path, &pairs, body.map_or(Body::Empty, Body::Json))
            .await
            .map_err(ZoneError::Failed)
    }

    /// Vercel's refusal in its own words.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        let error = &json["error"];
        let said = [error["code"].as_str(), error["message"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    /// The nearest name the account holds as a domain; a domain another team holds is passed
    /// over for its parent, and said when no parent is the account's.
    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let mut elsewhere = None;
        for candidate in zone_candidates(&plain(name)) {
            let path = format!("/v5/domains/{}", segment("Vercel", &candidate)?);
            let answer = self.call(Method::GET, &path, &[], None).await?;
            if answer.status == StatusCode::NOT_FOUND {
                continue;
            }
            if held_elsewhere(&answer) {
                if elsewhere.is_none() {
                    elsewhere = Some(self.refusal(&answer));
                }
                continue;
            }
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let domain = &json["domain"];
            if domain["name"].as_str().map(plain) != Some(candidate.clone()) {
                continue;
            }
            let Some(service) = domain["serviceType"].as_str() else {
                return Err(failed("Vercel answered a domain without its serviceType."));
            };
            return Ok(Some(Found {
                id: candidate.clone(),
                name: candidate,
                status: state(service),
            }));
        }
        elsewhere.map_or(Ok(None), Err)
    }

    fn records_path(zone: &Found) -> Result<String, ZoneError> {
        Ok(format!(
            "/v2/domains/{}/records",
            segment("Vercel", &zone.id)?
        ))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let path = format!("/v5/domains/{}/records", segment("Vercel", &zone.id)?);
        let mut out = Vec::new();
        let mut until: Option<String> = None;
        for _ in 0..PAGES {
            let mut query = vec![("limit", PAGE)];
            if let Some(until) = &until {
                query.push(("until", until.as_str()));
            }
            let answer = self.call(Method::GET, &path, &query, None).await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let records = json["records"]
                .as_array()
                .ok_or_else(|| failed("Vercel's list of records was not a list."))?;
            for record in records {
                let record = record_of(record, &zone.name)?;
                if record.name == name {
                    out.push(record);
                }
            }
            let next = &json["pagination"]["next"];
            if next.is_null() {
                return Ok(out);
            }
            let next = next
                .as_u64()
                .or_else(|| next.as_f64().map(|at| at as u64))
                .ok_or_else(|| failed("Vercel gave a next page that is not a timestamp."))?;
            until = Some(next.to_string());
        }
        Err(failed(format!(
            "Vercel answered more than {PAGES} pages of records."
        )))
    }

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
        let Some(name) = relative(record.name, &zone.name) else {
            return Err(failed(format!(
                "{} is not in the zone {}.",
                record.name, zone.name
            )));
        };
        let body =
            json!({ "name": name, "type": record.kind, "value": record.content, "ttl": TTL });
        self.write(Method::POST, &Self::records_path(zone)?, Some(body))
            .await
    }

    async fn replace(&self, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let path = format!("/v1/domains/records/{}", segment("Vercel", id)?);
        let body = json!({ "value": record.content, "ttl": TTL });
        self.write(Method::PATCH, &path, Some(body)).await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let path = format!("{}/{}", Self::records_path(zone)?, segment("Vercel", id)?);
        self.write(Method::DELETE, &path, None).await
    }
}

impl Adapter for Vercel {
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
        _zone: &'a Found,
        id: &'a str,
        record: NewRecord<'a>,
    ) -> Pending<'a, ()> {
        Box::pin(self.replace(id, record))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.remove(zone, id))
    }
}

/// A record as Vercel answers it: its name relative to the domain, empty (or `@`) for the domain.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("Vercel answered a record without its {field}.")))
    };
    Ok(Record {
        id: text("id")?,
        kind: text("type")?.to_ascii_uppercase(),
        name: absolute(&text("name")?, zone),
        content: text("value")?,
        proxied: false,
    })
}
