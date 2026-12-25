//! Vercel's REST API for domains and DNS records as its OpenAPI file documents it (read
//! 2026-12-23, https://vercel.com/openapi.json; https://vercel.com/docs/rest-api/domains/
//! `get-information-for-a-single-domain`, `list-all-the-domains`;
//! https://vercel.com/docs/rest-api/dns/ `list-existing-dns-records`, `create-a-dns-record`,
//! `update-an-existing-dns-record`, `delete-a-dns-record`; https://vercel.com/docs/rest-api/errors,
//! https://vercel.com/docs/limits, https://vercel.com/docs/accounts/access-tokens): a bearer
//! token; `GET /v5/domains` and `/v5/domains/{domain}` (`serviceType` `zeit.world` when Vercel
//! handles the DNS, `external` when not); a domain's records in pages (20 without `limit`; newest
//! first, `until` asking for those made before a timestamp, `pagination.next` the one to give
//! next, `null` on the last page), each with a string id (`rec_…`) and its name relative to the
//! domain (empty for the domain itself); create (200, `{"uid"}`), `PATCH
//! /v1/domains/records/{recordId}` (200, the record), delete (200, `{}`). Errors are
//! `{"error": {"code", "message"}}`, as the errors page gives them: 403 `forbidden` "Not
//! authorized" (with `invalidToken`, or `missingToken` without a token, from the access tokens
//! page), 404 `not_found` "Domain name not found", 400 `missing_name` and `missing_type`, 429
//! `rate_limited` with `Retry-After` in seconds and `X-RateLimit-*`.
//!
//! Not in Vercel's pages: the status of `not_found` and `missing_*` (the references name 404 and
//! 400 without words; the stand-in pairs them); the words of a record not found (the errors page's
//! template, "Could not find the RESOURCE: ID", filled in here); and the answer to a record
//! refused beside a CNAME, which Managing DNS Records forbids while the create and update
//! references name 400 and 409 without words: the stand-in answers the errors page's
//! `bad_request` at 400, with words of its own for the CNAME and the reference's own 400 sentence
//! for a write the test makes fail. A throttle's message follows the errors page's example. A
//! `PATCH` that renames or retypes a record is refused here: the books do not, and the adapter
//! never asks for one.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "vercel",
    credentials: &[("api_token", "vcp_for-the-dns-tests-3f9a")],
    key: "vcp_for-the-dns-tests-3f9a",
    router,
    zone_id,
    proxies: false,
    refused: "forbidden Not authorized",
    next: "Account Tokens",
    failing: "bad_request",
};

/// A domain's id in Vercel's paths: its name.
fn zone_id(name: &str) -> String {
    name.to_string()
}

/// Vercel's default time to live.
const DEFAULT_TTL: u64 = 60;
/// The records a page holds without `limit`.
const DEFAULT_LIMIT: usize = 20;
/// When the stand-in's first record was made, in JavaScript milliseconds; each later one a
/// second after.
const EPOCH_MS: u64 = 1_766_448_000_000;

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({ "error": { "code": code, "message": message } })),
    )
        .into_response()
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::to_string)
}

/// The call let through, or Vercel's answer: `limit` is the limits page's name and count for
/// the endpoint, when it lists one.
fn gate(
    books: &Shared,
    headers: &HeaderMap,
    call: String,
    write: bool,
    limit: (&str, u32),
) -> Result<(), Response> {
    let token = bearer(headers);
    match books.lock().unwrap().seen(call, write, token.as_deref()) {
        Gate::Pass => Ok(()),
        Gate::Throttle => {
            let (name, total) = limit;
            let message =
                format!("The rate limit of {total} exceeded for '{name}'. Try again in 0 seconds");
            let body = json!({ "error": { "code": "rate_limited", "message": message,
                "limit": { "remaining": 0, "reset": 1_766_448_060u64,
                    "resetMs": 1_766_448_060_000u64, "total": total } } });
            Err((
                StatusCode::TOO_MANY_REQUESTS,
                [
                    ("retry-after", "0".to_string()),
                    ("x-ratelimit-limit", total.to_string()),
                    ("x-ratelimit-remaining", "0".to_string()),
                    ("x-ratelimit-reset", "1766448060".to_string()),
                ],
                Json(body),
            )
                .into_response())
        }
        Gate::Refuse => {
            let which = if token.is_some() {
                "invalidToken"
            } else {
                "missingToken"
            };
            let mut body = json!({ "error": { "code": "forbidden", "message": "Not authorized" } });
            body["error"][which] = true.into();
            Err((StatusCode::FORBIDDEN, Json(body)).into_response())
        }
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Could not find the DNS record",
        ),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            "bad_request",
            "A CNAME record cannot be added alongside other records with the same name",
        ),
        Conflict::Failing => error(
            StatusCode::BAD_REQUEST,
            "bad_request",
            "One of the provided values in the request body is invalid.",
        ),
    }
}

