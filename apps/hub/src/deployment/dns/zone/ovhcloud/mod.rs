//! OVHcloud's DNS zones through the OVHcloud API v1 (EU region), each call with an OAuth 2.0
//! access token for an OVHcloud service account, asked of OVHcloud's token endpoint with the
//! client credentials grant as the catalog entry says (`providers::vendor::token`). Read on
//! 2026-12-23 from
//! https://docs.ovhcloud.com/en/guides/account-and-service-management/account-information/authenticate-api-with-service-account,
//! https://docs.ovhcloud.com/en/guides/manage-and-operate/api/manage-service-account,
//! https://docs.ovhcloud.com/en/guides/manage-and-operate/api/first-steps,
//! the API's own schema (https://api.eu.ovhcloud.com/v1/domain.json),
//! https://docs.ovhcloud.com/en/guides/web-cloud/domains/dns-zone-cname-record-creation,
//! https://docs.ovhcloud.com/en/guides/web-cloud/domains/dns-zone-dkim (a 404's shape) and
//! OVHcloud's own Terraform provider and Go client
//! (https://raw.githubusercontent.com/ovh/terraform-provider-ovh/master/ovh/resource_domain_zone_record.go,
//! https://raw.githubusercontent.com/ovh/go-ovh/master/ovh/error.go):
//!
//! - `POST https://www.ovh.com/auth/oauth2/token` with `grant_type=client_credentials`, the
//!   service account's `client_id` and `client_secret` and `scope=all` answers `access_token`,
//!   `token_type` `Bearer` and `expires_in` (3599); each call then carries
//!   `Authorization: Bearer`;
//! - `GET /v1/domain/zone` answers the names of the account's DNS zones (`string[]`);
//! - `GET /v1/domain/zone/{zoneName}/record` answers the ids of its records (`long[]`),
//!   filtered by `fieldType` and by `subDomain` (a case-insensitive LIKE);
//!   `GET .../record/{id}` answers one: `id`, `zone`, `subDomain` (empty or null for the domain
//!   itself), `fieldType`, `target`, `ttl`;
//! - `POST .../record` (`fieldType`, `subDomain`, `target`, `ttl`) answers the record;
//!   `PUT .../record/{id}` (`subDomain`, `target`, `ttl`) and `DELETE .../record/{id}` answer
//!   nothing; each change "applies after the zone is refreshed": `POST
//!   /v1/domain/zone/{zoneName}/refresh` "applies the pending record changes to the zone", as
//!   OVHcloud's Terraform provider does after each create, update and delete;
//! - an error is `{"class", "message"}` (403 `Client::Forbidden` "User not granted for this
//!   request" without a policy, its `details` naming the IAM actions missing), a 404 `{"message":
//!   "The requested object (...) does not exist"}`; the IAM actions are `dnsZone:apiovh:get`,
//!   `dnsZone:apiovh:record/get`, `.../record/create`, `.../record/edit`, `.../record/delete` and
//!   `dnsZone:apiovh:refresh`.
//!
//! The API quotes a TXT value itself and splits a long one into 255-character strings (the
//! Terraform provider), so a TXT record is sent as its plain text and read back as OVHcloud
//! answers it, quoted. The TTL sent is 0, the Terraform provider's default (0, or at least 60).
//! A CNAME is not at the domain itself, and OVHcloud says not to put another record beside one.
//! OVHcloud has no proxied records. Not confirmed by the docs: the token endpoint's words for a
//! wrong secret, the API's for a token it does not take, how an empty `subDomain` filters (the
//! domain itself is read without the filter, every record of the zone), that the zone list holds
//! the zones a policy scoped to the zone reaches, and any rate limit. A zone's state says nothing
//! of its delegation, so the zone is said to be listed. Never a credential in an error.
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
//! None: the service account's credentials are the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call and its token), `super::model`.

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, absolute, plain, relative, segment,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor, token};

/// Its id in the DNS catalog.
pub const ID: &str = "ovhcloud";
/// The time to live it sends: 0, the default of OVHcloud's own Terraform provider.
pub const TTL: u64 = 0;
/// The DNS zones' path in the API.
const ZONES: &str = "/v1/domain/zone";

const NEXT: &str = "Check the service account's client ID and secret (OVHcloud Console, Identity and Access Management, Identities, Service account: a new service account if the secret is lost), give it a policy allowing the DNS zone's record actions and its refresh, and connect it again.";

pub struct Ovhcloud {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Ovhcloud { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// A record's relative name, as OVHcloud's `subDomain` takes it: empty for the domain itself.
fn sub_domain(name: &str, zone: &Found) -> Result<String, ZoneError> {
    relative(name, &zone.name)
        .ok_or_else(|| failed(format!("{name} is not in the zone {}.", zone.name)))
}

impl Ovhcloud {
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

