//! NameSilo's Domain API as its reference says (read 2026-12-23: https://www.namesilo.com/api-reference
//! and the operation pages it loads, `https://www.namesilo.com/api-reference/pages?uid=dns/dns-list-records`,
//! `…uid=dns/dns-add-record`, `…uid=dns/dns-update-record`, `…uid=dns/dns-delete-record`,
//! `…uid=domains/get-domain-info`, `…uid=account/get-account-balance`; its Response Codes from
//! the script the page loads; https://www.namesilo.com/support/v2/articles/domain-manager/dns-troubleshooting):
//! every operation a GET to `/api/<operation>` with `version=1`, `type` and `key` in the query;
//! every answer `<namesilo><request>…</request><reply><code>…</code><detail>…</detail>…</reply>`,
//! 300 "success"; `getAccountBalance`; `getDomainInfo` with its `<nameservers>` (NS1, NS2 and
//! NS3.DNSOWL.COM while the zone is active); `dnsListRecords` (`resource_record` rows, full
//! names); `dnsAddRecord` and `dnsUpdateRecord` answering a `record_id` (an update gives the
//! record a new one); `dnsDeleteRecord`.
//!
//! The reference names each code but gives words only for 300 ("success"): a refusal's `detail`
//! here is the code's description in the reference's table (102 to 105 the version and type,
//! 108 a missing parameter, 109 no key, 110 "Invalid API key", 200 a domain not the account's,
//! 280 "DNS modification error", 400 "Existing API request is still processing - request will
//! need to be re-submitted", which is how this throttles). The HTTP status of an error is not
//! documented: every answer here is 200. That 280 is the answer to a CNAME beside another
//! record, or to a record id it does not hold, is not documented either. The reference's
//! JSON is not served: only the XML the adapter asks for (`type=json` answers 105 here).

use std::collections::HashMap;

use axum::{
    Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

use super::{Books, Conflict, Gate, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "namesilo",
    credentials: &[("api_key", "namesilo-key-for-the-dns-tests-5e1a")],
    key: "namesilo-key-for-the-dns-tests-5e1a",
    router,
    zone_id,
    proxies: false,
    refused: "110 Invalid API key",
    next: "API Manager",
    failing: "280 DNS modification error",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// An answer: the operation echoed, the code, its detail and what follows it in the reply.
fn reply(operation: &str, code: &str, detail: &str, rest: &str) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
        format!(
            "<?xml version=\"1.0\"?><namesilo><request><operation>{}</operation><ip>203.0.113.9</ip></request><reply><code>{code}</code><detail>{detail}</detail>{rest}</reply></namesilo>",
            escape(operation)
        ),
    )
        .into_response()
}

fn modification(operation: &str) -> Response {
    reply(operation, "280", "DNS modification error", "")
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/api/{operation}", get(operation))
        .with_state(books)
}

const WRITES: [&str; 3] = ["dnsAddRecord", "dnsUpdateRecord", "dnsDeleteRecord"];