fn invalid_query() -> Response {
    error(
        StatusCode::BAD_REQUEST,
        "bad_request",
        "One of the provided values in the request query is invalid.",
    )
}

/// A full name as Vercel answers it: relative, empty for the domain itself.
fn relative(name: &str, domain: &str) -> String {
    if name == domain {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{domain}")).to_string()
    }
}

/// A name as Vercel takes it (a subdomain, or empty or `@` for the domain), in full.
fn full(name: &str, domain: &str) -> String {
    let name = name.trim().to_ascii_lowercase();
    if name.is_empty() || name == "@" {
        domain.to_string()
    } else {
        format!("{name}.{domain}")
    }
}

/// The books' id of a record Vercel names `rec_<n>`.
fn books_id(id: &str) -> Option<&str> {
    id.strip_prefix("rec_")
}

fn created(record: &Held) -> u64 {
    EPOCH_MS + record.id.parse::<u64>().unwrap() * 1000
}

fn json_of(record: &Held, domain: &str) -> Value {
    let at = created(record);
    let mut value = json!({ "id": format!("rec_{}", record.id), "slug": format!("rec_{}", record.id),
        "name": relative(&record.name, domain), "type": record.kind, "value": record.content,
        "creator": "stand-in-user", "created": at, "createdAt": at, "updated": at,
        "updatedAt": at, "ttl": record.ttl });
    if record.kind == "MX" {
        value["mxPriority"] = 10.into();
    }
    value
}

/// The domain as Vercel answers it: its DNS handled by Vercel while the zone is active.
fn domain_of(name: &str, status: &str) -> Value {
    let service = match status {
        "active" => "zeit.world",
        "pending" => "external",
        other => other,
    };
    let vercel = ["ns1.vercel-dns.com", "ns2.vercel-dns.com"];
    let nameservers = if service == "zeit.world" {
        vercel.to_vec()
    } else {
        vec!["ns1.example.net", "ns2.example.net"]
    };
    json!({ "id": "EmTbe5CEJyTk2yVAHBUWy4A3sRusca3GCwRjTC1bpeVnt1", "name": name,
        "serviceType": service, "nameservers": nameservers, "intendedNameservers": vercel,
        "customNameservers": [], "verified": true, "boughtAt": null, "createdAt": EPOCH_MS,
        "expiresAt": null, "echMode": "auto", "suffix": false, "teamId": "team_dnstests",
        "userId": "stand-in-user",
        "creator": { "id": "stand-in-user", "username": "dns-tests", "email": "dns@example.net" } })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v5/domains", get(domains))
        .route("/v5/domains/{domain}", get(one))
        .route("/v5/domains/{domain}/records", get(list))
        .route("/v2/domains/{domain}/records", post(create))
        .route("/v1/domains/records/{record_id}", patch(overwrite))
        .route("/v2/domains/{domain}/records/{record_id}", delete(remove))
        .with_state(books)
}

/// The domain the account holds by that name, or Vercel's "Domain not found".
fn held(books: &Shared, domain: &str) -> Result<(String, String), Response> {
    books
        .lock()
        .unwrap()
        .zone_named(domain)
        .map(|zone| (zone.name, zone.status))
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "not_found", "Domain name not found"))
}

async fn domains(State(books): State<Shared>, headers: HeaderMap) -> Response {
    let limit = ("api-domains-get", 200);
    if let Err(refusal) = gate(&books, &headers, "GET /v5/domains".into(), false, limit) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let domains: Vec<Value> = books
        .zone
        .iter()
        .map(|zone| domain_of(&zone.name, &zone.status))
        .collect();
    let count = domains.len();
    Json(json!({ "domains": domains,
        "pagination": { "count": count, "next": null, "prev": null } }))
    .into_response()
}

