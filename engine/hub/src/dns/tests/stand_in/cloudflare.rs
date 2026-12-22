//! Cloudflare's API v4 as its reference documents it (read 2026-12-21): the token check
//! (https://developers.cloudflare.com/api/resources/user/subresources/tokens/methods/verify/),
//! zones by name (https://developers.cloudflare.com/api/resources/zones/methods/list/), a name's
//! records, create, overwrite and delete
//! (https://developers.cloudflare.com/api/resources/dns/subresources/records/), every answer in
//! the `{success, errors, messages, result}` envelope. It refuses what Cloudflare refuses:
//! another token (403, 10000 `Authentication error`), an address beside a CNAME (81054), and a
//! write to the failing name (1004 `DNS Validation Error`); throttled, 429 with `Retry-After`.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, put},
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "cloudflare",
    credentials: &[("api_token", super::super::TOKEN)],
    key: super::super::TOKEN,
    router,
    zone_id,
    proxies: true,
    refused: "10000 Authentication error",
    next: "Edit zone DNS",
    failing: "1004 DNS Validation Error",
};

/// A zone's id at Cloudflare: 32 hexadecimal characters.
fn zone_id(_: &str) -> String {
    "023e105f4ecef8ad9ca31a8372d0c353".into()
}

fn ok(result: Value) -> Response {
    Json(json!({ "success": true, "errors": [], "messages": [], "result": result })).into_response()
}

fn error(status: StatusCode, code: u64, message: &str) -> Response {
    (
        status,
        Json(
            json!({ "success": false, "errors": [{ "code": code, "message": message }],
            "messages": [], "result": null }),
        ),
    )
        .into_response()
}

fn json_of(record: &Held) -> Value {
    json!({ "id": record.id, "type": record.kind, "name": record.name, "content": record.content,
        "proxied": record.proxied, "ttl": record.ttl, "proxiable": true })
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::to_string)
}

/// The call let through, or Cloudflare's answer to it.
fn gate(books: &Shared, headers: &HeaderMap, call: String, write: bool) -> Result<(), Response> {
    match books
        .lock()
        .unwrap()
        .seen(call, write, bearer(headers).as_deref())
    {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err((
            StatusCode::TOO_MANY_REQUESTS,
            [("retry-after", "0")],
            Json(json!({ "success": false, "errors": [{ "code": 971,
                "message": "Please wait and consider throttling your request speed" }],
                "messages": [], "result": null })),
        )
            .into_response()),
        Gate::Refuse => Err(error(StatusCode::FORBIDDEN, 10000, "Authentication error")),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(StatusCode::NOT_FOUND, 81044, "Record does not exist."),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            81054,
            "A CNAME record with that host already exists.",
        ),
        Conflict::Failing => error(StatusCode::BAD_REQUEST, 1004, "DNS Validation Error"),
    }
}

fn query_of(query: &HashMap<String, String>) -> String {
    let mut pairs: Vec<String> = query.iter().map(|(k, v)| format!("{k}={v}")).collect();
    pairs.sort();
    pairs.join("&")
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/user/tokens/verify", get(verify))
        .route("/zones", get(zones))
        .route("/zones/{zone}/dns_records", get(list).post(create))
        .route(
            "/zones/{zone}/dns_records/{id}",
            put(overwrite).delete(delete),
        )
        .with_state(books)
}

async fn verify(State(books): State<Shared>, headers: HeaderMap) -> Response {
    let call = "GET /user/tokens/verify".to_string();
    if books
        .lock()
        .unwrap()
        .seen(call, false, bearer(&headers).as_deref())
        != Gate::Pass
    {
        return error(StatusCode::UNAUTHORIZED, 1000, "Invalid API Token");
    }
    ok(json!({ "id": "token-id", "status": "active" }))
}

async fn zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Err(refusal) = gate(
        &books,
        &headers,
        format!("GET /zones?{}", query_of(&query)),
        false,
    ) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let zones: Vec<Value> = books
        .zone
        .iter()
        .filter(|zone| {
            query
                .get("name")
                .is_none_or(|name| zone.name == name.to_ascii_lowercase())
        })
        .map(|zone| json!({ "id": zone.id, "name": zone.name, "status": zone.status }))
        .collect();
    ok(Value::Array(zones))
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let call = format!("GET /zones/{zone}/dns_records?{}", query_of(&query));
    if let Err(refusal) = gate(&books, &headers, call, false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    if books.zone_by_id(&zone).is_none() {
        return error(StatusCode::NOT_FOUND, 7003, "Could not route to /zones");
    }
    let records: Vec<Value> = match query.get("name") {
        Some(name) => books.at(name).iter().map(json_of).collect(),
        None => books.records.iter().map(json_of).collect(),
    };
    ok(Value::Array(records))
}

fn field(body: &Value, name: &str) -> String {
    body[name].as_str().unwrap_or_default().to_string()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /zones/{zone}/dns_records {body}");
    if let Err(refusal) = gate(&books, &headers, call, true) {
        return refusal;
    }
    let made = books.lock().unwrap().add(
        &field(&body, "type"),
        &field(&body, "name"),
        &field(&body, "content"),
        body["proxied"].as_bool().unwrap_or(false),
        body["ttl"].as_u64().unwrap_or(1),
    );
    match made {
        Ok(record) => ok(json_of(&record)),
        Err(why) => conflict(why),
    }
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /zones/{zone}/dns_records/{id} {body}");
    if let Err(refusal) = gate(&books, &headers, call, true) {
        return refusal;
    }
    let made = books.lock().unwrap().update(
        &id,
        &field(&body, "content"),
        body["proxied"].as_bool().unwrap_or(false),
        body["ttl"].as_u64().unwrap_or(1),
    );
    match made {
        Ok(record) => ok(json_of(&record)),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /zones/{zone}/dns_records/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => ok(json!({ "id": id })),
        Err(why) => conflict(why),
    }
}
