//! DNSimple's API v2 for zones as its reference documents it (read 2026-12-23,
//! https://developer.dnsimple.com/v2/, https://developer.dnsimple.com/v2/openapi.json,
//! https://developer.dnsimple.com/v2/identity/, https://developer.dnsimple.com/v2/zones/,
//! https://developer.dnsimple.com/v2/zones/records/,
//! https://support.dnsimple.com/articles/api-rate-limit/,
//! https://support.dnsimple.com/articles/txt-record-format/): a bearer token;
//! `GET /v2/whoami` answers the token's account; every other path holds that account's id
//! (404 "Not Found" for another); a zone by its name, with `active`; a zone's records listed
//! with `name` (equal), `name_like` (containing) and `type` filters, 30 a page by default and at
//! most 100 (`per_page`, `page`, `pagination`), each with a numeric id, its name relative to the
//! zone (empty for the zone itself) and a TXT value answered quoted, as DNSimple serializes one;
//! create (201), update (200), delete (204); refusals `{"message"}`: 401 "Authentication
//! failed", 429 "quota exceeded" with `Retry-After` and the `X-RateLimit-*` headers. Not in
//! DNSimple's pages, and so in words of this stand-in's own beside the documented "Validation
//! failed": the `errors` of a record refused beside a CNAME or refused by the test.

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

const TOKEN: &str = "dnsimple_a_for-the-dns-tests-6c1f";
const ACCOUNT: &str = "1010";
const AT: &str = "2026-12-23T00:00:00Z";

pub(crate) const KIT: Kit = Kit {
    id: "dnsimple",
    credentials: &[("api_token", TOKEN)],
    key: TOKEN,
    router,
    zone_id,
    proxies: false,
    refused: "Authentication failed",
    next: "account access token",
    failing: "Validation failed",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "message": message }))).into_response()
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::to_string)
}

/// The call let through: the token, then the account and the zone the path names.
fn gate(
    books: &Shared,
    headers: &HeaderMap,
    call: String,
    write: bool,
    path: Option<(&str, &str)>,
) -> Result<String, Response> {
    let mut held = books.lock().unwrap();
    match held.seen(call, write, bearer(headers).as_deref()) {
        Gate::Pass => {}
        Gate::Throttle => {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                [
                    ("retry-after", "0"),
                    ("x-ratelimit-limit", "2400"),
                    ("x-ratelimit-remaining", "0"),
                    ("x-ratelimit-reset", "1798416000"),
                ],
                Json(json!({ "message": "quota exceeded" })),
            )
                .into_response());
        }
        Gate::Refuse => {
            return Err(error(StatusCode::UNAUTHORIZED, "Authentication failed"));
        }
    }
    let Some((account, zone)) = path else {
        return Ok(String::new());
    };
    if account != ACCOUNT {
        return Err(error(StatusCode::NOT_FOUND, "Not Found"));
    }
    held.zone_named(zone)
        .map(|zone| zone.name)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "Not Found"))
}

fn conflict(why: Conflict) -> Response {
    let (field, words) = match why {
        Conflict::NotFound => return error(StatusCode::NOT_FOUND, "Not Found"),
        Conflict::Cname => ("name", "a CNAME record cannot coexist with other records"),
        Conflict::Failing => ("content", "is invalid"),
    };
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "message": "Validation failed", "errors": { field: [words] } })),
    )
        .into_response()
}

/// A full name relative to the zone: empty for the zone itself.
fn relative(name: &str, zone: &str) -> String {
    if name == zone {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{zone}")).to_string()
    }
}

fn full(name: &str, zone: &str) -> String {
    if name.is_empty() {
        zone.to_string()
    } else {
        format!("{name}.{zone}").to_ascii_lowercase()
    }
}

fn json_of(record: &Held, zone: &str) -> Value {
    let content = if record.kind == "TXT" {
        format!("\"{}\"", record.content.replace('"', "\\\""))
    } else {
        record.content.clone()
    };
    json!({ "id": record.id.parse::<u64>().unwrap(), "zone_id": zone, "parent_id": null,
        "name": relative(&record.name, zone), "content": content, "ttl": record.ttl,
        "priority": null, "type": record.kind, "regions": ["global"], "system_record": false,
        "created_at": AT, "updated_at": AT })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v2/whoami", get(whoami))
        .route("/v2/{account}/zones/{zone}", get(zone))
        .route("/v2/{account}/zones/{zone}/records", get(list).post(create))
        .route(
            "/v2/{account}/zones/{zone}/records/{id}",
            patch(update).delete(delete),
        )
        .with_state(books)
}

async fn whoami(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v2/whoami".into(), false, None) {
        return refusal;
    }
    Json(json!({ "data": { "user": null, "account": { "id": 1010,
        "email": "dns-tests@example.localhost", "plan_identifier": "teams-v1-monthly",
        "created_at": AT, "updated_at": AT } } }))
    .into_response()
}

