//! Porkbun's API v3 as its OpenAPI file documents it (version 3.145, read 2026-12-21,
//! https://porkbun.com/api/json/v3/spec; https://porkbun.com/llms/dns): every call a POST whose
//! JSON body carries `apikey` and `secretapikey`; `/ping`, `/domain/listAll` (with `apiAccess`),
//! `/dns/retrieve/{domain}` (ids and TTLs as strings, full names), `/dns/create/{domain}`
//! (relative names, a numeric id back), `/dns/edit/{domain}/{id}`, `/dns/delete/{domain}/{id}`;
//! refusals `{"status": "ERROR", "code", "message"}` at 400 (`INVALID_API_KEYS_001` for another
//! key, `RECORD_CONFLICT` beside a CNAME, `INVALID_INPUT`), 429 `RATE_LIMIT_EXCEEDED` with
//! `Retry-After`. The zone's state `api-access-off` stands for a domain not opted in to API
//! access (`apiAccess: 0`). Where the specification names a code but not its message, the
//! message is the specification's description of the code.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "porkbun",
    credentials: &[
        ("api_key", "pk1_0123456789abcdef"),
        ("secret_api_key", "sk1_for-the-dns-tests-5c2e"),
    ],
    key: "sk1_for-the-dns-tests-5c2e",
    router,
    zone_id,
    proxies: false,
    refused: "INVALID_API_KEYS_001",
    next: "API Access",
    failing: "INVALID_INPUT",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({ "status": "ERROR", "code": code, "message": message })),
    )
        .into_response()
}

fn ok(mut body: Value) -> Response {
    body["status"] = json!("SUCCESS");
    Json(body).into_response()
}

/// The call let through, or Porkbun's answer to it.
fn gate(books: &Shared, body: &Value, call: String, write: bool) -> Result<(), Response> {
    let key = body["secretapikey"].as_str();
    match books.lock().unwrap().seen(call, write, key) {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err((
            StatusCode::TOO_MANY_REQUESTS,
            [("retry-after", "0")],
            Json(json!({ "status": "ERROR", "code": "RATE_LIMIT_EXCEEDED",
                "message": "Rate limit exceeded. Please try again later.", "ttlRemaining": 0 })),
        )
            .into_response()),
        Gate::Refuse => Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_API_KEYS_001",
            "API key and secret combination is invalid",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::BAD_REQUEST,
            "INVALID_RECORD_ID",
            "DNS record ID was not found or is not owned by your account",
        ),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            "RECORD_CONFLICT",
            "A CNAME record is exclusive at its name",
        ),
        Conflict::Failing => error(StatusCode::BAD_REQUEST, "INVALID_INPUT", "Invalid input."),
    }
}

fn json_of(record: &Held) -> Value {
    json!({ "id": record.id, "name": record.name, "type": record.kind, "content": record.content,
        "ttl": record.ttl.to_string(), "prio": null, "notes": null })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/ping", post(ping))
        .route("/domain/listAll", post(list_all))
        .route("/dns/retrieve/{domain}", post(retrieve))
        .route("/dns/create/{domain}", post(create))
        .route("/dns/edit/{domain}/{id}", post(edit))
        .route("/dns/delete/{domain}/{id}", post(delete))
        .with_state(books)
}

async fn ping(State(books): State<Shared>, Json(body): Json<Value>) -> Response {
    if let Err(refusal) = gate(&books, &body, "POST /ping".into(), false) {
        return refusal;
    }
    ok(json!({ "yourIp": "203.0.113.9", "credentialsValid": true, "scopes": ["read", "dns"] }))
}

async fn list_all(State(books): State<Shared>, Json(body): Json<Value>) -> Response {
    if let Err(refusal) = gate(&books, &body, "POST /domain/listAll".into(), false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let wanted = body["domain"].as_str().unwrap_or_default();
    let domains: Vec<Value> = books
        .zone_named(wanted)
        .into_iter()
        .map(|zone| {
            json!({ "domain": zone.name, "status": "ACTIVE", "tld": "localhost",
                "apiAccess": if zone.status == "api-access-off" { 0 } else { 1 }, "notLocal": 0 })
        })
        .collect();
    ok(json!({ "domains": domains }))
}

/// The domain the path names, when the account holds it.
fn domain(books: &Shared, name: &str) -> Result<(), Response> {
    match books.lock().unwrap().zone_named(name) {
        Some(_) => Ok(()),
        None => Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_DOMAIN",
            "Invalid domain.",
        )),
    }
}

async fn retrieve(
    State(books): State<Shared>,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /dns/retrieve/{name}");
    if let Err(refusal) = gate(&books, &body, call, false).and(domain(&books, &name)) {
        return refusal;
    }
    let records: Vec<Value> = books.lock().unwrap().records.iter().map(json_of).collect();
    ok(json!({ "cloudflare": "disabled", "records": records }))
}

/// A relative name (blank for the domain itself) as the full name.
fn full(name: &str, domain: &str) -> String {
    if name.is_empty() {
        domain.to_string()
    } else {
        format!("{name}.{domain}")
    }
}

async fn create(
    State(books): State<Shared>,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /dns/create/{name} {body}");
    if let Err(refusal) = gate(&books, &body, call, true).and(domain(&books, &name)) {
        return refusal;
    }
    let text = |field: &str| body[field].as_str().unwrap_or_default().to_string();
    let made = books.lock().unwrap().add(
        &text("type"),
        &full(&text("name"), &name),
        &text("content"),
        false,
        body["ttl"].as_u64().unwrap_or(600),
    );
    match made {
        Ok(record) => ok(json!({ "id": record.id.parse::<u64>().unwrap() })),
        Err(why) => conflict(why),
    }
}

async fn edit(
    State(books): State<Shared>,
    Path((name, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /dns/edit/{name}/{id} {body}");
    if let Err(refusal) = gate(&books, &body, call, true).and(domain(&books, &name)) {
        return refusal;
    }
    let content = body["content"].as_str().unwrap_or_default().to_string();
    let ttl = body["ttl"].as_u64().unwrap_or(600);
    let made = books.lock().unwrap().update(&id, &content, false, ttl);
    match made {
        Ok(_) => ok(json!({})),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    Path((name, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /dns/delete/{name}/{id}");
    if let Err(refusal) = gate(&books, &body, call, true).and(domain(&books, &name)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => ok(json!({})),
        Err(why) => conflict(why),
    }
}
