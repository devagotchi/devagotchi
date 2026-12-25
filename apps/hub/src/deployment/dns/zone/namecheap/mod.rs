//! Namecheap's DNS through its XML API (`/xml.response`), with the API user, the key and the
//! whitelisted IPv4 address in every call's query as the catalog entry says. Namecheap's API
//! pages refuse automated reads; this was read on 2026-12-21 from their search excerpts
//! (https://www.namecheap.com/support/api/methods/domains-dns/set-hosts/, `.../get-hosts/`,
//! `.../domains-dns/get-list/`, https://www.namecheap.com/support/api/error-codes/), Namecheap's
//! knowledge base (https://www.namecheap.com/support/knowledgebase/article.aspx/9739/63/api-faq/)
//! and Namecheap's own SDK and its captured answers (github.com/namecheap/go-namecheap-sdk,
//! `docs/namecheap-api-v2.md`, `namecheaptest/fixtures/`):
//!
//! - a domain is its SLD and TLD (`example` and `co.uk`); `namecheap.domains.dns.getList` says
//!   whether it uses Namecheap's DNS (`IsUsingOurDNS`);
//! - `namecheap.domains.dns.getHosts` answers every host record (`<host Name Type Address
//!   MXPref TTL>`, names relative, `@` for the domain itself) and the domain's `EmailType`;
//! - `namecheap.domains.dns.setHosts` **replaces every host record of the domain** ("All host
//!   records that are not included into the API call will be deleted"): each change here reads
//!   them all, changes one, and writes them all back with the domain's `EmailType` (MX records
//!   are kept only while it is `MX`), as a form POST. There is no lock: a change made elsewhere
//!   between the read and the write is lost;
//! - every answer is HTTP 200 with `<ApiResponse Status="OK">` or `Status="ERROR"` and
//!   `<Error Number="…">`: 1011102 (the key is invalid or API access is not on), 1011150 (the
//!   calling IP is not whitelisted), 2019166 (no such domain), 2030288 (the domain is not on
//!   Namecheap's DNS); throttling is HTTP 405 or error 500000 (50 calls a minute, 700 an hour,
//!   8,000 a day a key).
//!
//! API access is on only for accounts with at least 20 domains, $50 on the balance, $50 spent in
//! two years, or an SSL purchase, and only from whitelisted IPv4 addresses. A zone holding a
//! record type this adapter cannot write back as it was (CAA, SRV and others outside
//! [`KEPT`]) is not rewritten: its records are set in Namecheap's dashboard. An answer that does
//! not read is never taken for an empty zone. Namecheap has no proxied records. A record's id
//! here is its name, type and value (`value_id`), since a rewrite may renumber Namecheap's own.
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
//! None: the credentials are the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`, `roxmltree`.

use reqwest::{Method, StatusCode};

use super::model::{
    ACTIVE, Found, NewRecord, PENDING, Record, ZoneError, absolute, of_value_id, plain, relative,
    value_id, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "namecheap";
/// The time to live of a record it makes: Namecheap's default.
pub const TTL: u64 = 1800;
/// The record types a rewrite carries over as they were.
pub const KEPT: [&str; 11] = [
    "A", "AAAA", "ALIAS", "CNAME", "FRAME", "MX", "MXE", "NS", "TXT", "URL", "URL301",
];

const NEXT: &str = "Turn API access on (Profile, Tools, Namecheap API Access: it needs 20 domains, $50 on the balance or spent in two years, or an SSL purchase), whitelist the hub's public IPv4 address there, and connect the API username and key again.";

pub struct Namecheap {
    api: Vendor,
}

/// Namecheap's throttling: HTTP 405, or error 500000.
fn throttled(answer: &Answer) -> bool {
    answer.status == StatusCode::METHOD_NOT_ALLOWED
        || answer.status == StatusCode::TOO_MANY_REQUESTS
        || answer.text.contains("Number=\"500000\"")
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Namecheap {
        api: api.throttled_when(throttled),
    })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One host record as Namecheap keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Host {
    /// Relative to the domain; `@` for the domain itself.
    name: String,
    kind: String,
    address: String,
    mx_pref: String,
    ttl: String,
}

/// What Namecheap said: OK, or its error numbers and words.
enum Said {
    Ok(String),
    Error(Vec<(String, String)>, Answer),
}

/// `setHosts`' form: every host record of `domain`, numbered from 1, and its email mode.
fn set_hosts(domain: &str, hosts: &[Host], email: Option<&str>) -> String {
    let (sld, tld) = split(domain).unwrap_or_default();
    let mut form = form_urlencoded::Serializer::new(String::new());
    form.append_pair("SLD", sld).append_pair("TLD", tld);
    if let Some(email) = email.filter(|email| !email.is_empty()) {
        form.append_pair("EmailType", email);
    }
    for (index, host) in hosts.iter().enumerate() {
        let n = index + 1;
        form.append_pair(&format!("HostName{n}"), &host.name)
            .append_pair(&format!("RecordType{n}"), &host.kind)
            .append_pair(&format!("Address{n}"), &host.address)
            .append_pair(&format!("MXPref{n}"), &host.mx_pref)
            .append_pair(&format!("TTL{n}"), &host.ttl);
    }
    form.finish()
}

/// The SLD and the TLD of a domain: `example` and `co.uk`.
fn split(domain: &str) -> Option<(&str, &str)> {
    domain.split_once('.')
}

/// An element's attribute, by name, ignoring case (Namecheap's answers do not keep one).
fn attribute<'a>(node: &roxmltree::Node<'a, 'a>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|attribute| attribute.name().eq_ignore_ascii_case(name))
        .map(|attribute| attribute.value())
}

