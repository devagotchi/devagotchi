//! Cloudflare's DNS through its API v4, with the API token the operator made from Cloudflare's
//! "Edit zone DNS" template, sent as a bearer token to the base the catalog entry names. Read
//! from Cloudflare's API reference on 2026-12-21:
//!
//! - `GET /zones?name=` lists the zones the token reaches by name (`name` matches exactly);
//! - `GET /zones/{zone}/dns_records?name=` lists a name's records (`name` is the alias of
//!   `name.exact`, case-insensitive; the full name, in Punycode);
//! - `POST /zones/{zone}/dns_records`, `PUT /zones/{zone}/dns_records/{id}` (overwrite) and
//!   `DELETE /zones/{zone}/dns_records/{id}`, with `type`, `name`, `content`, `ttl` (1 is
//!   automatic) and `proxied`;
//! - every answer is `{success, errors: [{code, message}], messages, result}`.
//!
//! A/AAAA records cannot share a name with a CNAME there, so a CNAME is deleted before an address
//! takes its name. Not confirmed by the reference: whether a token from that template alone (DNS
//! Write on one zone) may list its zone, which `GET /zones` documents under Zone Read; a refusal
//! there says to add Zone › Zone › Read. An error is said in Cloudflare's own words and codes,
//! never with the token.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`Cloudflare`], for `super::Zone`.
//!
//! # Settings
//!
//! None: the token is the caller's.
//!
//! # Depends on
//!
//! `devagotchi-providers` (the entry's base and bearer template), `reqwest`.

use std::collections::BTreeMap;
use std::time::Duration;

use devagotchi_providers::{Auth, Connect, Provider, fill};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::model::{Found, NewRecord, Record, ZoneError, plain, zone_candidates};

/// Its id in the DNS catalog.
pub const ID: &str = "cloudflare";
/// Its name, for the words around an answer.
pub const NAME: &str = "Cloudflare";

/// Cloudflare's API, as one token reaches it. Holds the token: never printed (no `Debug`).
pub struct Cloudflare {
    http: reqwest::Client,
    base: String,
    token: String,
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

impl Cloudflare {
    /// The API at the entry's base (or `base`, the tests' stand-in) with the entry's bearer
    /// credential filled in from `credentials`.
    pub fn open(
        provider: &Provider,
        credentials: &BTreeMap<String, String>,
        base: Option<&str>,
    ) -> Result<Self, ZoneError> {
        let Connect::Api {
            base: entry_base,
            auth: Auth::Bearer { credential },
            ..
        } = &provider.connect
        else {
            return Err(failed(
                "The Cloudflare entry in the catalog does not name an API with a bearer token.",
            ));
        };
        let token = fill(credential, credentials).map_err(|which| {
            failed(format!(
                "The Cloudflare account has no {which}: connect it again."
            ))
        })?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            // A redirect could carry the token to another host.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| failed(format!("No HTTP client for Cloudflare: {error}")))?;
        Ok(Self {
            http,
            base: base.unwrap_or(entry_base).trim_end_matches('/').to_string(),
            token,
        })
    }

    /// One call: its `result`, or Cloudflare's refusal in its own words.
    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Value, ZoneError> {
        let mut url = format!("{}{path}", self.base);
        if !query.is_empty() {
            url.push('?');
            url.push_str(
                &form_urlencoded::Serializer::new(String::new())
                    .extend_pairs(query)
                    .finish(),
            );
        }
        let mut request = self.http.request(method, url).bearer_auth(&self.token);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.map_err(|error| {
            failed(format!(
                "Cloudflare could not be reached: {}",
                error.without_url()
            ))
        })?;
        let status = response.status();
        let answer: Value = response.json().await.unwrap_or(Value::Null);
        let said = errors_of(&answer);
        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            return Err(ZoneError::Refused(format!(
                "Cloudflare refused the token ({status}{said}). Make one from the \"Edit zone DNS\" template with Zone › Zone › Read added, limited to the domain, at dash.cloudflare.com/profile/api-tokens, and connect it again."
            )));
        }
        if !status.is_success() || answer["success"] != Value::Bool(true) {
            return Err(failed(format!("Cloudflare answered {status}{said}.")));
        }
        Ok(answer["result"].clone())
    }

