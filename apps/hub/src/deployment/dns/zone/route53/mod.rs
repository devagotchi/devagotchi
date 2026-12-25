//! Amazon Route 53's DNS through its REST API (version 2013-04-01), each call signed with AWS
//! Signature Version 4 as the catalog entry says (region us-east-1, service `route53`;
//! `providers::vendor::sigv4`). Read from AWS's API reference on 2026-12-21:
//! https://docs.aws.amazon.com/Route53/latest/APIReference/API_ListHostedZonesByName.html,
//! `API_ListResourceRecordSets.html`, `API_ChangeResourceRecordSets.html`,
//! https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/api-requests-rest-responses.html,
//! https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/throttling-api-requests.html and
//! https://docs.aws.amazon.com/general/latest/gr/r53.html:
//!
//! - `GET /2013-04-01/hostedzonesbyname?dnsname=` lists hosted zones from that name on (a start,
//!   not a filter: the name is compared here), each `Id` (`/hostedzone/Z…`), `Name` (with its
//!   trailing dot) and `Config/PrivateZone`;
//! - `GET /2013-04-01/hostedzone/{id}/rrset?name=` lists record sets from that name on, each
//!   `Name`, `Type`, `TTL` and `ResourceRecords/ResourceRecord/Value`; an alias (`AliasTarget`)
//!   or a set with a routing policy (`SetIdentifier`) is not a plain record;
//! - `POST /2013-04-01/hostedzone/{id}/rrset` takes a `ChangeResourceRecordSetsRequest` whose
//!   changes are made all or none: `CREATE`, `UPSERT` (the set made to hold exactly the values
//!   sent), `DELETE` (which must name the set's TTL and every value exactly);
//! - a refusal is `<ErrorResponse><Error><Code>…</Code><Message>…</Message></Error>` (or
//!   `<InvalidChangeBatch><Messages><Message>…`): 403 for credentials refused, 400
//!   `InvalidChangeBatch`, 404 `NoSuchHostedZone`; throttling is a 400 `Throttling` ("Rate
//!   exceeded") or `PriorRequestNotComplete`, tried again here like a 429.
//!
//! Route 53 keeps record sets: a record's id here is its set's name, type and value
//! (`value_id`), and each change rewrites the set from what was just read. A change is accepted
//! when Route 53 answers it (`PENDING`); it reaches every Route 53 name server within about a
//! minute, and the hub does not wait for `INSYNC`. Route 53 has no proxied records; an alias
//! or a routing-policy set at a host is left alone, and a plain record beside it is refused in
//! Route 53's own words. Never a credential in an error.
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
//! None: the access key is the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call and its signature), `super::model`, `roxmltree`.

use reqwest::{Method, StatusCode};