fn element<'a, 'b>(
    document: &'b roxmltree::Document<'a>,
    name: &str,
) -> Option<roxmltree::Node<'b, 'a>> {
    document
        .descendants()
        .find(|node| node.tag_name().name().eq_ignore_ascii_case(name))
}

impl Namecheap {
    /// One command: its answer's text when Namecheap says OK, or its errors.
    async fn command(
        &self,
        command: &str,
        domain: &str,
        form: Option<String>,
    ) -> Result<Said, ZoneError> {
        let (sld, tld) =
            split(domain).ok_or_else(|| failed(format!("{domain} has no top-level domain.")))?;
        let (method, query, body) = match form {
            None => (
                Method::GET,
                vec![("Command", command), ("SLD", sld), ("TLD", tld)],
                Body::Empty,
            ),
            Some(text) => (
                Method::POST,
                vec![("Command", command)],
                Body::Text {
                    kind: "application/x-www-form-urlencoded",
                    text,
                },
            ),
        };
        let answer = self
            .api
            .send(method, "/xml.response", &query, body)
            .await
            .map_err(ZoneError::Failed)?;
        let document = roxmltree::Document::parse(&answer.text)
            .map_err(|_| not_done(&self.api, &answer, "its answer was not XML", false, NEXT))?;
        let status = element(&document, "ApiResponse")
            .and_then(|node| attribute(&node, "Status"))
            .unwrap_or_default();
        if answer.status.is_success() && status.eq_ignore_ascii_case("OK") {
            return Ok(Said::Ok(answer.text.clone()));
        }
        let errors = document
            .descendants()
            .filter(|node| node.tag_name().name().eq_ignore_ascii_case("Error"))
            .map(|node| {
                (
                    attribute(&node, "Number").unwrap_or_default().to_string(),
                    node.text().unwrap_or_default().trim().to_string(),
                )
            })
            .collect();
        Ok(Said::Error(errors, answer))
    }

