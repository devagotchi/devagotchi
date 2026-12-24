//! Azure DNS through Azure Resource Manager's REST API (api-version 2018-05-01), each call with
//! an OAuth 2.0 access token for a Microsoft Entra app, asked of the Microsoft identity platform
//! with the client credentials grant as the catalog entry says (`providers::vendor::token`).
//! Read from Microsoft's references on 2026-12-23:
//! https://learn.microsoft.com/en-us/rest/api/dns/zones/list-by-resource-group?view=rest-dns-2018-05-01,
//! https://learn.microsoft.com/en-us/rest/api/dns/record-sets/list-by-dns-zone?view=rest-dns-2018-05-01,
//! `.../record-sets/create-or-update?...`, `.../record-sets/delete?...`,
//! https://learn.microsoft.com/en-us/azure/dns/dns-zones-records,
//! https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-client-creds-grant-flow,
//! https://learn.microsoft.com/en-us/rest/api/azure/,
//! https://learn.microsoft.com/en-us/azure/azure-resource-manager/management/request-limits-and-throttling
//! and the API's OpenAPI file (https://github.com/Azure/azure-rest-api-specs,
//! `specification/dns/resource-manager/Microsoft.Network/Dns/stable/2018-05-01/dns.json`):
//!
//! - `POST https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token` with
//!   `grant_type=client_credentials`, the client's id and secret and the scope
//!   `https://management.azure.com/.default` answers `access_token` and `expires_in`; a refusal
//!   is `{"error", "error_description"}` (`invalid_client`, AADSTS7000215 for a wrong secret);
//! - `GET /subscriptions/{id}/resourceGroups/{group}/providers/Microsoft.Network/dnsZones` lists
//!   the group's zones (`value`, each `name` and `properties.zoneType`), up to `$top` a page and
//!   a `nextLink` (with its `$skipToken`) while there are more;
//! - `GET .../dnsZones/{zone}/recordsets` lists the zone's record sets the same way, each `name`
//!   relative to the zone (`@` for the zone itself), `type` (`Microsoft.Network/dnsZones/A`),
//!   `properties.TTL` and its records by type (`ARecords[].ipv4Address`,
//!   `AAAARecords[].ipv6Address`, `CNAMERecord.cname`, `TXTRecords[].value`, a list of strings
//!   of at most 255 characters each), or `properties.targetResource` for an alias record set;
//! - `PUT .../dnsZones/{zone}/{type}/{name}` makes the set hold exactly what is sent (200
//!   updated, 201 created); `DELETE` removes it (200, or 204 when there was none);
//! - every call carries `api-version=2018-05-01`; a refusal is `{"error": {"code", "message"}}`
//!   (403 `AuthorizationFailed`, 404 `ResourceNotFound`); throttling is 429 with `Retry-After`.
//!
//! Azure DNS keeps record sets: a record's id here is its set's name, type and value
//! (`value_id`), and each change rewrites the set from what was just read (no `If-Match`: the
//! hub's calls carry no header of their own). A CNAME set holds one record and no other set may
//! share its name. Azure has no proxied records; an alias record set at a host is left alone.
//! Not confirmed by the docs: Resource Manager's words for a token it does not take, the words
//! of a set refused beside a CNAME, and that it reads `@` and `*` sent as `%40` and `%2A` (the
//! OpenAPI file marks the name `x-ms-skip-url-encoding`). Azure does not say whether a zone is
//! delegated to it, so the zone is said to be listed. Never a credential in an error.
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
//! None: the app's credentials are the caller's.
//!
//! # Depends on
//!
//! `crate::providers::vendor` (the call and its token), `super::model`.

use reqwest::Method;
use serde_json::{Map, Value, json};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, absolute, of_value_id, plain, relative, segment,
    value_id, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::providers::vendor::{Answer, Body, Vendor, token};

/// Its id in the DNS catalog.
pub const ID: &str = "azure-dns";
/// The time to live of a set it makes: Azure names no default; its reference's examples use this.
pub const TTL: u64 = 3600;
/// The API version every call names.
const API_VERSION: &str = "2018-05-01";
/// How many items a page is asked for (Azure's own default).
const PAGE: &str = "100";
/// The most pages read of one list: a zone holds at most 10,000 record sets by default.
const PAGES: usize = 100;
/// The longest string of a TXT record.
const TXT_STRING: usize = 255;

