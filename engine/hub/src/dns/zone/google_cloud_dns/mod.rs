//! Google Cloud DNS through its REST API v1, with an OAuth 2.0 access token the catalog entry has
//! Google's token endpoint give first: a JWT signed RS256 with the service account's key, for the
//! scope `https://www.googleapis.com/auth/ndev.clouddns.readwrite` ("View and manage your DNS
//! records hosted by Google Cloud DNS"), sent as a bearer token (`providers::vendor::token`).
//! Read on 2026-12-23 from the API's discovery document
//! (https://dns.googleapis.com/$discovery/rest?version=v1), its reference
//! (https://docs.cloud.google.com/dns/docs/reference/rest/v1/managedZones, `managedZones/list`,
//! `resourceRecordSets`, `resourceRecordSets/list`, `changes`, `changes/create`), the records pages
//! (https://docs.cloud.google.com/dns/docs/records, `.../records-overview`), the quotas
//! (https://docs.cloud.google.com/dns/quotas), Google's standard errors
//! (https://docs.cloud.google.com/resource-manager/docs/core_errors, https://google.aip.dev/193,
//! `google/rpc/code.proto`) and the service-account token flow
//! (https://developers.google.com/identity/protocols/oauth2/service-account):
//!
//! - `GET /dns/v1/projects/{project}/managedZones?dnsName=` "restricts the list to return only
//!   zones with this domain name": each zone's `name` (its own, in the paths), `dnsName` (with its
//!   trailing dot), `visibility` (`public`, "can be queried from the public internet", or
//!   `private`, which never answers the domain and is never taken here); `nextPageToken` for more;
//! - `GET /dns/v1/projects/{project}/managedZones/{managedZone}/rrsets?name=` lists the record
//!   sets at a fully qualified name: `name`, `type`, `ttl`, `rrdatas` (RFC 1035 master-file
//!   form); a set with a `routingPolicy` holds no plain values and is left alone;
//! - `POST /dns/v1/projects/{project}/managedZones/{managedZone}/changes` takes a `Change`
//!   (`additions`, `deletions`, which "must match existing data exactly") and "atomically updates
//!   the ResourceRecordSet collection", answering the change with its `status`, `pending` or
//!   `done`. Every write here is one change: a set made, a set replaced by itself with one value
//!   more, changed or fewer, or a set deleted. `resourceRecordSets.patch` is not used: the records
//!   page says it needs an `update_mask` its reference does not show;
//! - an error is `{"error": {"code", "message", "errors": [{"domain", "reason", "message"}],
//!   "status"}}`: 401 `UNAUTHENTICATED`, 403 `PERMISSION_DENIED` (`forbidden`,
//!   `insufficientPermissions`), 404 `NOT_FOUND`; throttling is a 429, or a 403 with the reason
//!   `rateLimitExceeded` or `userRateLimitExceeded`, both tried again here;
//! - the token endpoint refuses a key as `{"error": "invalid_grant", "error_description":
//!   "Invalid JWT Signature."}` (a key deleted, disabled or not the account's), said as refused.
//!
//! Not confirmed by the docs: Cloud DNS's own words for a change it refuses (a CNAME beside
//! another record; "a CNAME record must always exist on its own"); that an empty list comes
//! without its `rrsets` (ProtoJSON's way, https://protobuf.dev/programming-guides/json/): an
//! answer of the list's own `kind` with no items is taken as empty, anything else that does not
//! read is an error. Cloud DNS keeps record sets: a record's id is its set's name, type and value
//! (`value_id`), and each change rewrites the set from what was just read. A TXT value is sent as
//! quoted strings of at most 255 bytes (the records overview) and answered as Cloud DNS gives it;
//! a CNAME's target is sent with its trailing dot and answered without it. The zone's state at
//! the registrar is not answered, so it is said to be listed. Never a credential in an error.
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
//! None: the project and the key are the caller's.
//!
//! # Depends on
//!
//! `crate::providers::vendor` (the call and its token), `super::model`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, of_value_id, plain, segment, value_id,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::providers::vendor::{self, Answer, Body, Vendor, token};

/// Its id in the DNS catalog.
pub const ID: &str = "google-cloud-dns";
/// The time to live of a set it makes: the value Google's own record examples use.
pub const TTL: u64 = 300;
/// Its name in the words it says itself.
const NAME: &str = "Google Cloud DNS";
/// The most pages of one list it reads.
const PAGES: usize = 20;