async fn zone(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((account, zone)): Path<(String, String)>,
) -> Response {
    let call = format!("GET /v2/{account}/zones/{zone}");
    let name = match gate(&books, &headers, call, false, Some((&account, &zone))) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let books = books.lock().unwrap();
    let active = books
        .zone
        .as_ref()
        .is_some_and(|zone| zone.status == "active");
    Json(
        json!({ "data": { "id": 1, "account_id": 1010, "name": name, "reverse": false,
        "secondary": false, "last_transferred_at": null, "active": active, "created_at": AT,
        "updated_at": AT, "records_count": books.records.len(), "records_limit": 1000,
        "records_overage": 0 } }),
    )
    .into_response()
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((account, zone)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let wanted = |key: &str| query.get(key).cloned();
    let (name, like, kind) = (wanted("name"), wanted("name_like"), wanted("type"));
    let call = format!("GET /v2/{account}/zones/{zone}/records?name={name:?}");
    let zone = match gate(&books, &headers, call, false, Some((&account, &zone))) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let per_page = wanted("per_page")
        .and_then(|per| per.parse::<usize>().ok())
        .unwrap_or(30)
        .clamp(1, 100);
    let page = wanted("page")
        .and_then(|page| page.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let books = books.lock().unwrap();
    let matching: Vec<&Held> = books
        .records
        .iter()
        .filter(|record| {
            let at = relative(&record.name, &zone);
            name.as_deref().is_none_or(|name| at == name)
                && like.as_deref().is_none_or(|like| at.contains(like))
                && kind.as_deref().is_none_or(|kind| record.kind == kind)
        })
        .collect();
    let data: Vec<Value> = matching
        .iter()
        .skip((page - 1) * per_page)
        .take(per_page)
        .map(|record| json_of(record, &zone))
        .collect();
    let total = matching.len();
    Json(
        json!({ "data": data, "pagination": { "current_page": page, "per_page": per_page,
        "total_entries": total, "total_pages": total.div_ceil(per_page) } }),
    )
    .into_response()
}

fn text(body: &Value, field: &str) -> String {
    body[field].as_str().unwrap_or_default().to_string()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((account, zone)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /v2/{account}/zones/{zone}/records {body}");
    let zone = match gate(&books, &headers, call, true, Some((&account, &zone))) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let (kind, content) = (text(&body, "type"), text(&body, "content"));
    if kind.is_empty() || content.is_empty() || !body["name"].is_string() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "message": "Validation failed", "errors": { "content": ["can't be blank"] } })),
        )
            .into_response();
    }
    let name = full(&text(&body, "name"), &zone);
    let ttl = body["ttl"].as_u64().unwrap_or(3600);
    let made = books
        .lock()
        .unwrap()
        .add(&kind, &name, &content, false, ttl);
    match made {
        Ok(record) => (
            StatusCode::CREATED,
            Json(json!({ "data": json_of(&record, &zone) })),
        )
            .into_response(),
        Err(why) => conflict(why),
    }
}

async fn update(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((account, zone, id)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PATCH /v2/{account}/zones/{zone}/records/{id} {body}");
    let zone = match gate(&books, &headers, call, true, Some((&account, &zone))) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let mut books = books.lock().unwrap();
    let Some(held) = books.by_id(&id) else {
        return conflict(Conflict::NotFound);
    };
    let content = body["content"]
        .as_str()
        .map_or(held.content.clone(), str::to_string);
    let ttl = body["ttl"].as_u64().unwrap_or(held.ttl);
    match books.update(&id, &content, false, ttl) {
        Ok(record) => Json(json!({ "data": json_of(&record, &zone) })).into_response(),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((account, zone, id)): Path<(String, String, String)>,
) -> Response {
    let call = format!("DELETE /v2/{account}/zones/{zone}/records/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true, Some((&account, &zone))) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}

/// DNSimple's own catches: a list comes in pages of at most 100, and the token names its account.
#[cfg(test)]
mod tests {
    use super::KIT;
    use crate::deployment::dns::tests::conformance::lab;

    #[tokio::test]
    async fn the_zone_itself_is_read_across_every_page_of_its_records() {
        let lab = lab(&KIT).await;
        lab.vendor
            .add("TXT", "example.localhost", "v=spf1 -all", false);
        for host in 0..230 {
            let name = format!("h{host}.example.localhost");
            lab.vendor.add("A", &name, "192.0.2.10", false);
        }
        lab.vendor
            .add("A", "example.localhost", "203.0.113.7", false);
        let zone = lab.zone.find("example.localhost").await.unwrap().unwrap();
        let mut held: Vec<String> = lab
            .zone
            .records(&zone, "example.localhost")
            .await
            .unwrap()
            .into_iter()
            .map(|record| format!("{} {}", record.kind, record.content))
            .collect();
        held.sort();
        assert_eq!(held, ["A 203.0.113.7", "TXT \"v=spf1 -all\""]);
    }
}