    /// Namecheap's refusal in its own words.
    fn refusal(&self, errors: &[(String, String)], answer: &Answer) -> ZoneError {
        let said = errors
            .iter()
            .map(|(number, words)| format!("{number} {words}"))
            .collect::<Vec<_>>()
            .join("; ");
        let refused = errors.iter().any(|(number, _)| number.starts_with("10"));
        not_done(&self.api, answer, &said, refused, NEXT)
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let text = match self
                .command("namecheap.domains.dns.getList", &candidate, None)
                .await?
            {
                Said::Ok(text) => text,
                // 2…: about the domain (none such, not this account's): try its parent.
                Said::Error(errors, _) if errors.iter().all(|(n, _)| n.starts_with('2')) => {
                    continue;
                }
                Said::Error(errors, answer) => return Err(self.refusal(&errors, &answer)),
            };
            let document = roxmltree::Document::parse(&text)
                .map_err(|_| failed("Namecheap's answer was not XML."))?;
            let ours = element(&document, "DomainDNSGetListResult")
                .and_then(|node| attribute(&node, "IsUsingOurDNS"))
                .ok_or_else(|| failed("Namecheap did not say whether the domain uses its DNS."))?;
            return Ok(Some(Found {
                id: candidate.clone(),
                name: candidate,
                status: if ours.eq_ignore_ascii_case("true") {
                    ACTIVE
                } else {
                    PENDING
                }
                .into(),
            }));
        }
        Ok(None)
    }

    /// Every host record of the domain, and its email mode; refused unless the answer reads.
    async fn hosts(&self, zone: &Found) -> Result<(Vec<Host>, Option<String>), ZoneError> {
        let text = match self
            .command("namecheap.domains.dns.getHosts", &zone.id, None)
            .await?
        {
            Said::Ok(text) => text,
            Said::Error(errors, answer) => return Err(self.refusal(&errors, &answer)),
        };
        let document = roxmltree::Document::parse(&text)
            .map_err(|_| failed("Namecheap's host records were not XML."))?;
        let result = element(&document, "DomainDNSGetHostsResult")
            .ok_or_else(|| failed("Namecheap answered no host records, not even an empty list."))?;
        let email = attribute(&result, "EmailType").map(str::to_string);
        let mut hosts = Vec::new();
        for node in result
            .children()
            .filter(|node| node.tag_name().name().eq_ignore_ascii_case("host"))
        {
            let field = |name: &str| {
                attribute(&node, name).map(str::to_string).ok_or_else(|| {
                    failed(format!(
                        "Namecheap answered a host record without its {name}."
                    ))
                })
            };
            hosts.push(Host {
                name: field("Name")?,
                kind: field("Type")?.to_ascii_uppercase(),
                address: field("Address")?,
                mx_pref: attribute(&node, "MXPref").unwrap_or("10").to_string(),
                ttl: attribute(&node, "TTL").unwrap_or("1800").to_string(),
            });
        }
        Ok((hosts, email))
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        Ok(self
            .hosts(zone)
            .await?
            .0
            .into_iter()
            .filter(|host| absolute(&host.name, &zone.name) == name)
            .map(|host| Record {
                id: value_id(&name, &host.kind, &host.address),
                kind: host.kind,
                name: name.clone(),
                content: host.address,
                proxied: false,
            })
            .collect())
    }

    /// Every host record read, changed by `change`, and written back whole.
    async fn rewrite(
        &self,
        zone: &Found,
        change: impl FnOnce(&mut Vec<Host>) -> Result<(), ZoneError>,
    ) -> Result<(), ZoneError> {
        let (mut hosts, email) = self.hosts(zone).await?;
        if let Some(other) = hosts
            .iter()
            .find(|host| !KEPT.contains(&host.kind.as_str()))
        {
            return Err(failed(format!(
                "{} holds a {} record at Namecheap, which its API cannot be trusted to write back as it is: every change there rewrites the whole domain. Nothing was changed; set these records in Namecheap's dashboard.",
                zone.name, other.kind
            )));
        }
        change(&mut hosts)?;
        let form = set_hosts(&zone.id, &hosts, email.as_deref());
        let text = match self
            .command("namecheap.domains.dns.setHosts", &zone.id, Some(form))
            .await?
        {
            Said::Ok(text) => text,
            Said::Error(errors, answer) => return Err(self.refusal(&errors, &answer)),
        };
        let document = roxmltree::Document::parse(&text)
            .map_err(|_| failed("Namecheap's answer was not XML."))?;
        let success = element(&document, "DomainDNSSetHostsResult")
            .and_then(|node| attribute(&node, "IsSuccess"))
            .is_some_and(|success| success.eq_ignore_ascii_case("true"));
        if success {
            Ok(())
        } else {
            Err(failed(
                "Namecheap answered OK but did not say the host records were set (IsSuccess is not true); read them again.",
            ))
        }
    }

    fn relative_name(zone: &Found, name: &str) -> Result<String, ZoneError> {
        match relative(name, &zone.name) {
            Some(name) if name.is_empty() => Ok("@".into()),
            Some(name) => Ok(name),
            None => Err(failed(format!("{name} is not in the zone {}.", zone.name))),
        }
    }

    /// The host record a [`value_id`] names.
    fn position(zone: &Found, hosts: &[Host], id: &str) -> Result<usize, ZoneError> {
        let (name, kind, address) =
            of_value_id(id).ok_or_else(|| failed("the plan named no record."))?;
        hosts
            .iter()
            .position(|host| {
                absolute(&host.name, &zone.name) == name
                    && host.kind == kind
                    && host.address == address
            })
            .ok_or_else(|| {
                failed(format!(
                    "Namecheap no longer holds {kind} {address} at {name}."
                ))
            })
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let name = Self::relative_name(zone, record.name)?;
        self.rewrite(zone, |hosts| {
            hosts.push(Host {
                name,
                kind: record.kind.into(),
                address: record.content.into(),
                mx_pref: "10".into(),
                ttl: TTL.to_string(),
            });
            Ok(())
        })
        .await
    }

    async fn change(&self, zone: &Found, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        self.rewrite(zone, |hosts| {
            let at = Self::position(zone, hosts, id)?;
            hosts[at].address = record.content.into();
            Ok(())
        })
        .await
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        self.rewrite(zone, |hosts| {
            let at = Self::position(zone, hosts, id)?;
            hosts.remove(at);
            Ok(())
        })
        .await
    }
}

impl Adapter for Namecheap {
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
        Box::pin(self.change(zone, id, record))
    }

    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()> {
        Box::pin(self.remove(zone, id))
    }
}
