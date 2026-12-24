//! Akamai Cloud's (Linode's) API v4 for domains as its OpenAPI file documents it (read
//! 2026-12-23, https://github.com/linode/linode-api-openapi `openapi.json` 4.229.1;
//! https://techdocs.akamai.com/linode-api/reference/get-domains, `.../get-domain-records`,
//! `.../post-domain-record`, `.../errors`, `.../pagination`, `.../rate-limits`): a bearer token;
//! `GET /v4/domains` and `GET /v4/domains/{domainId}/records` in pages (`data`, `page`, `pages`,
//! `results`; `page_size` 25 to 500), each record with a numeric id, its name relative to the
//! domain (empty for the domain itself) and its `target`; create (200, the record), update by
//! `PUT` (200, the record), delete (200, `{}`); errors `{"errors": [{"field", "reason"}]}`.
//!
//! The error pages name 401 ("You failed to authenticate for this resource"), 404 ("The resource
//! you're requesting doesn't exist") and 429 ("You've exceeded the rate limit for requests", with
//! `Retry-After` and `X-RateLimit-*` headers) but give no reason words: the stand-in answers
//! those pages' own sentences. A CNAME's hostname "must be unique" (the record schema); the
//! status and reason Linode gives for a record refused beside one are not documented, so it
//! answers 400 with the field and those words; a write the test makes fail answers 400 in the
//! shape of the error object's own example (`fieldname must be a valid value`). A record sent
//! without `ttl_sec` is given Linode's Default, 24 hours (its CNAME records page). A `PUT` that
//! renames a record, which Linode allows, is refused here: the books do not rename, and the
//! adapter never asks for one.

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
    id: "linode",
    credentials: &[("api_token", "linode-pat-for-the-dns-tests-5e2b")],
    key: "linode-pat-for-the-dns-tests-5e2b",
    router,
    zone_id,
    proxies: false,
    refused: "You failed to authenticate for this resource.",
    next: "API Tokens",
    failing: "target must be a valid value",
};

/// The domain's id at Linode: a number.
fn zone_id(_name: &str) -> String {
    "1234".into()
}

/// Linode's Default time to live, in seconds.
const DEFAULT_TTL: u64 = 86_400;

fn error(status: StatusCode, field: Option<&str>, reason: &str) -> Response {
    let error = match field {
        Some(field) => json!({ "field": field, "reason": reason }),
        None => json!({ "reason": reason }),
    };
    (status, Json(json!({ "errors": [error] }))).into_response()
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
            [
                ("retry-after", "0"),
                ("x-ratelimit-limit", "200"),
                ("x-ratelimit-remaining", "0"),
            ],
            Json(
                json!({ "errors": [{ "reason": "You've exceeded the rate limit for requests." }] }),
            ),
        )
            .into_response()),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            None,
            "You failed to authenticate for this resource.",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::NOT_FOUND,
            None,
            "The resource you're requesting doesn't exist.",
        ),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            Some("name"),
            "A CNAME's hostname must be unique.",
        ),
        Conflict::Failing => error(
            StatusCode::BAD_REQUEST,
            Some("target"),
            "target must be a valid value",
        ),
    }
}

/// A full name as Linode answers it: relative, empty for the domain itself.
fn relative(name: &str, domain: &str) -> String {
    if name == domain {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{domain}")).to_string()
    }
}

/// A name as Linode takes it (relative, empty, or an A or AAAA record's FQDN), in full.
fn full(name: &str, domain: &str) -> String {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    if name.is_empty() || name == domain {
        domain.to_string()
    } else if name.ends_with(&format!(".{domain}")) {
        name
    } else {
        format!("{name}.{domain}")
    }
}

fn json_of(record: &Held, domain: &str) -> Value {
    json!({ "id": record.id.parse::<u64>().unwrap(), "type": record.kind,
        "name": relative(&record.name, domain), "target": record.content,
        "ttl_sec": record.ttl, "priority": 0, "weight": 0, "port": 0, "service": null,
        "protocol": null, "tag": null, "created": "2026-12-23T00:00:00",
        "updated": "2026-12-23T00:00:00" })
}