    /// OVHcloud's refusal in its own words: the token endpoint's (RFC 6749 section 5.2), given
    /// back as the call's answer, or the API's `{"class", "message"}` with the IAM actions its
    /// `details` say are missing.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        if json["error"].is_string() {
            let said = token::words(answer);
            return not_done(&self.api, answer, &said, token::refused(answer), NEXT);
        }
        let mut said = [json["class"].as_str(), json["message"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(missing) = json["details"]["unauthorizedActionsByIAM"]
            .as_str()
            .filter(|missing| !missing.is_empty())
        {
            said.push_str(&format!(" (missing IAM permissions: {missing})"));
        }
        not_done(&self.api, answer, &said, false, NEXT)
    }

    fn zone_path(&self, zone: &Found) -> Result<String, ZoneError> {
        Ok(format!("{ZONES}/{}", segment(self.api.name(), &zone.id)?))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let answer = self.call(Method::GET, ZONES, &[], None).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let listed = json
            .as_array()
            .ok_or_else(|| failed("OVHcloud's list of DNS zones was not a list."))?;
        let mut held = Vec::new();
        for zone in listed {
            let zone = zone
                .as_str()
                .ok_or_else(|| failed("OVHcloud listed a DNS zone without its name."))?;
            held.push(plain(zone));
        }
        Ok(zone_candidates(&plain(name))
            .into_iter()
            .find(|candidate| held.contains(candidate))
            .map(|name| Found {
                id: name.clone(),
                name,
                status: LISTED.into(),
            }))
    }

    /// Every record at exactly `name`: the ids the list gives, each read, the name compared
    /// exactly (the `subDomain` filter is a LIKE, which also matches other names).
    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let sub = sub_domain(&name, zone)?;
        let path = format!("{}/record", self.zone_path(zone)?);
        let query: Vec<(&str, &str)> = if sub.is_empty() {
            Vec::new()
        } else {
            vec![("subDomain", sub.as_str())]
        };
        let answer = self.call(Method::GET, &path, &query, None).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        let json = answer.json();
        let ids = json
            .as_array()
            .ok_or_else(|| failed("OVHcloud's list of records was not a list."))?;
        let mut out = Vec::new();
        for id in ids {
            let id = id
                .as_u64()
                .ok_or_else(|| failed("OVHcloud listed a record without a numeric id."))?;
            let answer = self
                .call(Method::GET, &format!("{path}/{id}"), &[], None)
                .await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let record = record_of(&answer.json(), &zone.name)?;
            if record.name == name {
                out.push(record);
            }
        }
        Ok(out)
    }

    /// The zone's pending changes applied, after `what` (the change just made).
    async fn refresh(&self, zone: &Found, what: &str) -> Result<(), ZoneError> {
        let path = format!("{}/refresh", self.zone_path(zone)?);
        let answer = self.call(Method::POST, &path, &[], None).await?;
        if answer.status.is_success() {
            return Ok(());
        }
        let made = format!(
            "{what} was made, but OVHcloud did not refresh the zone {}, so it is not served yet (refresh it in the Console's DNS zone tab once the service account may): ",
            zone.name
        );
        Err(match self.refusal(&answer) {
            ZoneError::Refused(words) => ZoneError::Refused(format!("{made}{words}")),
            ZoneError::Failed(words) => ZoneError::Failed(format!("{made}{words}")),
        })
    }

    /// One change, `what`: `method` on the zone's records (`id`, the one it names), then the
    /// refresh.
    async fn write(
        &self,
        method: Method,
        zone: &Found,
        id: Option<&str>,
        what: &str,
        body: Option<Value>,
    ) -> Result<(), ZoneError> {
        let mut path = format!("{}/record", self.zone_path(zone)?);
        if let Some(id) = id {
            path.push('/');
            path.push_str(&segment(self.api.name(), id)?);
        }
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        self.refresh(zone, what).await
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let body = json!({
            "fieldType": record.kind,
            "subDomain": sub_domain(record.name, zone)?,
            "target": record.content,
            "ttl": TTL,
        });
        let what = format!("The {} record at {}", record.kind, record.name);
        self.write(Method::POST, zone, None, &what, Some(body))
            .await
    }

    async fn replace(
        &self,
        zone: &Found,
        id: &str,
        record: NewRecord<'_>,
    ) -> Result<(), ZoneError> {
        let body = json!({ "target": record.content, "ttl": TTL });
        let what = format!(
            "The change of the {} record at {}",
            record.kind, record.name
        );
        self.write(Method::PUT, zone, Some(id), &what, Some(body))
            .await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let what = format!("The deletion of record {id}");
        self.write(Method::DELETE, zone, Some(id), &what, None)
            .await
    }
}

impl Adapter for Ovhcloud {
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

/// A record as OVHcloud answers it: a number for its id, its `subDomain` relative to the zone
/// (empty or null for the domain itself), its `target` as OVHcloud keeps it.
fn record_of(value: &Value, zone: &str) -> Result<Record, ZoneError> {
    let text = |field: &str| {
        value[field]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| failed(format!("OVHcloud answered a record without its {field}.")))
    };
    let id = value["id"]
        .as_u64()
        .ok_or_else(|| failed("OVHcloud answered a record without its id."))?;
    let sub = match &value["subDomain"] {
        Value::Null => String::new(),
        Value::String(sub) => sub.clone(),
        _ => {
            return Err(failed(
                "OVHcloud answered a record whose subDomain is not text.",
            ));
        }
    };
    Ok(Record {
        id: id.to_string(),
        kind: text("fieldType")?.to_ascii_uppercase(),
        name: absolute(&sub, zone),
        content: text("target")?,
        proxied: false,
    })
}
