//! A stand-in for Cloudflare's API v4 as the adapter calls it (`dns::zone::cloudflare`), and
//! for Porkbun's key check: one token, one zone, its records in memory, every call kept. It
//! answers in Cloudflare's envelope and refuses what Cloudflare refuses: another token, and an
//! address beside a CNAME.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde_json::{Value, json};

/// A record the stand-in holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Held {
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) name: String,
    pub(crate) content: String,
    pub(crate) proxied: bool,
    pub(crate) ttl: u64,
}

#[derive(Default)]
struct Books {
    token: String,
    /// The zone: its id, name and status; none once it is dropped.
    zone: Option<(String, String, String)>,
    records: Vec<Held>,
    next: u32,
    /// Each call, `METHOD /path?query`.
    calls: Vec<String>,
    /// A name whose writes Cloudflare refuses.
    failing: Option<String>,
}

type Shared = Arc<Mutex<Books>>;

pub(crate) struct StandIn {
    pub(crate) url: String,
    books: Shared,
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

/// The call kept, and whether it carries the token.
fn seen(books: &Shared, headers: &HeaderMap, call: String) -> bool {
    let mut books = books.lock().unwrap();
    books.calls.push(call);
    let bearer = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    bearer == format!("Bearer {}", books.token)
}

fn refused_token() -> Response {
    error(StatusCode::FORBIDDEN, 10000, "Authentication error")
}

fn query_of(query: &HashMap<String, String>) -> String {
    let mut pairs: Vec<String> = query.iter().map(|(k, v)| format!("{k}={v}")).collect();
    pairs.sort();
    pairs.join("&")
}

impl StandIn {
    pub(crate) async fn start(token: &str, zone: &str) -> Self {
        let books: Shared = Arc::new(Mutex::new(Books {
            token: token.to_string(),
            zone: Some((
                "023e105f4ecef8ad9ca31a8372d0c353".into(),
                zone.to_string(),
                "active".into(),
            )),
            ..Books::default()
        }));
        let app = Router::new()
            .route("/user/tokens/verify", get(verify))
            .route("/ping", post(ping))
            .route("/zones", get(zones))
            .route("/zones/{zone}/dns_records", get(list).post(create))
            .route(
                "/zones/{zone}/dns_records/{id}",
                put(overwrite).delete(delete),
            )
            .with_state(books.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self { url, books }
    }

    /// A record put there before the test, as an operator made it by hand.
    pub(crate) fn add(&self, kind: &str, name: &str, content: &str, proxied: bool) -> String {
        let mut books = self.books.lock().unwrap();
        books.next += 1;
        let id = format!("seed{:028}", books.next);
        books.records.push(Held {
            id: id.clone(),
            kind: kind.into(),
            name: name.into(),
            content: content.into(),
            proxied,
            ttl: 300,
        });
        id
    }

    pub(crate) fn records(&self) -> Vec<Held> {
        self.books.lock().unwrap().records.clone()
    }

    /// The records at `name`, as `type content` (`, proxied`), sorted.
    pub(crate) fn at(&self, name: &str) -> Vec<String> {
        let mut found: Vec<String> = self
            .records()
            .into_iter()
            .filter(|record| record.name == name)
            .map(|record| {
                format!(
                    "{} {}{}",
                    record.kind,
                    record.content,
                    if record.proxied { ", proxied" } else { "" }
                )
            })
            .collect();
        found.sort();
        found
    }

    /// Every call that changes something.
    pub(crate) fn writes(&self) -> Vec<String> {
        self.books
            .lock()
            .unwrap()
            .calls
            .iter()
            .filter(|call| !call.starts_with("GET "))
            .cloned()
            .collect()
    }

    /// Only `token` works from now on.
    pub(crate) fn take_only(&self, token: &str) {
        self.books.lock().unwrap().token = token.to_string();
    }

    /// The zone gone from the account.
    pub(crate) fn drop_zone(&self) {
        self.books.lock().unwrap().zone = None;
    }

    /// Every write to `name` refused from now on.
    pub(crate) fn fail_writes_to(&self, name: &str) {
        self.books.lock().unwrap().failing = Some(name.to_string());
    }
}

async fn verify(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if !seen(&books, &headers, "GET /user/tokens/verify".into()) {
        return error(StatusCode::UNAUTHORIZED, 1000, "Invalid API Token");
    }
    ok(json!({ "id": "token-id", "status": "active" }))
}

/// Porkbun's key check, for a provider the hub has no adapter for.
async fn ping() -> Response {
    Json(json!({ "status": "SUCCESS", "yourIp": "203.0.113.9", "credentialsValid": true }))
        .into_response()
}

async fn zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if !seen(&books, &headers, format!("GET /zones?{}", query_of(&query))) {
        return refused_token();
    }
    let books = books.lock().unwrap();
    let wanted = query.get("name").map(|name| name.to_ascii_lowercase());
    let zones: Vec<Value> = books
        .zone
        .iter()
        .filter(|(_, name, _)| wanted.as_deref().is_none_or(|wanted| wanted == name))
        .map(|(id, name, status)| json!({ "id": id, "name": name, "status": status }))
        .collect();
    ok(Value::Array(zones))
}

/// The zone the path names, when the stand-in holds it.
fn zone_is(books: &Books, zone: &str) -> bool {
    books.zone.as_ref().is_some_and(|(id, _, _)| id == zone)
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let call = format!("GET /zones/{zone}/dns_records?{}", query_of(&query));
    if !seen(&books, &headers, call) {
        return refused_token();
    }
    let books = books.lock().unwrap();
    if !zone_is(&books, &zone) {
        return error(StatusCode::NOT_FOUND, 7003, "Could not route to /zones");
    }
    let name = query.get("name").map(|name| name.to_ascii_lowercase());
    let records: Vec<Value> = books
        .records
        .iter()
        .filter(|record| name.as_deref().is_none_or(|name| name == record.name))
        .map(json_of)
        .collect();
    ok(Value::Array(records))
}

/// A write's body checked as Cloudflare checks it: an address beside a CNAME is refused, and so
/// is a write to the failing name. `except`: the record being overwritten.
fn checked(books: &Books, body: &Value, except: Option<&str>) -> Result<Held, Response> {
    let field = |name: &str| body[name].as_str().unwrap_or_default().to_string();
    let (kind, name) = (field("type"), field("name").to_ascii_lowercase());
    if books.failing.as_deref() == Some(name.as_str()) {
        return Err(error(StatusCode::BAD_REQUEST, 1004, "DNS Validation Error"));
    }
    let beside_cname = books.records.iter().any(|record| {
        record.name == name && record.kind == "CNAME" && Some(record.id.as_str()) != except
    });
    if beside_cname && kind != "CNAME" {
        return Err(error(
            StatusCode::BAD_REQUEST,
            81054,
            "A CNAME record with that host already exists.",
        ));
    }
    Ok(Held {
        id: String::new(),
        kind,
        name,
        content: field("content"),
        proxied: body["proxied"].as_bool().unwrap_or(false),
        ttl: body["ttl"].as_u64().unwrap_or(1),
    })
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    if !seen(
        &books,
        &headers,
        format!("POST /zones/{zone}/dns_records {body}"),
    ) {
        return refused_token();
    }
    let mut books = books.lock().unwrap();
    let mut record = match checked(&books, &body, None) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    books.next += 1;
    record.id = format!("made{:028}", books.next);
    books.records.push(record.clone());
    ok(json_of(&record))
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /zones/{zone}/dns_records/{id} {body}");
    if !seen(&books, &headers, call) {
        return refused_token();
    }
    let mut books = books.lock().unwrap();
    let mut record = match checked(&books, &body, Some(&id)) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    record.id = id.clone();
    let Some(held) = books.records.iter_mut().find(|held| held.id == id) else {
        return error(StatusCode::NOT_FOUND, 81044, "Record does not exist.");
    };
    *held = record.clone();
    ok(json_of(&record))
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
) -> Response {
    if !seen(
        &books,
        &headers,
        format!("DELETE /zones/{zone}/dns_records/{id}"),
    ) {
        return refused_token();
    }
    let mut books = books.lock().unwrap();
    let before = books.records.len();
    books.records.retain(|held| held.id != id);
    if books.records.len() == before {
        return error(StatusCode::NOT_FOUND, 81044, "Record does not exist.");
    }
    ok(json!({ "id": id }))
}