use super::model::{
    Found, LISTED, NewRecord, Record, ZoneError, of_value_id, plain, segment, value_id,
    zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "route53";
/// The time to live of a set it makes.
pub const TTL: u64 = 300;
/// Route 53's XML namespace.
const XMLNS: &str = "https://route53.amazonaws.com/doc/2013-04-01/";

const NEXT: &str = "Make an access key for an IAM user whose policy allows route53:ListHostedZonesByName on \"*\" and route53:ListResourceRecordSets and route53:ChangeResourceRecordSets on the hosted zone, and connect it again.";

pub struct Route53 {
    api: Vendor,
}

/// Route 53's throttling: a 429 or 503, or a 400 of its own words.
fn throttled(answer: &Answer) -> bool {
    matches!(
        answer.status,
        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE
    ) || (answer.status == StatusCode::BAD_REQUEST
        && [
            "Throttling",
            "ThrottlingException",
            "PriorRequestNotComplete",
        ]
        .iter()
        .any(|code| answer.text.contains(&format!("<Code>{code}</Code>"))))
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Route53 {
        api: api.throttled_when(throttled),
    })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One record set as Route 53 holds it.
struct Set {
    name: String,
    kind: String,
    ttl: u64,
    values: Vec<String>,
    /// An alias or a routing-policy set: not the hub's to change.
    plain: bool,
}

/// The text of `node`'s first child element named `name`.
fn child<'a>(node: roxmltree::Node<'a, 'a>, name: &str) -> Option<&'a str> {
    node.children()
        .find(|child| child.tag_name().name() == name)
        .and_then(|child| child.text())
}

/// Text made safe inside an XML element.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl Route53 {
    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Body,
    ) -> Result<String, ZoneError> {
        let answer = self
            .api
            .send(method, path, query, body)
            .await
            .map_err(ZoneError::Failed)?;
        if answer.status.is_success() {
            return Ok(answer.text);
        }
        let said = match roxmltree::Document::parse(&answer.text) {
            Ok(document) => {
                // `<ErrorResponse>` names its code; `<InvalidChangeBatch>` is its own code.
                let code = document
                    .descendants()
                    .find(|node| node.tag_name().name() == "Code")
                    .and_then(|node| node.text())
                    .or(Some(document.root_element().tag_name().name()))
                    .filter(|code| *code != "ErrorResponse");
                let messages: Vec<&str> = document
                    .descendants()
                    .filter(|node| node.tag_name().name() == "Message")
                    .filter_map(|node| node.text())
                    .collect();
                code.into_iter()
                    .chain(messages)
                    .collect::<Vec<_>>()
                    .join(" ")
            }
            Err(_) => String::new(),
        };
        Err(not_done(&self.api, &answer, &said, false, NEXT))
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let text = self
                .call(
                    Method::GET,
                    "/2013-04-01/hostedzonesbyname",
                    &[("dnsname", candidate.as_str()), ("maxitems", "10")],
                    Body::Empty,
                )
                .await?;
            let document = roxmltree::Document::parse(&text)
                .map_err(|_| failed("Route 53's list of hosted zones was not XML."))?;
            let zone = document.descendants().find(|node| {
                node.tag_name().name() == "HostedZone"
                    && child(*node, "Name").map(plain) == Some(candidate.clone())
                    && node
                        .children()
                        .find(|config| config.tag_name().name() == "Config")
                        .and_then(|config| child(config, "PrivateZone"))
                        != Some("true")
            });
            if let Some(zone) = zone {
                let id = child(zone, "Id")
                    .ok_or_else(|| failed("Route 53 answered a hosted zone without its id."))?;
                return Ok(Some(Found {
                    id: segment("Route 53", id.trim_start_matches("/hostedzone/"))?,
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
        let start = format!("{name}.");
        let path = format!(
            "/2013-04-01/hostedzone/{}/rrset",
            segment("Route 53", &zone.id)?
        );
        let text = self
            .call(
                Method::GET,
                &path,
                &[("name", start.as_str()), ("maxitems", "100")],
                Body::Empty,
            )
            .await?;
        let document = roxmltree::Document::parse(&text)
            .map_err(|_| failed("Route 53's list of record sets was not XML."))?;
        let mut out = Vec::new();
        for set in document
            .descendants()
            .filter(|node| node.tag_name().name() == "ResourceRecordSet")
        {
            let (Some(set_name), Some(kind)) = (child(set, "Name"), child(set, "Type")) else {
                return Err(failed(
                    "Route 53 answered a record set without its name or type.",
                ));
            };
            // Route 53 writes a wildcard's `*` as `\052` in what it answers.
            if plain(&set_name.replace("\\052", "*")) != name {
                continue;
            }
            let has = |field: &str| set.children().any(|node| node.tag_name().name() == field);
            out.push(Set {
                name: name.clone(),
                kind: kind.to_ascii_uppercase(),
                ttl: child(set, "TTL")
                    .and_then(|ttl| ttl.parse().ok())
                    .unwrap_or(TTL),
                values: set
                    .descendants()
                    .filter(|node| node.tag_name().name() == "Value")
                    .filter_map(|node| node.text().map(str::to_string))
                    .collect(),
                plain: !has("AliasTarget")
                    && !has("SetIdentifier")
                    && !has("TrafficPolicyInstanceId"),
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
                    content: value,
                    proxied: false,
                })
            })
            .collect())
    }

    /// The plain set `kind` at `name`, when there is one.
    async fn set(&self, zone: &Found, name: &str, kind: &str) -> Result<Option<Set>, ZoneError> {
        Ok(self
            .sets(zone, name)
            .await?
            .into_iter()
            .find(|set| set.plain && set.kind == kind))
    }

    /// One change to one set, made all or none.
    async fn change(&self, zone: &Found, action: &str, set: &Set) -> Result<(), ZoneError> {
        let values: String = set
            .values
            .iter()
            .map(|value| {
                format!(
                    "<ResourceRecord><Value>{}</Value></ResourceRecord>",
                    escape(value)
                )
            })
            .collect();
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ChangeResourceRecordSetsRequest xmlns=\"{XMLNS}\"><ChangeBatch><Changes><Change><Action>{action}</Action><ResourceRecordSet><Name>{}.</Name><Type>{}</Type><TTL>{}</TTL><ResourceRecords>{values}</ResourceRecords></ResourceRecordSet></Change></Changes></ChangeBatch></ChangeResourceRecordSetsRequest>",
            escape(&set.name),
            escape(&set.kind),
            set.ttl
        );
        let path = format!(
            "/2013-04-01/hostedzone/{}/rrset",
            segment("Route 53", &zone.id)?
        );
        self.call(
            Method::POST,
            &path,
            &[],
            Body::Text {
                kind: "text/xml",
                text: body,
            },
        )
        .await?;
        Ok(())
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = plain(record.name);
        match self.set(zone, &name, record.kind).await? {
            None => {
                let set = Set {
                    name,
                    kind: record.kind.into(),
                    ttl: TTL,
                    values: vec![record.content.into()],
                    plain: true,
                };
                self.change(zone, "CREATE", &set).await
            }
            Some(mut set) => {
                set.values.push(record.content.into());
                self.change(zone, "UPSERT", &set).await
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
        let mut set = self
            .set(zone, name, kind)
            .await?
            .ok_or_else(|| failed(format!("Route 53 no longer holds {kind} at {name}.")))?;
        set.values
            .retain(|value| value != old && value != record.content);
        set.values.push(record.content.into());
        self.change(zone, "UPSERT", &set).await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let (name, kind, old) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record to delete."))?;
        let Some(mut set) = self.set(zone, name, kind).await? else {
            return Err(failed(format!(
                "Route 53 no longer holds {kind} at {name}."
            )));
        };
        if set.values.iter().all(|value| value == old) {
            return self.change(zone, "DELETE", &set).await;
        }
        set.values.retain(|value| value != old);
        self.change(zone, "UPSERT", &set).await
    }
}

impl Adapter for Route53 {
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