const NEXT: &str = "Give a service account the DNS Administrator role (roles/dns.admin) on the project that holds the zone, with the Cloud DNS API enabled there; make it a JSON key (IAM & Admin, Service accounts, Keys, Add key) and connect the whole key file again.";

pub struct GoogleCloudDns {
    api: Vendor,
}

/// The reasons of a Google error (`error.errors[].reason`).
fn reasons(json: &Value) -> Vec<String> {
    json["error"]["errors"]
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .filter_map(|error| error["reason"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// A 403 that is Google limiting the caller, not refusing it.
fn limited(answer: &Answer) -> bool {
    answer.status == StatusCode::FORBIDDEN
        && reasons(&answer.json())
            .iter()
            .any(|reason| reason == "rateLimitExceeded" || reason == "userRateLimitExceeded")
}

/// Google's throttling: a 429, or a 403 of its rate-limit reasons.
fn throttled(answer: &Answer) -> bool {
    answer.status == StatusCode::TOO_MANY_REQUESTS || limited(answer)
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(GoogleCloudDns {
        api: api.throttled_when(throttled),
    })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One record set as Cloud DNS holds it.
#[derive(Clone)]
struct Set {
    name: String,
    kind: String,
    ttl: u64,
    /// As Cloud DNS answers them (a TXT quoted, a CNAME's target with its dot).
    values: Vec<String>,
    /// A set with a routing policy: not the hub's to change.
    plain: bool,
}

impl Set {
    fn json(&self) -> Value {
        json!({ "name": format!("{}.", self.name), "type": self.kind, "ttl": self.ttl,
            "rrdatas": self.values })
    }
}

/// A value as Cloud DNS takes it: a TXT as quoted strings of at most 255 bytes, a CNAME's
/// target absolute (its trailing dot), anything else as it is.
fn wire(kind: &str, content: &str) -> String {
    match kind {
        "TXT" => txt(content),
        "CNAME" if !content.ends_with('.') => format!("{content}."),
        _ => content.to_string(),
    }
}

/// `text` as RFC 1035 character-strings: quoted, `"` and `\` escaped, at most 255 bytes each.
fn txt(text: &str) -> String {
    let mut parts = vec![String::new()];
    let mut size = 0;
    for c in text.chars() {
        if size + c.len_utf8() > 255 {
            parts.push(String::new());
            size = 0;
        }
        let part = parts.last_mut().expect("one part");
        if c == '"' || c == '\\' {
            part.push('\\');
        }
        part.push(c);
        size += c.len_utf8();
    }
    parts
        .iter()
        .map(|part| format!("\"{part}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A value as a record shows it: a CNAME's target without its trailing dot.
fn shown(kind: &str, value: &str) -> String {
    match kind {
        "CNAME" => value.trim_end_matches('.').to_string(),
        _ => value.to_string(),
    }
}

impl GoogleCloudDns {
    /// One call; its answer as JSON when it succeeded, else Google's refusal in its words.
    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Value, ZoneError> {
        let answer = self
            .api
            .send(method, path, query, body.map_or(Body::Empty, Body::Json))
            .await
            .map_err(ZoneError::Failed)?;
        if answer.status.is_success() {
            return Ok(answer.json());
        }
        Err(self.refusal(&answer))
    }

    /// Google's refusal in its own words: the token endpoint's (`invalid_grant`), or the API's
    /// status, reasons and message.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        if token::refused(answer) {
            return not_done(&self.api, answer, &token::words(answer), true, NEXT);
        }
        let json = answer.json();
        let error = &json["error"];
        let mut said: Vec<String> = error["status"]
            .as_str()
            .map(str::to_string)
            .into_iter()
            .collect();
        for reason in reasons(&json) {
            if !said.contains(&reason) {
                said.push(reason);
            }
        }
        said.extend(error["message"].as_str().map(str::to_string));
        if said.is_empty() {
            // Another of the token endpoint's errors (`invalid_scope`).
            said.push(token::words(answer));
        }
        let said = said.join(" ");
        if limited(answer) {
            return failed(format!(
                "{NAME} is limiting how often it is called ({}: {}), still after {} tries. Nothing more was changed; try again in a minute.",
                answer.status,
                self.api.scrub(&said),
                vendor::MAX_ATTEMPTS
            ));
        }
        not_done(&self.api, answer, &said, false, NEXT)
    }

    /// `/dns/v1/projects/{project}/managedZones`.
    fn zones_path(&self) -> Result<String, ZoneError> {
        let project = self.api.filled("{project_id}").map_err(ZoneError::Failed)?;
        Ok(format!(
            "/dns/v1/projects/{}/managedZones",
            segment(NAME, project.trim())?
        ))
    }

    fn zone_path(&self, zone: &Found, what: &str) -> Result<String, ZoneError> {
        Ok(format!(
            "{}/{}/{what}",
            self.zones_path()?,
            segment(NAME, &zone.id)?
        ))
    }

    /// Every item of a list (`field`, in an answer of `kind`), page by page.
    async fn listed(
        &self,
        path: &str,
        query: &[(&str, &str)],
        (field, kind): (&str, &str),
    ) -> Result<Vec<Value>, ZoneError> {
        let mut out = Vec::new();
        let mut next: Option<String> = None;
        for _ in 0..PAGES {
            let json = {
                let mut pairs = query.to_vec();
                if let Some(page) = next.as_deref() {
                    pairs.push(("pageToken", page));
                }
                self.call(Method::GET, path, &pairs, None).await?
            };
            match &json[field] {
                Value::Array(items) => out.extend(items.iter().cloned()),
                Value::Null if json["kind"].as_str() == Some(kind) => {}
                _ => return Err(failed(format!("{NAME}'s list of {field} was not a list."))),
            }
            match json["nextPageToken"]
                .as_str()
                .filter(|page| !page.is_empty())
            {
                Some(page) => next = Some(page.to_string()),
                None => return Ok(out),
            }
        }
        Err(failed(format!(
            "{NAME} answered more than {PAGES} pages of {field}."
        )))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let path = self.zones_path()?;
        for candidate in zone_candidates(&plain(name)) {
            let dns_name = format!("{candidate}.");
            let zones = self
                .listed(
                    &path,
                    &[("dnsName", dns_name.as_str())],
                    ("managedZones", "dns#managedZonesListResponse"),
                )
                .await?;
            let public = zones.iter().find(|zone| {
                zone["dnsName"].as_str().map(plain) == Some(candidate.clone())
                    && zone["visibility"]
                        .as_str()
                        .is_none_or(|visibility| visibility == "public")
            });
            if let Some(zone) = public {
                let id = zone["name"]
                    .as_str()
                    .ok_or_else(|| failed(format!("{NAME} answered a zone without its name.")))?;
                return Ok(Some(Found {
                    id: segment(NAME, id)?,
                    name: candidate,
                    status: LISTED.into(),
                }));
            }
        }
        Ok(None)
    }

    /// Every record set at exactly `name`.
    async fn sets(&self, zone: &Found, name: &str) -> Result<Vec<Set>, ZoneError> {
        let name = plain(name);
        let absolute = format!("{name}.");
        let items = self
            .listed(
                &self.zone_path(zone, "rrsets")?,
                &[("name", absolute.as_str())],
                ("rrsets", "dns#resourceRecordSetsListResponse"),
            )
            .await?;
        let mut out = Vec::new();
        for item in items {
            let (Some(set_name), Some(kind)) = (item["name"].as_str(), item["type"].as_str())
            else {
                return Err(failed(format!(
                    "{NAME} answered a record set without its name or type."
                )));
            };
            if plain(set_name) != name {
                continue;
            }
            let values = match &item["rrdatas"] {
                Value::Array(values) => values
                    .iter()
                    .map(|value| value.as_str().map(str::to_string))
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| failed(format!("{NAME} answered a value that is not text.")))?,
                Value::Null => Vec::new(),
                _ => return Err(failed(format!("{NAME}'s values of a set were not a list."))),
            };
            out.push(Set {
                name: name.clone(),
                kind: kind.to_ascii_uppercase(),
                ttl: item["ttl"].as_u64().unwrap_or(TTL),
                values,
                plain: item["routingPolicy"].is_null(),
            });
        }
        Ok(out)
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        Ok(self
            .sets(zone, name)
            .await?
            .into_iter()
            .filter(|set| set.plain)
            .flat_map(|set| {
                set.values.into_iter().map(move |value| Record {
                    id: value_id(&set.name, &set.kind, &value),
                    kind: set.kind.clone(),
                    name: set.name.clone(),
                    content: shown(&set.kind, &value),
                    proxied: false,
                })
            })
            .collect())
    }

    /// The plain set `kind` at `name`, when there is one.
    async fn set(&self, zone: &Found, name: &str, kind: &str) -> Result<Option<Set>, ZoneError> {
        let kind = kind.to_ascii_uppercase();
        Ok(self
            .sets(zone, name)
            .await?
            .into_iter()
            .find(|set| set.plain && set.kind == kind))
    }

    /// The set as read, `held`, when it holds `value` still.
    async fn holding(
        &self,
        zone: &Found,
        (name, kind, value): (&str, &str, &str),
    ) -> Result<Set, ZoneError> {
        self.set(zone, name, kind)
            .await?
            .filter(|set| set.values.iter().any(|held| held == value))
            .ok_or_else(|| failed(format!("{NAME} no longer holds {kind} {value} at {name}.")))
    }

    /// One change, made all or none: `deletions` as they were read, then `additions`.
    async fn change(
        &self,
        zone: &Found,
        deletions: &[&Set],
        additions: &[&Set],
    ) -> Result<(), ZoneError> {
        let body = json!({
            "deletions": deletions.iter().map(|set| set.json()).collect::<Vec<_>>(),
            "additions": additions.iter().map(|set| set.json()).collect::<Vec<_>>(),
        });
        let answer = self
            .call(
                Method::POST,
                &self.zone_path(zone, "changes")?,
                &[],
                Some(body),
            )
            .await?;
        match answer["status"].as_str() {
            Some("pending" | "done") => Ok(()),
            _ => Err(failed(format!(
                "{NAME} answered the change without its status."
            ))),
        }
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = plain(record.name);
        let kind = record.kind.to_ascii_uppercase();
        let value = wire(&kind, record.content);
        match self.set(zone, &name, &kind).await? {
            None => {
                let set = Set {
                    name,
                    kind,
                    ttl: TTL,
                    values: vec![value],
                    plain: true,
                };
                self.change(zone, &[], &[&set]).await
            }
            Some(set) if set.values.contains(&value) => Ok(()),
            Some(set) => {
                let mut grown = set.clone();
                grown.values.push(value);
                self.change(zone, &[&set], &[&grown]).await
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
        let set = self.holding(zone, (name, kind, old)).await?;
        let value = wire(&set.kind, record.content);
        let mut changed = set.clone();
        changed.values.retain(|held| held != old && *held != value);
        changed.values.push(value);
        self.change(zone, &[&set], &[&changed]).await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to delete."))?;
        let set = self.holding(zone, (name, kind, old)).await?;
        let mut rest = set.clone();
        rest.values.retain(|held| held != old);
        if rest.values.is_empty() {
            self.change(zone, &[&set], &[]).await
        } else {
            self.change(zone, &[&set], &[&rest]).await
        }
    }
}

impl Adapter for GoogleCloudDns {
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

#[cfg(test)]
mod tests {
    use super::{shown, txt, wire};

    #[test]
    fn a_txt_value_goes_as_quoted_strings_of_at_most_255_bytes() {
        assert_eq!(wire("TXT", "v=spf1 -all"), "\"v=spf1 -all\"");
        assert_eq!(txt("say \"hi\" \\o/"), "\"say \\\"hi\\\" \\\\o/\"");
        let long = "a".repeat(300);
        assert_eq!(
            txt(&long),
            format!("\"{}\" \"{}\"", "a".repeat(255), "a".repeat(45))
        );
        assert_eq!(txt(""), "\"\"");
    }

    #[test]
    fn a_cname_s_target_goes_absolute_and_shows_without_its_dot() {
        assert_eq!(wire("CNAME", "preview.example.net"), "preview.example.net.");
        assert_eq!(
            wire("CNAME", "preview.example.net."),
            "preview.example.net."
        );
        assert_eq!(
            shown("CNAME", "preview.example.net."),
            "preview.example.net"
        );
        assert_eq!(wire("A", "203.0.113.7"), "203.0.113.7");
    }
}
