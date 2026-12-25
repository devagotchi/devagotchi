//! name.com's CORE API v1 as its OpenAPI file documents it (read 2026-12-23,
//! https://namedotcom-cdn.name.tools/api-info/namecom.api.yaml;
//! https://docs.name.com/api/v1/overview.md, https://docs.name.com/api/v1/reference/dns/list-records.md):
//! HTTP Basic with the username and an API token; `GET /core/v1/hello`; `GET
//! /core/v1/domains/{domainName}` (404 `Not Found` "The requested domain does not exist."); a
//! domain's records listed whole by page (`perPage` default 500, at most 1,000; `nextPage` and
//! `lastPage` only while there are more), each `id` (a number), `domainName`, `host` (relative,
//! empty for the domain itself), `fqdn` (ending in a dot), `type`, `answer`, `ttl`; create and
//! overwrite answer the record (200), delete 204; refusals `{"message", "details"}`: 401
//! `Unauthorized`, 404 `Not Found`, 429 `Rate Limit Exceeded` with `x-ratelimit-reset`. The file
//! names a refused write only as 400 `Bad Request` (`InvalidArgument400`; the overview's example
//! is "Invalid Argument" with "Parameter Value Error - Invalid Ipv4"), and does not say whether a
//! CNAME may share a name with another record: the words of those refusals, of a 404 for a
//! record and of a 429's `details` are this stand-in's.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, put},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

const USERNAME: &str = "hub-dns-tests";

pub(crate) const KIT: Kit = Kit {
    id: "namecom",
    credentials: &[
        ("username", USERNAME),
        ("api_token", "namecom-token-for-the-dns-tests-5e2a"),
    ],
    key: "namecom-token-for-the-dns-tests-5e2a",
    router,
    zone_id,
    proxies: false,
    refused: "Unauthorized",
    next: "production API token",
    failing: "Invalid Argument",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn error(status: StatusCode, message: &str, details: Option<&str>) -> Response {
    let body = match details {
        Some(details) => json!({ "message": message, "details": details }),
        None => json!({ "message": message }),
    };
    (status, Json(body)).into_response()
}

/// The token of an HTTP Basic `username:token`, when the username is the account's.
fn token(headers: &HeaderMap) -> Option<String> {
    let encoded = headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Basic ")?;
    let decoded = String::from_utf8(STANDARD.decode(encoded).ok()?).ok()?;
    let (user, token) = decoded.split_once(':')?;
    (user == USERNAME).then(|| token.to_string())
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
            [("x-ratelimit-reset", "1747668270")],
            Json(json!({ "message": "Rate Limit Exceeded",
                "details": "More than 20 requests a second." })),
        )
            .into_response()),
        Gate::Refuse => Err(error(StatusCode::UNAUTHORIZED, "Unauthorized", None)),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::NOT_FOUND,
            "Not Found",
            Some("The requested record does not exist."),
        ),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            "Invalid Argument",
            Some("Parameter Value Error - CNAME cannot share its host with another record"),
        ),
        Conflict::Failing => error(
            StatusCode::BAD_REQUEST,
            "Invalid Argument",
            Some("Parameter Value Error - Invalid Answer"),
        ),
    }
}

fn full(host: &str, domain: &str) -> String {
    if host.is_empty() || host == "@" {
        domain.to_string()
    } else {
        format!("{host}.{domain}")
    }
}

fn json_of(record: &Held, domain: &str) -> Value {
    let host = if record.name == domain {
        String::new()
    } else {
        record
            .name
            .trim_end_matches(&format!(".{domain}"))
            .to_string()
    };
    json!({ "id": record.id.parse::<u64>().unwrap(), "domainName": domain, "host": host,
        "fqdn": format!("{}.", record.name), "type": record.kind, "answer": record.content,
        "ttl": record.ttl })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/core/v1/hello", get(hello))
        .route("/core/v1/domains/{domain}", get(domain))
        .route("/core/v1/domains/{domain}/records", get(list).post(create))
        .route(
            "/core/v1/domains/{domain}/records/{id}",
            put(overwrite).delete(delete),
        )
        .with_state(books)
}

async fn hello(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /core/v1/hello".into(), false) {
        return refusal;
    }
    Json(
        json!({ "motd": "Welcome to the name.com API", "serverName": "stand-in",
        "serverTime": "2026-12-23T00:00:00Z", "username": USERNAME }),
    )
    .into_response()
}

/// The domain's name, when the account holds it.
fn held(books: &Shared, domain: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_named(domain)
        .map(|zone| zone.name)
        .ok_or_else(|| {
            error(
                StatusCode::NOT_FOUND,
                "Not Found",
                Some("The requested domain does not exist."),
            )
        })
}

async fn domain(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
) -> Response {
    let call = format!("GET /core/v1/domains/{domain}");
    match gate(&books, &headers, call, false).and(held(&books, &domain)) {
        Ok(name) => Json(
            json!({ "domainName": name, "locked": true, "privacyEnabled": true,
            "autorenewEnabled": true, "nameservers": ["ns1.name.com", "ns2.name.com"] }),
        )
        .into_response(),
        Err(refusal) => refusal,
    }
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let number = |key: &str, default: usize| {
        query
            .get(key)
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(default)
            .max(1)
    };
    let (per_page, page) = (number("perPage", 500).min(1000), number("page", 1));
    let call = format!("GET /core/v1/domains/{domain}/records?page={page}");
    let name = match gate(&books, &headers, call, false).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let books = books.lock().unwrap();
    let total = books.records.len();
    let records: Vec<Value> = books
        .records
        .iter()
        .skip((page - 1) * per_page)
        .take(per_page)
        .map(|record| json_of(record, &name))
        .collect();
    let from = ((page - 1) * per_page + 1).min(total);
    let mut answer = json!({ "records": records, "totalCount": total, "from": from,
        "to": ((page - 1) * per_page + records.len()) });
    if page * per_page < total {
        answer["nextPage"] = json!(page + 1);
        answer["lastPage"] = json!(total.div_ceil(per_page));
    }
    Json(answer).into_response()
}

fn text(body: &Value, field: &str) -> String {
    body[field].as_str().unwrap_or_default().to_string()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /core/v1/domains/{domain}/records {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let made = books.lock().unwrap().add(
        &text(&body, "type"),
        &full(&text(&body, "host"), &name),
        &text(&body, "answer"),
        false,
        body["ttl"].as_u64().unwrap_or(300),
    );
    match made {
        Ok(record) => Json(json_of(&record, &name)).into_response(),
        Err(why) => conflict(why),
    }
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /core/v1/domains/{domain}/records/{id} {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let ttl = body["ttl"].as_u64().unwrap_or(300);
    let made = books
        .lock()
        .unwrap()
        .update(&id, &text(&body, "answer"), false, ttl);
    match made {
        Ok(record) => Json(json_of(&record, &name)).into_response(),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain, id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /core/v1/domains/{domain}/records/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(held(&books, &domain)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}
