//! NameSilo's DNS through its Domain API (`https://www.namesilo.com/api/<operation>`), with the
//! API key in every call's query as the catalog entry says. Read from NameSilo's API reference
//! (https://www.namesilo.com/api-reference, which renders with script: its operation pages were
//! read from the data it loads, `https://www.namesilo.com/api-reference/pages?uid=dns/dns-list-records`,
//! `…uid=dns/dns-add-record`, `…uid=dns/dns-update-record`, `…uid=dns/dns-delete-record`,
//! `…uid=domains/get-domain-info`, `…uid=account/get-account-balance`; its Request Formatting,
//! Standard Response Format and Response Codes from the script it loads) and NameSilo's support
//! articles (https://www.namesilo.com/support/v2/articles/domain-manager/dns-manager,
//! `…/dns-troubleshooting`, `…/account-options/api-manager`) on 2026-12-23:
//!
//! - every operation is a GET with `version=1`, `type` (`xml` or `json`) and `key`; this asks for
//!   XML, whose examples are well-formed and list records as repeated `<resource_record>`
//!   elements (the JSON example of `dnsListRecords` is not valid JSON);
//! - every answer is `<namesilo><request>…</request><reply><code>…</code><detail>…</detail>…`;
//!   code 300 is success. 109 no key, 110 an invalid key, 111 an invalid user, 112 a
//!   sub-account, 113 a key used from an address its API Manager does not list, 120 a key not
//!   sent as a GET: refusals of the key. 200 "Domain is not active, or does not belong to this
//!   user"; 280 "DNS modification error"; 400 "Existing API request is still processing -
//!   request will need to be re-submitted", which is tried again like a 429;
//! - `getDomainInfo?domain=` answers a domain of the account with its `<nameservers>`: NameSilo's
//!   DNS answers only on NS1, NS2 and NS3.DNSOWL.COM, so the zone is active when every
//!   nameserver is one of them, pending otherwise;
//! - `dnsListRecords?domain=` answers every record of the domain: `record_id`, `type`, `host`
//!   (the full name), `value`, `ttl`, `distance`;
//! - `dnsAddRecord` (`rrtype`, `rrhost` without the domain, `rrvalue`, `rrttl`, default 7207)
//!   answers the new `record_id`; `dnsUpdateRecord` (`rrid`, `rrhost`, `rrvalue`, `rrttl`: the
//!   type stays) gives the record a new `record_id`; `dnsDeleteRecord` (`rrid`).
//!
//! Not confirmed: the HTTP status of a refusal (the code in the reply is read, whatever the
//! status); what `rrhost` is for the domain itself (an empty one is sent); whether a CNAME may
//! share a name (NameSilo's refusal is said in its words); the words of any code but 300 (the
//! reply's `detail` is repeated as it comes). NameSilo has no proxied records. TXT text is sent
//! as it is. An answer that does not read is never taken for an empty zone.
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
//! `crate::ops::providers::vendor` (the call), `super::model`, `roxmltree`.

use reqwest::{Method, StatusCode};

use super::model::{
    ACTIVE, Found, LISTED, NewRecord, PENDING, Record, ZoneError, plain, relative, zone_candidates,
};
use super::{Adapter, Pending, not_done};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the DNS catalog.
pub const ID: &str = "namesilo";
/// The time to live of a record it makes or changes: NameSilo's default.
pub const TTL: u64 = 7207;
/// The ending of NameSilo's own nameservers (NS1, NS2, NS3.DNSOWL.COM).
const OWN: &str = ".dnsowl.com";
/// The code of a successful operation.
const SUCCESS: &str = "300";
/// The codes that refuse the key: none given, invalid, its user, a sub-account, the calling
/// address, not sent as a GET.
const REFUSALS: [&str; 6] = ["109", "110", "111", "112", "113", "120"];
/// The codes that say a name is not a domain of the account: not one of its domains, not a
/// domain's syntax, not a name NameSilo takes.
const NOT_HELD: [&str; 3] = ["200", "114", "267"];
/// The code of a call refused while another is still being processed.
const BUSY: &str = "400";

const NEXT: &str = "Generate a new API key in NameSilo's API Manager (sign in, then API Manager: the key is shown only once) with the main account, not a sub-account; leave its IP address fields blank or list the hub's public address, and connect the key again.";

pub struct NameSilo {
    api: Vendor,
}

/// NameSilo's throttling: a 429, or its code 400 (another call is still being processed).
fn throttled(answer: &Answer) -> bool {
    answer.status == StatusCode::TOO_MANY_REQUESTS
        || said(&answer.text).is_some_and(|(code, _)| code == BUSY)
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(NameSilo {
        api: api.throttled_when(throttled),
    })
}

fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// The `<reply>` of an answer.
fn reply<'a, 'input>(
    document: &'a roxmltree::Document<'input>,
) -> Option<roxmltree::Node<'a, 'input>> {
    document
        .root_element()
        .children()
        .find(|node| node.has_tag_name("reply"))
}

/// The text of `node`'s child `name`, empty when the child is; none when there is no such child.
fn child(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .find(|child| child.has_tag_name(name))
        .map(|child| child.text().unwrap_or_default().trim().to_string())
}

/// An answer's code and detail; none when it is not NameSilo's XML reply.
fn said(text: &str) -> Option<(String, String)> {
    let document = roxmltree::Document::parse(text).ok()?;
    let reply = reply(&document)?;
    Some((
        child(reply, "code")?,
        child(reply, "detail").unwrap_or_default(),
    ))
}

