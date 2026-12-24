//! Vultr's API v2 for DNS as its published OpenAPI file documents it (read 2026-12-23 as Vultr
//! keeps it in https://github.com/vultr/vultr-mcp, `openapi.json`, taken from
//! https://www.vultr.com/api/ on 2026-11-10; https://github.com/vultr/govultr `govultr.go`;
//! https://docs.vultr.com/support/platform/api/what-rate-limits-apply-to-the-vultr-api.md): a
//! bearer key; `GET /v2/domains` and `/v2/domains/{dns-domain}` (404 when not held); a domain's
//! records filtered by `name` (relative, empty for the domain itself), paged by `per_page` (at
//! most 500) and `cursor` (`meta.links.next`, empty on the last page), each with a string id, its
//! relative name and its `data`; create (201, `{"record"}`), update by `PATCH` (204), delete
//! (204); a 4xx is `{"error", "status"}` (govultr's `apiError`), 429 past 30 calls a second per
//! address, with `Retry-After`.
//!
//! The spec's table of response codes describes 400, 401, 404 and 429 but gives no `error` words
//! for any of them: the stand-in answers the table's own descriptions. The status and words for
//! a record beside a CNAME, and for a call from an address the key's Access Control List does
//! not allow, are not documented: the first answers 400 with the table's words. The default TTL
//! of a record created without one is not documented: the stand-in gives 300, the TTL of the
//! spec's own examples. A `PATCH` that renames a record, which Vultr allows, is refused here: the
//! books do not rename, and the adapter never asks for one.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "vultr",
    credentials: &[("api_key", "VULTRKEYFORTHEDNSTESTS3C9D0F7A21B4")],
    key: "VULTRKEYFORTHEDNSTESTS3C9D0F7A21B4",
    router,
    zone_id,
    proxies: false,
    refused: "You did not supply valid authentication credentials.",
    next: "Access Control List",
    failing: "Your request was malformed.",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

/// The TTL of a record created without one: the spec's examples' (Vultr's own is not stated).
const DEFAULT_TTL: u64 = 300;

fn error(status: StatusCode, words: &str) -> Response {
    (
        status,
        Json(json!({ "error": words, "status": status.as_u16() })),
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
            Json(json!({ "error": "Your request exceeded the API rate limit.", "status": 429 })),
        )
            .into_response()),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            "You did not supply valid authentication credentials.",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::NOT_FOUND,
            "No results were found for your request.",
        ),
        Conflict::Cname | Conflict::Failing => {
            error(StatusCode::BAD_REQUEST, "Your request was malformed.")
        }
    }
}

/// A full name as Vultr answers it: relative, empty for the domain itself.
fn relative(name: &str, domain: &str) -> String {
    if name == domain {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{domain}")).to_string()
    }
}

fn full(name: &str, domain: &str) -> String {
    if name.is_empty() {
        domain.to_string()
    } else {
        format!("{}.{domain}", name.to_ascii_lowercase())
    }
}

fn json_of(record: &Held, domain: &str) -> Value {
    json!({ "id": record.id, "type": record.kind, "name": relative(&record.name, domain),
        "data": record.content, "priority": 0, "ttl": record.ttl })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v2/domains", get(domains))
        .route("/v2/domains/{domain}", get(one))
        .route("/v2/domains/{domain}/records", get(list).post(create))
        .route(
            "/v2/domains/{domain}/records/{id}",
            patch(overwrite).delete(delete),
        )
        .with_state(books)
}

async fn domains(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v2/domains".into(), false) {
        return refusal;
    }
    let domains: Vec<Value> = books
        .lock()
        .unwrap()
        .zone
        .iter()
        .map(|zone| {
            json!({ "domain": zone.name, "date_created": "2026-12-23T00:00:00+00:00",
                "dns_sec": "disabled" })
        })
        .collect();
    let total = domains.len();
    Json(json!({ "domains": domains,
        "meta": { "total": total, "links": { "next": "", "prev": "" } } }))
    .into_response()
}

fn held(books: &Shared, domain: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_named(domain)
        .map(|zone| zone.name)
        .ok_or_else(|| conflict(Conflict::NotFound))
}

async fn one(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
) -> Response {
    let call = format!("GET /v2/domains/{domain}");
    match gate(&books, &headers, call, false).and(held(&books, &domain)) {
        Ok(name) => Json(json!({ "domain": { "domain": name,
            "date_created": "2026-12-23T00:00:00+00:00", "dns_sec": "disabled" } }))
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
    let wanted = query.get("name").cloned();
    let call = format!("GET /v2/domains/{domain}/records?name={wanted:?}");
    let name = match gate(&books, &headers, call, false).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let per_page = query
        .get("per_page")
        .and_then(|size| size.parse::<usize>().ok())
        .unwrap_or(100);
    if !(1..=500).contains(&per_page) {
        return error(StatusCode::BAD_REQUEST, "Your request was malformed.");
    }
    let from = match query
        .get("cursor")
        .map(|cursor| cursor.strip_prefix("next-"))
    {
        None => 0,
        Some(Some(offset)) => match offset.parse::<usize>() {
            Ok(offset) => offset,
            Err(_) => return error(StatusCode::BAD_REQUEST, "Your request was malformed."),
        },
        Some(None) => return error(StatusCode::BAD_REQUEST, "Your request was malformed."),
    };
    let books = books.lock().unwrap();
    let all: Vec<Value> = books
        .records
        .iter()
        .filter(|record| {
            wanted
                .as_deref()
                .is_none_or(|wanted| relative(&record.name, &name) == wanted)
        })
        .map(|record| json_of(record, &name))
        .collect();
    let total = all.len();
    let page: Vec<Value> = all.into_iter().skip(from).take(per_page).collect();
    let next = if from + per_page < total {
        format!("next-{}", from + per_page)
    } else {
        String::new()
    };
    Json(json!({ "records": page,
        "meta": { "total": total, "links": { "next": next, "prev": "" } } }))
    .into_response()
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
    let call = format!("POST /v2/domains/{domain}/records {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let made = books.lock().unwrap().add(
        &text(&body, "type"),
        &full(&text(&body, "name"), &name),
        &text(&body, "data"),
        false,
        body["ttl"].as_u64().unwrap_or(DEFAULT_TTL),
    );
    match made {
        Ok(record) => (
            StatusCode::CREATED,
            Json(json!({ "record": json_of(&record, &name) })),
        )
            .into_response(),
        Err(why) => conflict(why),
    }
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PATCH /v2/domains/{domain}/records/{id} {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let mut books = books.lock().unwrap();
    let Some(now) = books.by_id(&id) else {
        return conflict(Conflict::NotFound);
    };
    if let Some(asked) = body["name"].as_str()
        && full(asked, &name) != now.name
    {
        return error(StatusCode::BAD_REQUEST, "Your request was malformed.");
    }
    let data = body["data"].as_str().unwrap_or(&now.content).to_string();
    let ttl = body["ttl"].as_u64().unwrap_or(now.ttl);
    match books.update(&id, &data, false, ttl) {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain, id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /v2/domains/{domain}/records/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(held(&books, &domain)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}