async fn operation(
    State(books): State<Shared>,
    Path(operation): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let write = WRITES.contains(&operation.as_str());
    let mut asked: Vec<String> = query
        .iter()
        .filter(|(name, _)| name.as_str() != "key")
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    asked.sort();
    let call = format!("GET /api/{operation}?{}", asked.join("&"));
    let key = query.get("key").map(String::as_str);
    match books.lock().unwrap().seen(call, write, key) {
        Gate::Pass => {}
        Gate::Throttle => {
            return reply(
                &operation,
                "400",
                "Existing API request is still processing - request will need to be re-submitted",
                "",
            );
        }
        Gate::Refuse if key.is_none() => {
            return reply(&operation, "109", "No API key specified", "");
        }
        Gate::Refuse => return reply(&operation, "110", "Invalid API key", ""),
    }
    match query.get("version").map(String::as_str) {
        None => return reply(&operation, "102", "No version specified", ""),
        Some("1") => {}
        Some(_) => return reply(&operation, "103", "Invalid API version", ""),
    }
    match query.get("type").map(String::as_str) {
        None => return reply(&operation, "104", "No type specified", ""),
        Some("xml") => {}
        Some(_) => return reply(&operation, "105", "Invalid API type", ""),
    }
    if operation == "getAccountBalance" {
        return reply(&operation, "300", "success", "<balance>355.75</balance>");
    }
    let domain = query.get("domain").cloned().unwrap_or_default();
    let zone = books.lock().unwrap().zone_named(&domain);
    let Some(zone) = zone else {
        return reply(
            &operation,
            "200",
            "Domain is not active, or does not belong to this user",
            "",
        );
    };
    let mut books = books.lock().unwrap();
    match operation.as_str() {
        "getDomainInfo" => {
            let servers = if zone.status == "active" {
                ["NS1.DNSOWL.COM", "NS2.DNSOWL.COM", "NS3.DNSOWL.COM"]
            } else {
                ["NS1.EXAMPLE.NET", "NS2.EXAMPLE.NET", "NS3.EXAMPLE.NET"]
            };
            let servers: String = servers
                .iter()
                .enumerate()
                .map(|(at, server)| {
                    format!("<nameserver position=\"{}\">{server}</nameserver>", at + 1)
                })
                .collect();
            reply(
                &operation,
                "300",
                "success",
                &format!(
                    "<created>2009-01-11</created><expires>2027-01-11</expires><status>Active</status><locked>Yes</locked><private>Yes</private><auto_renew>Yes</auto_renew><traffic_type>Custom DNS</traffic_type><email_verification_required>No</email_verification_required><portfolio>Main Portfolio</portfolio><forward_url>N/A</forward_url><forward_type>N/A</forward_type><nameservers>{servers}</nameservers>"
                ),
            )
        }
        "dnsListRecords" => {
            let rows: String = books
                .records
                .iter()
                .map(|record| {
                    format!(
                        "<resource_record><record_id>{}</record_id><type>{}</type><host>{}</host><value>{}</value><ttl>{}</ttl><distance>{}</distance></resource_record>",
                        escape(&record.id),
                        record.kind,
                        escape(&record.name),
                        escape(&record.content),
                        record.ttl,
                        if record.kind == "MX" { 10 } else { 0 }
                    )
                })
                .collect();
            reply(&operation, "300", "success", &rows)
        }
        "dnsAddRecord" | "dnsUpdateRecord" | "dnsDeleteRecord" => {
            write_record(&mut books, &operation, &zone.name, &query)
        }
        _ => reply(&operation, "107", "Invalid API operation", ""),
    }
}

/// `rrhost` (without the domain; empty for the domain itself) as a full name.
fn full(host: &str, domain: &str) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        domain.to_string()
    } else {
        format!("{host}.{domain}")
    }
}

fn write_record(
    books: &mut Books,
    operation: &str,
    domain: &str,
    query: &HashMap<String, String>,
) -> Response {
    let field = |name: &str| query.get(name).cloned();
    let ttl = field("rrttl")
        .and_then(|ttl| ttl.parse().ok())
        .unwrap_or(7207);
    let made = match operation {
        "dnsAddRecord" => {
            let (Some(kind), Some(host), Some(value)) =
                (field("rrtype"), field("rrhost"), field("rrvalue"))
            else {
                return missing(operation);
            };
            if !["A", "AAAA", "CNAME", "MX", "TXT", "SRV", "CAA"].contains(&kind.as_str()) {
                return modification(operation);
            }
            books
                .add(&kind, &full(&host, domain), &value, false, ttl)
                .map(|held| Some(held.id))
        }
        "dnsUpdateRecord" => {
            let (Some(id), Some(host), Some(value)) =
                (field("rrid"), field("rrhost"), field("rrvalue"))
            else {
                return missing(operation);
            };
            update(books, &id, &full(&host, domain), &value, ttl).map(Some)
        }
        _ => {
            let Some(id) = field("rrid") else {
                return missing(operation);
            };
            books.remove(&id).map(|()| None)
        }
    };
    match made {
        Ok(Some(id)) => reply(
            operation,
            "300",
            "success",
            &format!("<record_id>{}</record_id>", escape(&id)),
        ),
        Ok(None) => reply(operation, "300", "success", ""),
        Err(Conflict::NotFound | Conflict::Cname | Conflict::Failing) => modification(operation),
    }
}

fn missing(operation: &str) -> Response {
    reply(
        operation,
        "108",
        "Missing parameters for the specified operation",
        "",
    )
}

/// The record `id` given `value` (and moved to `name`, when that is another), under a new id,
/// as every successful update is.
fn update(
    books: &mut Books,
    id: &str,
    name: &str,
    value: &str,
    ttl: u64,
) -> Result<String, Conflict> {
    let held = books.by_id(id).ok_or(Conflict::NotFound)?;
    if held.name != name {
        books.remove(id)?;
        return books
            .add(&held.kind, name, value, false, ttl)
            .map(|held| held.id);
    }
    books.update(id, value, false, ttl)?;
    let renamed = format!("{id}u");
    if let Some(record) = books.records.iter_mut().find(|record| record.id == id) {
        record.id = renamed.clone();
    }
    Ok(renamed)
}