const NEXT: &str = "Check the app's tenant ID, client ID and client secret (Entra ID, App registrations, Certificates & secrets: a new client secret if it expired), give the app DNS Zone Contributor on the zone's resource group, and connect it again.";

pub struct AzureDns {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(AzureDns { api })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One record set as Azure DNS holds it.
struct Set {
    /// The full name.
    name: String,
    kind: String,
    ttl: u64,
    values: Vec<String>,
    /// Its metadata, kept when the set is rewritten.
    metadata: Value,
    /// Neither an alias record set nor of a type the hub cannot read.
    plain: bool,
}

/// The text of `item`'s field `key`.
fn text(item: &Value, key: &str) -> String {
    item[key].as_str().unwrap_or_default().to_string()
}

/// The values of a set of `kind`, one string a record; none for a type the hub does not read.
fn values_of(kind: &str, properties: &Value) -> Option<Vec<String>> {
    let each = |field: &str, read: &dyn Fn(&Value) -> String| -> Vec<String> {
        properties[field]
            .as_array()
            .map(|items| items.iter().map(read).collect())
            .unwrap_or_default()
    };
    Some(match kind {
        "A" => each("ARecords", &|item: &Value| text(item, "ipv4Address")),
        "AAAA" => each("AAAARecords", &|item: &Value| text(item, "ipv6Address")),
        "CNAME" => properties["CNAMERecord"]["cname"]
            .as_str()
            .map(|target| vec![target.to_string()])
            .unwrap_or_default(),
        "TXT" => each("TXTRecords", &|item: &Value| {
            item["value"]
                .as_array()
                .map(|parts| parts.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default()
        }),
        "MX" => each("MXRecords", &|item: &Value| text(item, "exchange")),
        "NS" => each("NSRecords", &|item: &Value| text(item, "nsdname")),
        "PTR" => each("PTRRecords", &|item: &Value| text(item, "ptrdname")),
        "SRV" => each("SRVRecords", &|item: &Value| {
            format!(
                "{} {} {} {}",
                item["priority"],
                item["weight"],
                item["port"],
                item["target"].as_str().unwrap_or_default()
            )
        }),
        "CAA" => each("caaRecords", &|item: &Value| {
            format!(
                "{} {} \"{}\"",
                item["flags"],
                item["tag"].as_str().unwrap_or_default(),
                item["value"].as_str().unwrap_or_default()
            )
        }),
        "SOA" => properties["SOARecord"]["host"]
            .as_str()
            .map(|host| vec![host.to_string()])
            .unwrap_or_default(),
        _ => return None,
    })
}

/// A TXT value as the API takes it: strings of at most 255 characters.
fn strings(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    if chars.is_empty() {
        return vec![String::new()];
    }
    chars
        .chunks(TXT_STRING)
        .map(|part| part.iter().collect())
        .collect()
}

/// The body that makes a set hold exactly its values.
fn body_of(set: &Set) -> Result<Value, ZoneError> {
    let mut properties = Map::new();
    properties.insert("TTL".into(), set.ttl.into());
    if set.metadata.is_object() {
        properties.insert("metadata".into(), set.metadata.clone());
    }
    let values = &set.values;
    let (field, records) = match set.kind.as_str() {
        "A" => (
            "ARecords",
            values.iter().map(|v| json!({ "ipv4Address": v })).collect(),
        ),
        "AAAA" => (
            "AAAARecords",
            values.iter().map(|v| json!({ "ipv6Address": v })).collect(),
        ),
        "TXT" => (
            "TXTRecords",
            values
                .iter()
                .map(|v| json!({ "value": strings(v) }))
                .collect(),
        ),
        "CNAME" => match values.as_slice() {
            [target] => ("CNAMERecord", json!({ "cname": target })),
            _ => {
                return Err(failed(format!(
                    "Azure DNS holds one CNAME record at a name, and {} would hold {}.",
                    set.name,
                    values.len()
                )));
            }
        },
        other => {
            return Err(failed(format!(
                "The hub writes A, AAAA, CNAME and TXT record sets at Azure DNS, not {other}."
            )));
        }
    };
    properties.insert(field.into(), records);
    Ok(json!({ "properties": properties }))
}

/// The `$skipToken` of a `nextLink`, as its name and value.
fn skip_token(link: &str) -> Option<(String, String)> {
    let url = reqwest::Url::parse(link).ok()?;
    url.query_pairs()
        .find(|(key, _)| key.eq_ignore_ascii_case("$skiptoken"))
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
}

impl AzureDns {
    async fn call(
        &self,
        method: Method,
        path: &str,
        extra: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Answer, ZoneError> {
        let mut query = vec![("api-version", API_VERSION)];
        query.extend_from_slice(extra);
        self.api
            .send(method, path, &query, body.map_or(Body::Empty, Body::Json))
            .await
            .map_err(ZoneError::Failed)
    }

    /// Azure's refusal in its own words: the token endpoint's (RFC 6749 section 5.2), given
    /// back as the call's answer, or Resource Manager's `{"error": {"code", "message"}}`.
    fn refusal(&self, answer: &Answer) -> ZoneError {
        let json = answer.json();
        if json["error"].is_string() {
            let said = token::words(answer);
            return not_done(&self.api, answer, &said, token::refused(answer), NEXT);
        }
        let error = &json["error"];
        let said = [error["code"].as_str(), error["message"].as_str()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        not_done(&self.api, answer, &said, false, NEXT)
    }

    /// The resource group's zones path, from the account's subscription and resource group.
    fn group_path(&self) -> Result<String, ZoneError> {
        let part = |template: &str, what: &str| -> Result<String, ZoneError> {
            let value = self.api.filled(template).map_err(ZoneError::Failed)?;
            segment(self.api.name(), &value).map_err(|_| {
                failed(format!(
                    "The {} account's {what} is not one the hub can put in a path: connect it again.",
                    self.api.name()
                ))
            })
        };
        Ok(format!(
            "/subscriptions/{}/resourceGroups/{}/providers/Microsoft.Network/dnsZones",
            part("{subscription_id}", "subscription ID")?,
            part("{resource_group}", "resource group")?
        ))
    }

    fn zone_path(&self, zone: &Found) -> Result<String, ZoneError> {
        Ok(format!(
            "{}/{}",
            self.group_path()?,
            segment(self.api.name(), &zone.id)?
        ))
    }

    /// The path of the set `kind` at the full name `name`.
    fn set_path(&self, zone: &Found, name: &str, kind: &str) -> Result<String, ZoneError> {
        let relative = match relative(name, &zone.name) {
            Some(name) if name.is_empty() => "@".to_string(),
            Some(name) => name,
            None => return Err(failed(format!("{name} is not in the zone {}.", zone.name))),
        };
        Ok(format!(
            "{}/{}/{}",
            self.zone_path(zone)?,
            segment(self.api.name(), kind)?,
            segment(self.api.name(), &relative)?
        ))
    }

    /// Every item of a list Azure answers in pages (`value`, then `nextLink`'s `$skipToken`).
    async fn listed(&self, path: &str, what: &str) -> Result<Vec<Value>, ZoneError> {
        let mut out = Vec::new();
        let mut skip: Option<(String, String)> = None;
        for _ in 0..PAGES {
            let mut query = vec![("$top", PAGE)];
            if let Some((key, value)) = &skip {
                query.push((key.as_str(), value.as_str()));
            }
            let answer = self.call(Method::GET, path, &query, None).await?;
            if !answer.status.is_success() {
                return Err(self.refusal(&answer));
            }
            let json = answer.json();
            let items = json["value"]
                .as_array()
                .ok_or_else(|| failed(format!("Azure DNS's list of {what} was not a list.")))?;
            out.extend(items.iter().cloned());
            match json["nextLink"].as_str().filter(|link| !link.is_empty()) {
                None => return Ok(out),
                Some(link) => {
                    skip = Some(skip_token(link).ok_or_else(|| {
                        failed(format!(
                            "Azure DNS gave a next page of {what} without its $skipToken."
                        ))
                    })?);
                }
            }
        }
        Err(failed(format!(
            "Azure DNS answered more than {PAGES} pages of {what}."
        )))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        let mut public = Vec::new();
        for zone in self.listed(&self.group_path()?, "DNS zones").await? {
            let Some(zone_name) = zone["name"].as_str() else {
                return Err(failed("Azure DNS answered a zone without its name."));
            };
            if zone["properties"]["zoneType"].as_str() != Some("Private") {
                public.push(plain(zone_name));
            }
        }
        Ok(zone_candidates(&plain(name))
            .into_iter()
            .find(|candidate| public.contains(candidate))
            .map(|name| Found {
                id: name.clone(),
                name,
                status: LISTED.into(),
            }))
    }

    /// Every record set at exactly `name`.
    async fn sets(&self, zone: &Found, name: &str) -> Result<Vec<Set>, ZoneError> {
        let name = plain(name);
        let path = format!("{}/recordsets", self.zone_path(zone)?);
        let mut out = Vec::new();
        for item in self.listed(&path, "record sets").await? {
            let (Some(set_name), Some(kind)) = (item["name"].as_str(), item["type"].as_str())
            else {
                return Err(failed(
                    "Azure DNS answered a record set without its name or type.",
                ));
            };
            let full = absolute(set_name, &zone.name);
            if full != name {
                continue;
            }
            let kind = kind.rsplit('/').next().unwrap_or(kind).to_ascii_uppercase();
            let properties = &item["properties"];
            let alias = properties["targetResource"]["id"]
                .as_str()
                .is_some_and(|id| !id.is_empty());
            let values = values_of(&kind, properties);
            out.push(Set {
                name: full,
                ttl: properties["TTL"].as_u64().unwrap_or(TTL),
                plain: !alias && values.is_some(),
                values: values.unwrap_or_default(),
                metadata: properties["metadata"].clone(),
                kind,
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
                set.values
                    .iter()
                    .map(|value| Record {
                        id: value_id(&set.name, &set.kind, value),
                        kind: set.kind.clone(),
                        name: set.name.clone(),
                        content: value.clone(),
                        proxied: false,
                    })
                    .collect::<Vec<_>>()
            })
            .collect())
    }

    /// The set `kind` at `name`, when there is one; an alias set is not the hub's to change.
    async fn set(&self, zone: &Found, name: &str, kind: &str) -> Result<Option<Set>, ZoneError> {
        match self
            .sets(zone, name)
            .await?
            .into_iter()
            .find(|set| set.kind == kind)
        {
            Some(set) if !set.plain => Err(failed(format!(
                "Azure DNS holds an alias record set ({kind} at {name}, pointing at an Azure resource): the hub leaves it alone; change or delete it in the Azure portal."
            ))),
            found => Ok(found),
        }
    }

    /// One write: the set made to hold its values, or (`DELETE`) removed.
    async fn write(&self, method: Method, zone: &Found, set: &Set) -> Result<(), ZoneError> {
        let body = if method == Method::DELETE {
            None
        } else {
            Some(body_of(set)?)
        };
        let path = self.set_path(zone, &set.name, &set.kind)?;
        let answer = self.call(method, &path, &[], body).await?;
        if !answer.status.is_success() {
            return Err(self.refusal(&answer));
        }
        Ok(())
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = plain(record.name);
        let set = match self.set(zone, &name, record.kind).await? {
            None => Set {
                name,
                kind: record.kind.to_string(),
                ttl: TTL,
                values: vec![record.content.to_string()],
                metadata: Value::Null,
                plain: true,
            },
            Some(mut set) => {
                set.values.push(record.content.to_string());
                set
            }
        };
        self.write(Method::PUT, zone, &set).await
    }

    async fn replace(
        &self,
        zone: &Found,
        id: &str,
        record: NewRecord<'_>,
    ) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to change."))?;
        let mut set = self
            .set(zone, name, kind)
            .await?
            .ok_or_else(|| failed(format!("Azure DNS no longer holds {kind} at {name}.")))?;
        set.values
            .retain(|value| value != old && value != record.content);
        set.values.push(record.content.to_string());
        self.write(Method::PUT, zone, &set).await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to delete."))?;
        let Some(mut set) = self.set(zone, name, kind).await? else {
            return Err(failed(format!(
                "Azure DNS no longer holds {kind} at {name}."
            )));
        };
        if set.values.iter().all(|value| value == old) {
            return self.write(Method::DELETE, zone, &set).await;
        }
        set.values.retain(|value| value != old);
        self.write(Method::PUT, zone, &set).await
    }
}

impl Adapter for AzureDns {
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
