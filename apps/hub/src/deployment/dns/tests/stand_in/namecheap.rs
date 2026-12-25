//! Namecheap's XML API as its pages say (read 2026-12-21 through their search excerpts:
//! https://www.namecheap.com/support/api/methods/domains-dns/set-hosts/, `.../get-hosts/`,
//! `.../domains-dns/get-list/`, https://www.namecheap.com/support/api/error-codes/; the API FAQ,
//! https://www.namecheap.com/support/knowledgebase/article.aspx/9739/63/api-faq/) and as
//! Namecheap's own SDK recorded its answers (github.com/namecheap/go-namecheap-sdk,
//! `namecheaptest/fixtures/domains_dns_getHosts.xml`, `docs/namecheap-api-v2.md`): one path,
//! `/xml.response`, the command and the credentials in the query (the key checked, and the
//! calling IPv4 address against the whitelist, `203.0.113.9`); `getList`, `dns.getList`,
//! `dns.getHosts` (lowercase `<host>` rows, relative names) and `dns.setHosts` (a form POST
//! that replaces every host record, keeping MX rows only while `EmailType` is `MX`); every
//! answer HTTP 200 with `Status="OK"` or `Status="ERROR"` and `<Error Number>` (1011102 another
//! key, 1011150 an address not whitelisted, 2019166 no such domain); a refused write is OK with
//! `IsSuccess="false"`; throttling is HTTP 405.

use std::collections::HashMap;

use axum::{
    Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

use super::{Gate, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "namecheap",
    credentials: &[
        ("api_user", "someone"),
        ("api_key", "namecheap-key-for-the-dns-tests-77c4"),
        ("client_ip", WHITELISTED),
    ],
    key: "namecheap-key-for-the-dns-tests-77c4",
    router,
    zone_id,
    proxies: false,
    refused: "1011102 API Key is invalid or API access has not been enabled",
    next: "whitelist",
    failing: "IsSuccess",
};

/// The one address on the API whitelist.
pub(crate) const WHITELISTED: &str = "203.0.113.9";

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn xml(command: &str, status: &str, errors: &str, result: &str) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><ApiResponse Status=\"{status}\" xmlns=\"http://api.namecheap.com/xml.response\"><Errors>{errors}</Errors><Warnings /><RequestedCommand>{}</RequestedCommand><CommandResponse Type=\"{command}\">{result}</CommandResponse><Server>PHX01SBAPIEXT06</Server><GMTTimeDifference>--4:00</GMTTimeDifference><ExecutionTime>0.417</ExecutionTime></ApiResponse>",
            command.to_ascii_lowercase()
        ),
    )
        .into_response()
}

fn error(command: &str, number: &str, words: &str) -> Response {
    xml(
        command,
        "ERROR",
        &format!("<Error Number=\"{number}\">{words}</Error>"),
        "",
    )
}

/// A query or form field, by name in any case.
fn field<'a>(fields: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/xml.response", get(command).post(command))
        .with_state(books)
}