/// What NameSilo said to one operation.
enum Said {
    /// Code 300: the answer's text.
    Done(String),
    /// Another code, with its detail.
    Not {
        code: String,
        detail: String,
        answer: Answer,
    },
}

impl NameSilo {
    /// One operation, `params` beside the version and the type; its answer read.
    async fn operation(&self, operation: &str, params: &[(&str, &str)]) -> Result<Said, ZoneError> {
        let mut query = vec![("version", "1"), ("type", "xml")];
        query.extend_from_slice(params);
        let answer = self
            .api
            .send(
                Method::GET,
                &format!("/api/{operation}"),
                &query,
                Body::Empty,
            )
            .await
            .map_err(ZoneError::Failed)?;
        let Some((code, detail)) = said(&answer.text) else {
            return Err(not_done(
                &self.api,
                &answer,
                "its answer was not its XML reply",
                false,
                NEXT,
            ));
        };
        if answer.status.is_success() && code == SUCCESS {
            Ok(Said::Done(answer.text))
        } else {
            Ok(Said::Not {
                code,
                detail,
                answer,
            })
        }
    }

    /// NameSilo's refusal in its own words.
    fn refusal(&self, code: &str, detail: &str, answer: &Answer) -> ZoneError {
        let said = format!("{code} {detail}");
        not_done(
            &self.api,
            answer,
            said.trim(),
            REFUSALS.contains(&code),
            NEXT,
        )
    }

    /// An operation that must succeed: its answer's text, or NameSilo's refusal.
    async fn done(&self, operation: &str, params: &[(&str, &str)]) -> Result<String, ZoneError> {
        match self.operation(operation, params).await? {
            Said::Done(text) => Ok(text),
            Said::Not {
                code,
                detail,
                answer,
            } => Err(self.refusal(&code, &detail, &answer)),
        }
    }

    async fn find_zone(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        for candidate in zone_candidates(&plain(name)) {
            let text = match self
                .operation("getDomainInfo", &[("domain", candidate.as_str())])
                .await?
            {
                Said::Done(text) => text,
                Said::Not { code, .. } if NOT_HELD.contains(&code.as_str()) => continue,
                Said::Not {
                    code,
                    detail,
                    answer,
                } => return Err(self.refusal(&code, &detail, &answer)),
            };
            return Ok(Some(Found {
                id: candidate.clone(),
                name: candidate,
                status: status(&text)?.into(),
            }));
        }
        Ok(None)
    }

    async fn list(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        let name = plain(name);
        let text = self
            .done("dnsListRecords", &[("domain", zone.id.as_str())])
            .await?;
        let document = roxmltree::Document::parse(&text)
            .map_err(|_| failed("NameSilo's list of records was not XML."))?;
        let reply = reply(&document).ok_or_else(|| failed("NameSilo answered no reply."))?;
        let mut out = Vec::new();
        for node in reply
            .children()
            .filter(|node| node.has_tag_name("resource_record"))
        {
            let field = |name: &str| {
                child(node, name).ok_or_else(|| {
                    failed(format!("NameSilo answered a record without its {name}."))
                })
            };
            let host = plain(&field("host")?);
            if host != name {
                continue;
            }
            out.push(Record {
                id: field("record_id")?,
                kind: field("type")?.to_ascii_uppercase(),
                name: host,
                content: field("value")?,
                proxied: false,
            });
        }
        Ok(out)
    }

    /// `name` as NameSilo's `rrhost` takes it: without the domain, empty for the domain itself.
    fn host(zone: &Found, name: &str) -> Result<String, ZoneError> {
        relative(name, &zone.name)
            .ok_or_else(|| failed(format!("{name} is not in the zone {}.", zone.name)))
    }

    async fn add(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let host = Self::host(zone, record.name)?;
        let ttl = TTL.to_string();
        let params = [
            ("domain", zone.id.as_str()),
            ("rrtype", record.kind),
            ("rrhost", host.as_str()),
            ("rrvalue", record.content),
            ("rrttl", ttl.as_str()),
        ];
        self.done("dnsAddRecord", &params).await.map(|_| ())
    }

    async fn change(&self, zone: &Found, id: &str, record: NewRecord<'_>) -> Result<(), ZoneError> {
        let host = Self::host(zone, record.name)?;
        let ttl = TTL.to_string();
        let params = [
            ("domain", zone.id.as_str()),
            ("rrid", id),
            ("rrhost", host.as_str()),
            ("rrvalue", record.content),
            ("rrttl", ttl.as_str()),
        ];
        self.done("dnsUpdateRecord", &params).await.map(|_| ())
    }

    async fn remove(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        let params = [("domain", zone.id.as_str()), ("rrid", id)];
        self.done("dnsDeleteRecord", &params).await.map(|_| ())
    }
}

/// A domain's state from `getDomainInfo`: active on NameSilo's own nameservers, pending on any
/// other; listed when it names none.
fn status(text: &str) -> Result<&'static str, ZoneError> {
    let document = roxmltree::Document::parse(text)
        .map_err(|_| failed("NameSilo's answer for the domain was not XML."))?;
    let reply = reply(&document).ok_or_else(|| failed("NameSilo answered no reply."))?;
    let Some(servers) = reply
        .children()
        .find(|node| node.has_tag_name("nameservers"))
    else {
        return Ok(LISTED);
    };
    let names: Vec<String> = servers
        .children()
        .filter(|node| node.has_tag_name("nameserver"))
        .map(|node| plain(node.text().unwrap_or_default()))
        .collect();
    Ok(
        if !names.is_empty() && names.iter().all(|name| name.ends_with(OWN)) {
            ACTIVE
        } else {
            PENDING
        },
    )
}

impl Adapter for NameSilo {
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