async fn one(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
) -> Response {
    let call = format!("GET /v5/domains/{domain}");
    let limit = ("api-domains-get-domain", 500);
    match gate(&books, &headers, call, false, limit).and(held(&books, &domain)) {
        Ok((name, status)) => Json(json!({ "domain": domain_of(&name, &status) })).into_response(),
        Err(refusal) => refusal,
    }
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let call = format!("GET /v5/domains/{domain}/records {query:?}");
    let limit = ("api-domains-records-get", 50);
    let name = match gate(&books, &headers, call, false, limit).and(held(&books, &domain)) {
        Ok((name, _)) => name,
        Err(refusal) => return refusal,
    };
    let size = match query.get("limit").map(|limit| limit.parse::<usize>()) {
        None => DEFAULT_LIMIT,
        Some(Ok(size)) if size > 0 => size,
        Some(_) => return invalid_query(),
    };
    let until = match query.get("until").map(|until| until.parse::<u64>()) {
        None => u64::MAX,
        Some(Ok(until)) => until,
        Some(Err(_)) => return invalid_query(),
    };
    let mut records: Vec<Held> = books
        .lock()
        .unwrap()
        .records
        .iter()
        .filter(|record| created(record) < until)
        .cloned()
        .collect();
    records.sort_by_key(|record| std::cmp::Reverse(created(record)));
    let more = records.len() > size;
    records.truncate(size);
    let next = match records.last() {
        Some(last) if more => json!(created(last)),
        _ => Value::Null,
    };
    let page: Vec<Value> = records
        .iter()
        .map(|record| json_of(record, &name))
        .collect();
    Json(json!({ "records": page,
        "pagination": { "count": page.len(), "next": next, "prev": null } }))
    .into_response()
}

fn text(body: &Value, field: &str) -> Option<String> {
    body[field].as_str().map(str::to_string)
}

/// A body's `ttl`, Vercel's default when there is none; none when it is under Vercel's least.
fn ttl_of(body: &Value) -> Option<u64> {
    match &body["ttl"] {
        Value::Null => Some(DEFAULT_TTL),
        ttl => ttl.as_u64().filter(|ttl| *ttl >= 60),
    }
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /v2/domains/{domain}/records {body}");
    let limit = ("api-domains-records-post", 50);
    let name = match gate(&books, &headers, call, true, limit).and(held(&books, &domain)) {
        Ok((name, _)) => name,
        Err(refusal) => return refusal,
    };
    let Some(kind) = text(&body, "type") else {
        return error(
            StatusCode::BAD_REQUEST,
            "missing_type",
            "Missing `type` parameter",
        );
    };
    let Some(relative) = text(&body, "name") else {
        return error(
            StatusCode::BAD_REQUEST,
            "missing_name",
            "Missing `name` parameter",
        );
    };
    let (Some(value), Some(ttl)) = (text(&body, "value"), ttl_of(&body)) else {
        return conflict(Conflict::Failing);
    };
    let made = books
        .lock()
        .unwrap()
        .add(&kind, &full(&relative, &name), &value, false, ttl);
    match made {
        Ok(record) => Json(json!({ "uid": format!("rec_{}", record.id) })).into_response(),
        Err(why) => conflict(why),
    }
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(record_id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PATCH /v1/domains/records/{record_id} {body}");
    let limit = ("api-domains-records-patch", 50);
    if let Err(refusal) = gate(&books, &headers, call, true, limit) {
        return refusal;
    }
    let mut books = books.lock().unwrap();
    let Some(held) = books_id(&record_id).and_then(|id| books.by_id(id)) else {
        return conflict(Conflict::NotFound);
    };
    let domain = books.zone.clone().map(|zone| zone.name).unwrap_or_default();
    let renamed = text(&body, "name").is_some_and(|name| full(&name, &domain) != held.name);
    let retyped = text(&body, "type").is_some_and(|kind| kind != held.kind);
    let Some(ttl) = ttl_of(&body) else {
        return conflict(Conflict::Failing);
    };
    if renamed || retyped {
        return conflict(Conflict::Failing);
    }
    let value = text(&body, "value").unwrap_or_else(|| held.content.clone());
    match books.update(&held.id, &value, false, ttl) {
        Ok(record) => Json(
            json!({ "id": format!("rec_{}", record.id), "domain": domain,
            "name": relative(&record.name, &domain), "recordType": record.kind,
            "type": "record", "value": record.content, "ttl": record.ttl,
            "creator": "stand-in-user", "createdAt": created(&record) }),
        )
        .into_response(),
        Err(why) => conflict(why),
    }
}

async fn remove(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain, record_id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /v2/domains/{domain}/records/{record_id}");
    // The limits page lists no limit for a record's delete; the update's stands in for it.
    let limit = ("api-domains-records-patch", 50);
    if let Err(refusal) = gate(&books, &headers, call, true, limit).and(held(&books, &domain)) {
        return refusal;
    }
    let Some(id) = books_id(&record_id) else {
        return conflict(Conflict::NotFound);
    };
    let made = books.lock().unwrap().remove(id);
    match made {
        Ok(()) => Json(json!({})).into_response(),
        Err(why) => conflict(why),
    }
}
