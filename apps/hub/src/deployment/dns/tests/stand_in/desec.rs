//! deSEC's API v1 as its documentation says (read 2026-12-23,
//! https://desec.readthedocs.io/en/latest/dns/domains.html, `.../dns/rrsets.html`,
//! `.../auth/tokens.html`, `.../rate-limits.html`), and its own source where the documentation
//! gives no words (https://github.com/desec-io/desec-stack, `api/desecapi/authentication.py`,
//! `exception_handlers.py`, `serializers/records.py`): `Authorization: Token <secret>`;
//! `GET /api/v1/domains/` (with `owns_qname`, the domain responsible for a name, or none) and
//! `/api/v1/domains/{name}/` (404 when the account has none); RRsets by `subname` (empty for the
//! domain, `@` in a path) and `type`, `{created, domain, subname, name, type, records, ttl,
//! touched}`, their records in presentation format (a CNAME's target with its trailing dot, a
//! TXT quoted); a name's sets (`?subname=`), one set (404), a set made (201, its `ttl` at least
//! the domain's `minimum_ttl`, 900 in the documentation's example), its records changed by
//! `PATCH` (200; `[]` deletes it, 204), deleted (204, also when there was none). Refusals are
//! `{"detail", "code"}`: "Invalid token." (`authentication_failed`, 401: the source raises the
//! framework's `AuthenticationFailed`; the documentation names no status); a CNAME beside
//! another set is 400 with the source's words; a limit passed is 429 with `Retry-After` and a
//! human-readable wait (the documentation gives no words: these are the framework's). The words
//! of a 404, of a set made twice and of a refused write are this stand-in's own.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "desec",
    credentials: &[("api_token", "dsc-for-the-dns-tests-7Qm3vX9t")],
    key: "dsc-for-the-dns-tests-7Qm3vX9t",
    router,
    zone_id,
    proxies: false,
    refused: "Invalid token. (authentication_failed)",
    next: "Generate New Token",
    failing: "records: This record set's records were refused.",
};

/// The smallest TTL a set of the domain may have: the documentation's example's.
const MINIMUM_TTL: u64 = 900;
const STAMP: &str = "2026-12-23T00:00:00.000000Z";

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn detail(status: StatusCode, detail: &str, code: &str) -> Response {
    (status, Json(json!({ "detail": detail, "code": code }))).into_response()
}

fn token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Token ")
        .map(str::to_string)
}

fn gate(books: &Shared, headers: &HeaderMap, call: String, write: bool) -> Result<(), Response> {
    match books
        .lock()
        .unwrap()
        .seen(call, write, token(headers).as_deref())
    {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err((
            StatusCode::TOO_MANY_REQUESTS,
            [("retry-after", "1")],
            Json(
                json!({ "detail": "Request was throttled. Expected available in 1 second.",
                "code": "throttled" }),
            ),
        )
            .into_response()),
        Gate::Refuse => Err((
            StatusCode::UNAUTHORIZED,
            [("www-authenticate", "Token")],
            Json(json!({ "detail": "Invalid token.", "code": "authentication_failed" })),
        )
            .into_response()),
    }
}

fn not_found() -> Response {
    detail(StatusCode::NOT_FOUND, "Not found.", "not_found")
}

/// The types at `name` other than `kind`, as deSEC's words list them: `{'A', 'MX'}`.
fn others(books: &Shared, name: &str, kind: &str) -> String {
    let mut kinds: Vec<String> = books
        .lock()
        .unwrap()
        .at(name)
        .into_iter()
        .map(|record| record.kind)
        .filter(|other| other != kind)
        .collect();
    kinds.sort();
    kinds.dedup();
    let kinds: Vec<String> = kinds.iter().map(|kind| format!("'{kind}'")).collect();
    format!("{{{}}}", kinds.join(", "))
}