    /// The zone that holds `name`: `name` itself or its nearest parent this token reaches.
    pub async fn find(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let result = self
                .call(
                    Method::GET,
                    "/zones",
                    &[("name", candidate.as_str()), ("per_page", "5")],
                    None,
                )
                .await
                .map_err(|error| match error {
                    ZoneError::Refused(message) => ZoneError::Refused(format!(
                        "{message} Listing its zones takes Zone › Zone › Read beside Zone › DNS › Edit."
                    )),
                    other => other,
                })?;
            let zones = result
                .as_array()
                .ok_or_else(|| failed("Cloudflare's list of zones was not a list."))?;
            if let Some(zone) = zones.iter().find(|zone| {
                zone["name"].as_str().map(plain).as_deref() == Some(candidate.as_str())
            }) {
                return Ok(Some(Found {
                    id: id_of(zone)?,
                    name: candidate,
                    status: zone["status"].as_str().unwrap_or("unknown").to_string(),
                }));
            }
        }
        Ok(None)
    }

    pub async fn records(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let result = self
            .call(
                Method::GET,
                &format!("/zones/{}/dns_records", segment(&zone.id)?),
                &[("name", name.as_str()), ("per_page", "100")],
                None,
            )
            .await?;
        let records = result
            .as_array()
            .ok_or_else(|| failed("Cloudflare's list of records was not a list."))?;
        records
            .iter()
            .map(record_of)
            // `name` is an exact match there; this holds the answer to it.
            .filter(|record| match record {
                Ok(record) => record.name == name,
                Err(_) => true,
            })
            .collect()
    }

    pub async fn create(&self, zone: &Found, record: &NewRecord<'_>) -> Result<Record, ZoneError> {
        let result = self
            .call(
                Method::POST,
                &format!("/zones/{}/dns_records", segment(&zone.id)?),
                &[],
                Some(body_of(record)),
            )
            .await?;
        record_of(&result)
    }

    pub async fn overwrite(
        &self,
        zone: &Found,
        id: &str,
        record: &NewRecord<'_>,
    ) -> Result<Record, ZoneError> {
        let result = self
            .call(
                Method::PUT,
                &format!("/zones/{}/dns_records/{}", segment(&zone.id)?, segment(id)?),
                &[],
                Some(body_of(record)),
            )
            .await?;
        record_of(&result)
    }

    pub async fn delete(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        self.call(
            Method::DELETE,
            &format!("/zones/{}/dns_records/{}", segment(&zone.id)?, segment(id)?),
            &[],
            None,
        )
        .await?;
        Ok(())
    }
}

/// A record as Cloudflare takes it: DNS only, automatic time to live.
fn body_of(record: &NewRecord<'_>) -> Value {
    json!({
        "type": record.kind,
        "name": record.name,
        "content": record.content,
        "ttl": 1,
        "proxied": false,
    })
}

/// Cloudflare's errors, as `: code message; code message`, or nothing.
fn errors_of(answer: &Value) -> String {
    let said: Vec<String> = answer["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|error| {
            let message = error["message"].as_str().unwrap_or("no message");
            match error["code"].as_u64() {
                Some(code) => format!("{code} {message}"),
                None => message.to_string(),
            }
        })
        .collect();
    if said.is_empty() {
        String::new()
    } else {
        format!(": {}", said.join("; "))
    }
}

/// An id Cloudflare gave, checked before it goes into a path.
fn segment(id: &str) -> Result<&str, ZoneError> {
    if !id.is_empty() && id.len() <= 64 && id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        Ok(id)
    } else {
        Err(failed(format!(
            "Cloudflare gave an id that is not one: {id:?}."
        )))
    }
}

fn id_of(value: &Value) -> Result<String, ZoneError> {
    let id = value["id"]
        .as_str()
        .ok_or_else(|| failed("Cloudflare answered something without an id."))?;
    Ok(segment(id)?.to_string())
}

fn record_of(value: &Value) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("Cloudflare answered a record without its {field}.")))
    };
    Ok(Record {
        id: id_of(value)?,
        kind: text("type")?.to_ascii_uppercase(),
        name: plain(&text("name")?),
        content: text("content")?,
        proxied: value["proxied"].as_bool().unwrap_or(false),
    })
}