async fn command(
    State(books): State<Shared>,
    _headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    body: String,
) -> Response {
    let form: HashMap<String, String> = form_urlencoded::parse(body.as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    let command = field(&query, "Command").unwrap_or_default().to_string();
    let write = command.eq_ignore_ascii_case("namecheap.domains.dns.setHosts");
    let call = format!("{command} {body}");
    match books
        .lock()
        .unwrap()
        .seen(call, write, field(&query, "ApiKey"))
    {
        Gate::Pass => {}
        Gate::Throttle => return StatusCode::METHOD_NOT_ALLOWED.into_response(),
        Gate::Refuse => {
            return error(
                &command,
                "1011102",
                "API Key is invalid or API access has not been enabled",
            );
        }
    }
    let ip = field(&query, "ClientIp").unwrap_or_default();
    if ip != WHITELISTED {
        return error(&command, "1011150", &format!("Invalid request IP: {ip}"));
    }
    let fields = if write { &form } else { &query };
    let domain = format!(
        "{}.{}",
        field(fields, "SLD").unwrap_or_default(),
        field(fields, "TLD").unwrap_or_default()
    );
    let zone = books.lock().unwrap().zone_named(&domain);
    match command.as_str() {
        "namecheap.domains.getList" => {
            let rows: String = zone
                .iter()
                .map(|zone| {
                    format!(
                        "<Domain ID=\"677626\" Name=\"{}\" User=\"someone\" IsOurDNS=\"true\" />",
                        zone.name
                    )
                })
                .collect();
            xml(
                &command,
                "OK",
                "",
                &format!("<DomainGetListResult>{rows}</DomainGetListResult>"),
            )
        }
        "namecheap.domains.dns.getList" => match zone {
            None => error(&command, "2019166", "Domain not found"),
            Some(zone) => xml(
                &command,
                "OK",
                "",
                &format!(
                    "<DomainDNSGetListResult Domain=\"{}\" IsUsingOurDNS=\"{}\" IsPremiumDNS=\"false\" IsUsingFreeDNS=\"false\"><Nameserver>dns1.registrar-servers.com</Nameserver><Nameserver>dns2.registrar-servers.com</Nameserver></DomainDNSGetListResult>",
                    zone.name,
                    zone.status == "active"
                ),
            ),
        },
        "namecheap.domains.dns.getHosts" => match zone {
            None => error(&command, "2019166", "Domain not found"),
            Some(zone) => {
                let books = books.lock().unwrap();
                let rows: String = books
                    .records
                    .iter()
                    .map(|record| {
                        let name = if record.name == zone.name {
                            "@".to_string()
                        } else {
                            record.name.trim_end_matches(&format!(".{}", zone.name)).to_string()
                        };
                        format!(
                            "<host HostId=\"{}\" Name=\"{name}\" Type=\"{}\" Address=\"{}\" MXPref=\"10\" TTL=\"{}\" AssociatedAppTitle=\"\" FriendlyName=\"\" IsActive=\"true\" IsDDNSEnabled=\"false\" />",
                            record.id, record.kind, record.content, record.ttl
                        )
                    })
                    .collect();
                xml(
                    &command,
                    "OK",
                    "",
                    &format!(
                        "<DomainDNSGetHostsResult Domain=\"{}\" EmailType=\"MX\" IsUsingOurDNS=\"true\">{rows}</DomainDNSGetHostsResult>",
                        zone.name
                    ),
                )
            }
        },
        "namecheap.domains.dns.setHosts" => {
            let Some(zone) = zone else {
                return error(&command, "2019166", "Domain not found");
            };
            let mx = field(&form, "EmailType").is_none_or(|email| email == "MX");
            let mut rows = Vec::new();
            for n in 1.. {
                let Some(name) = field(&form, &format!("HostName{n}")) else {
                    break;
                };
                let kind = field(&form, &format!("RecordType{n}")).unwrap_or_default();
                if kind == "MX" && !mx {
                    continue;
                }
                let full = if name == "@" {
                    zone.name.clone()
                } else {
                    format!("{name}.{}", zone.name)
                };
                let ttl = field(&form, &format!("TTL{n}")).and_then(|ttl| ttl.parse().ok());
                rows.push((
                    full,
                    kind.to_string(),
                    field(&form, &format!("Address{n}"))
                        .unwrap_or_default()
                        .to_string(),
                    ttl.unwrap_or(1799),
                ));
            }
            let done = books.lock().unwrap().replace_all(&rows).is_ok();
            xml(
                &command,
                "OK",
                "",
                &format!(
                    "<DomainDNSSetHostsResult Domain=\"{}\" EmailType=\"MX\" IsSuccess=\"{done}\"><Warnings /></DomainDNSSetHostsResult>",
                    zone.name
                ),
            )
        }
        _ => error(&command, "1010104", "Parameter Command is missing"),
    }
}