/// A write refused; `others` the types beside it, for a CNAME's refusal.
fn conflict(why: Conflict, others: &str) -> Response {
    let body = match why {
        Conflict::NotFound => return not_found(),
        Conflict::Cname => json!({ "non_field_errors": [format!(
            "RRset with conflicting type present at same subname: database ({others}). (No other RRsets are allowed alongside CNAME.)"
        )] }),
        Conflict::Failing => json!({ "records": ["This record set's records were refused."] }),
    };
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// A full name from a subname: the domain itself for an empty one (or `@` in a path).
fn full(subname: &str, domain: &str) -> String {
    if subname.is_empty() || subname == "@" {
        domain.to_string()
    } else {
        format!("{subname}.{domain}")
    }
}

fn subname_of(name: &str, domain: &str) -> String {
    if name == domain {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{domain}")).to_string()
    }
}

/// A value as deSEC answers it, from the books: a CNAME's target with its trailing dot, a TXT
/// quoted.
fn presented(kind: &str, content: &str) -> String {
    match kind {
        "CNAME" => format!("{}.", content.trim_end_matches('.')),
        "TXT" => format!("\"{}\"", content.replace('\\', "\\\\").replace('"', "\\\"")),
        _ => content.to_string(),
    }
}

/// A value as sent, as the books hold it: a TXT's quoted strings joined, a CNAME's dot dropped.
fn held_as(kind: &str, value: &str) -> String {
    match kind {
        "TXT" if value.starts_with('"') => {
            let (mut out, mut quoted, mut escaped) = (String::new(), false, false);
            for c in value.chars() {
                match (escaped, c) {
                    (true, c) => {
                        out.push(c);
                        escaped = false;
                    }
                    (false, '\\') => escaped = true,
                    (false, '"') => quoted = !quoted,
                    (false, c) if quoted => out.push(c),
                    _ => {}
                }
            }
            out
        }
        "CNAME" => value.trim_end_matches('.').to_string(),
        _ => value.to_string(),
    }
}

fn domain_json(name: &str, status: &str) -> Value {
    let nameserver_status = match status {
        "active" => "correctly_delegated",
        "pending" => "not_delegated",
        other => other,
    };
    json!({ "created": STAMP, "minimum_ttl": MINIMUM_TTL, "name": name, "published": STAMP,
        "touched": STAMP, "status": { "checked": STAMP, "nameserver_status": nameserver_status,
        "nameservers": ["ns1.desec.io", "ns2.desec.org"], "secure_since": null,
        "security_status": "insecure" } })
}

/// The sets at `name`, by type, as deSEC answers them.
fn sets_at(records: Vec<Held>, domain: &str) -> Vec<Value> {
    let mut by_type: Vec<(String, Vec<Held>)> = Vec::new();
    for record in records {
        match by_type.iter_mut().find(|(kind, _)| *kind == record.kind) {
            Some((_, held)) => held.push(record),
            None => by_type.push((record.kind.clone(), vec![record])),
        }
    }
    by_type
        .into_iter()
        .map(|(kind, held)| {
            let subname = subname_of(&held[0].name, domain);
            let values: Vec<String> = held
                .iter()
                .map(|record| presented(&kind, &record.content))
                .collect();
            json!({ "created": STAMP, "domain": domain, "subname": subname,
                "name": format!("{}.", held[0].name), "type": kind, "records": values,
                "ttl": held[0].ttl, "touched": STAMP })
        })
        .collect()
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/api/v1/domains/", get(domains))
        .route("/api/v1/domains/{name}/", get(domain))
        .route("/api/v1/domains/{name}/rrsets/", get(list).post(create))
        .route(
            "/api/v1/domains/{name}/rrsets/{subname}/{kind}/",
            get(one).patch(patch).delete(delete),
        )
        .with_state(books)
}

async fn domains(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let qname = query.get("owns_qname").cloned();
    let call = format!(
        "GET /api/v1/domains/?owns_qname={}",
        qname.as_deref().unwrap_or("")
    );
    if let Err(refusal) = gate(&books, &headers, call, false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let held: Vec<Value> = books
        .zone
        .iter()
        .filter(|zone| match &qname {
            Some(qname) => {
                let qname = qname.trim_end_matches('.').to_ascii_lowercase();
                qname == zone.name || qname.ends_with(&format!(".{}", zone.name))
            }
            None => true,
        })
        .map(|zone| domain_json(&zone.name, &zone.status))
        .collect();
    Json(json!(held)).into_response()
}

/// The domain's name, when the account holds it.
fn held(books: &Shared, name: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_named(name)
        .map(|zone| zone.name)
        .ok_or_else(not_found)
}

async fn domain(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    let call = format!("GET /api/v1/domains/{name}/");
    if let Err(refusal) = gate(&books, &headers, call, false).and(held(&books, &name)) {
        return refusal;
    }
    let zone = books.lock().unwrap().zone_named(&name).expect("held");
    let mut answer = domain_json(&zone.name, &zone.status);
    answer["keys"] = json!([]);
    Json(answer).into_response()
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let subname = query.get("subname").cloned();
    let call = format!(
        "GET /api/v1/domains/{name}/rrsets/?subname={}",
        subname.as_deref().unwrap_or("")
    );
    let domain = match gate(&books, &headers, call, false).and(held(&books, &name)) {
        Ok(domain) => domain,
        Err(refusal) => return refusal,
    };
    let records = {
        let books = books.lock().unwrap();
        match &subname {
            Some(subname) => books.at(&full(subname, &domain)),
            None => books.records.clone(),
        }
    };
    let mut sets = Vec::new();
    let mut names: Vec<String> = records.iter().map(|record| record.name.clone()).collect();
    names.sort();
    names.dedup();
    for at in names {
        let here: Vec<Held> = records.iter().filter(|r| r.name == at).cloned().collect();
        sets.extend(sets_at(here, &domain));
    }
    Json(json!(sets)).into_response()
}

fn set_json(books: &Shared, domain: &str, subname: &str, kind: &str) -> Option<Value> {
    let here: Vec<Held> = books
        .lock()
        .unwrap()
        .at(&full(subname, domain))
        .into_iter()
        .filter(|record| record.kind == kind)
        .collect();
    sets_at(here, domain).pop()
}

async fn one(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((name, subname, kind)): Path<(String, String, String)>,
) -> Response {
    let call = format!("GET /api/v1/domains/{name}/rrsets/{subname}/{kind}/");
    let domain = match gate(&books, &headers, call, false).and(held(&books, &name)) {
        Ok(domain) => domain,
        Err(refusal) => return refusal,
    };
    match set_json(&books, &domain, &subname, &kind) {
        Some(set) => Json(set).into_response(),
        None => not_found(),
    }
}

fn values_of(body: &Value, kind: &str) -> Vec<String> {
    body["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str().map(|value| held_as(kind, value)))
        .collect()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /api/v1/domains/{name}/rrsets/ {body}");
    let domain = match gate(&books, &headers, call, true).and(held(&books, &name)) {
        Ok(domain) => domain,
        Err(refusal) => return refusal,
    };
    let subname = body["subname"].as_str().unwrap_or_default().to_string();
    let kind = body["type"].as_str().unwrap_or_default().to_string();
    let values = values_of(&body, &kind);
    let Some(ttl) = body["ttl"].as_u64() else {
        let words = json!({ "ttl": ["This field is required."] });
        return (StatusCode::BAD_REQUEST, Json(words)).into_response();
    };
    if ttl < MINIMUM_TTL {
        let words = json!({ "ttl": [format!("Ensure this value is greater than or equal to {MINIMUM_TTL}.")] });
        return (StatusCode::BAD_REQUEST, Json(words)).into_response();
    }
    if values.is_empty() || set_json(&books, &domain, &subname, &kind).is_some() {
        let words = json!({ "non_field_errors": ["This record set cannot be made."] });
        return (StatusCode::BAD_REQUEST, Json(words)).into_response();
    }
    let at = full(&subname, &domain);
    let made = books.lock().unwrap().set(&at, &kind, &values, ttl);
    match made {
        Ok(()) => match set_json(&books, &domain, &subname, &kind) {
            Some(set) => (StatusCode::CREATED, Json(set)).into_response(),
            None => conflict(Conflict::Failing, ""),
        },
        Err(why) => conflict(why, &others(&books, &at, &kind)),
    }
}

async fn patch(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((name, subname, kind)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PATCH /api/v1/domains/{name}/rrsets/{subname}/{kind}/ {body}");
    let domain = match gate(&books, &headers, call, true).and(held(&books, &name)) {
        Ok(domain) => domain,
        Err(refusal) => return refusal,
    };
    let Some(now) = set_json(&books, &domain, &subname, &kind) else {
        return not_found();
    };
    let ttl = body["ttl"]
        .as_u64()
        .or_else(|| now["ttl"].as_u64())
        .unwrap_or(MINIMUM_TTL);
    let values = values_of(&body, &kind);
    let at = full(&subname, &domain);
    let made = books.lock().unwrap().set(&at, &kind, &values, ttl);
    match made {
        Ok(()) if values.is_empty() => StatusCode::NO_CONTENT.into_response(),
        Ok(()) => match set_json(&books, &domain, &subname, &kind) {
            Some(set) => Json(set).into_response(),
            None => not_found(),
        },
        Err(why) => conflict(why, &others(&books, &at, &kind)),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((name, subname, kind)): Path<(String, String, String)>,
) -> Response {
    let call = format!("DELETE /api/v1/domains/{name}/rrsets/{subname}/{kind}/");
    let domain = match gate(&books, &headers, call, true).and(held(&books, &name)) {
        Ok(domain) => domain,
        Err(refusal) => return refusal,
    };
    let made = books
        .lock()
        .unwrap()
        .set(&full(&subname, &domain), &kind, &[], MINIMUM_TTL);
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why, ""),
    }
}