/// One page of `items`, as Linode pages a list (`page` past the last answers the last).
fn page_of(items: Vec<Value>, query: &HashMap<String, String>) -> Response {
    let size = query
        .get("page_size")
        .and_then(|size| size.parse::<usize>().ok())
        .unwrap_or(100);
    if !(25..=500).contains(&size) {
        return error(
            StatusCode::BAD_REQUEST,
            Some("page_size"),
            "page_size must be a valid value",
        );
    }
    let results = items.len();
    let pages = results.div_ceil(size).max(1);
    let page = query
        .get("page")
        .and_then(|page| page.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, pages);
    let data: Vec<Value> = items
        .into_iter()
        .skip((page - 1) * size)
        .take(size)
        .collect();
    Json(json!({ "data": data, "page": page, "pages": pages, "results": results })).into_response()
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v4/domains", get(domains))
        .route("/v4/domains/{domain_id}/records", get(list).post(create))
        .route(
            "/v4/domains/{domain_id}/records/{record_id}",
            put(overwrite).delete(delete),
        )
        .with_state(books)
}

async fn domains(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v4/domains".into(), false) {
        return refusal;
    }
    let domains: Vec<Value> = books
        .lock()
        .unwrap()
        .zone
        .iter()
        .map(|zone| {
            json!({ "id": zone.id.parse::<u64>().unwrap(), "domain": zone.name,
                "status": zone.status, "type": "master", "soa_email": "admin@example.localhost",
                "ttl_sec": 0, "refresh_sec": 0, "retry_sec": 0, "expire_sec": 0,
                "axfr_ips": [], "master_ips": [], "tags": [], "description": null })
        })
        .collect();
    page_of(domains, &query)
}

fn held(books: &Shared, domain_id: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_by_id(domain_id)
        .map(|zone| zone.name)
        .ok_or_else(|| conflict(Conflict::NotFound))
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain_id): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let call = format!("GET /v4/domains/{domain_id}/records");
    let name = match gate(&books, &headers, call, false).and(held(&books, &domain_id)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let records: Vec<Value> = books
        .lock()
        .unwrap()
        .records
        .iter()
        .map(|record| json_of(record, &name))
        .collect();
    page_of(records, &query)
}

fn text(body: &Value, field: &str) -> String {
    body[field].as_str().unwrap_or_default().to_string()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain_id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /v4/domains/{domain_id}/records {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain_id)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let made = books.lock().unwrap().add(
        &text(&body, "type"),
        &full(&text(&body, "name"), &name),
        &text(&body, "target"),
        false,
        body["ttl_sec"].as_u64().unwrap_or(DEFAULT_TTL),
    );
    match made {
        Ok(record) => Json(json_of(&record, &name)).into_response(),
        Err(why) => conflict(why),
    }
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain_id, record_id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /v4/domains/{domain_id}/records/{record_id} {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain_id)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let mut books = books.lock().unwrap();
    let Some(now) = books.by_id(&record_id) else {
        return conflict(Conflict::NotFound);
    };
    if let Some(asked) = body["name"].as_str()
        && full(asked, &name) != now.name
    {
        return error(
            StatusCode::BAD_REQUEST,
            Some("name"),
            "name must be a valid value",
        );
    }
    let target = body["target"].as_str().unwrap_or(&now.content).to_string();
    let ttl = body["ttl_sec"].as_u64().unwrap_or(now.ttl);
    match books.update(&record_id, &target, false, ttl) {
        Ok(record) => Json(json_of(&record, &name)).into_response(),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((domain_id, record_id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /v4/domains/{domain_id}/records/{record_id}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(held(&books, &domain_id)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&record_id);
    match made {
        Ok(()) => Json(json!({})).into_response(),
        Err(why) => conflict(why),
    }
}
