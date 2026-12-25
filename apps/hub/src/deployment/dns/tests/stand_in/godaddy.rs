//! GoDaddy's Domains API v3 as its OpenAPI file documents it (version 3.1.0, read 2026-12-21,
//! https://developer.godaddy.com/openapi/domains-v3.json; https://developer.godaddy.com/docs/api-users/auth,
//! `.../errors`, `.../rate-limits`): a Personal Access Token as a bearer; `GET /domain-names` and
//! `/domain-names/{domain}` (its `nameServers`); a zone's records by relative name (`@` for the
//! zone itself) with an opaque `recordId`; create (201), replace (200, every field), delete (204);
//! refusals `{name, correlationId, message}`: 401 `UNAUTHORIZED`, 403 `ACCOUNT_NOT_ELIGIBLE`
//! (the zone's state `not-eligible` stands for an account GoDaddy does not let use domain
//! management), 404, 422 `VALIDATION_ERROR`; throttled, 429 with `Retry-After` and no body.
//! GoDaddy documents the codes, not the words of 401 and 403: those are this stand-in's.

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
    id: "godaddy",
    credentials: &[("api_token", "godaddy-pat-for-the-dns-tests-60a2")],
    key: "godaddy-pat-for-the-dns-tests-60a2",
    router,
    zone_id,
    proxies: false,
    refused: "UNAUTHORIZED",
    next: "Personal Access Token",
    failing: "VALIDATION_ERROR",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn error(status: StatusCode, name: &str, message: &str) -> Response {
    (
        status,
        Json(
            json!({ "name": name, "correlationId": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
            "message": message }),
        ),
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
    let mut books = books.lock().unwrap();
    match books.seen(call, write, bearer(headers).as_deref()) {
        Gate::Pass
            if books
                .zone
                .as_ref()
                .is_some_and(|zone| zone.status == "not-eligible") =>
        {
            Err(error(
                StatusCode::FORBIDDEN,
                "ACCOUNT_NOT_ELIGIBLE",
                "This account is not eligible for domain management through the API.",
            ))
        }
        Gate::Pass => Ok(()),
        Gate::Throttle => Err((
            StatusCode::TOO_MANY_REQUESTS,
            [("retry-after", "0"), ("ratelimit-remaining", "0")],
        )
            .into_response()),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "The credentials were not accepted.",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(StatusCode::NOT_FOUND, "NOT_FOUND", "Record not found."),
        Conflict::Cname | Conflict::Failing => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "VALIDATION_ERROR",
            "Request failed validation",
        ),
    }
}

fn relative(name: &str, zone: &str) -> String {
    if name == zone {
        "@".into()
    } else {
        name.trim_end_matches(&format!(".{zone}")).to_string()
    }
}

fn full(name: &str, zone: &str) -> String {
    if name == "@" {
        zone.to_string()
    } else {
        format!("{name}.{zone}")
    }
}

fn json_of(record: &Held, zone: &str) -> Value {
    json!({ "recordId": format!("Aad7oqdXCms9mlJv-{}", record.id), "name": relative(&record.name, zone),
        "type": record.kind, "data": record.content, "ttl": record.ttl })
}

/// A `recordId` back to the books' id.
fn id_of(record_id: &str) -> String {
    record_id
        .trim_start_matches("Aad7oqdXCms9mlJv-")
        .to_string()
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/domain-names", get(domains))
        .route("/domain-names/{domain}", get(one))
        .route("/zones/{zone}/dns-records", get(list).post(create))
        .route(
            "/zones/{zone}/dns-records/{id}",
            put(replace).delete(delete),
        )
        .with_state(books)
}

fn domain_json(name: &str) -> Value {
    json!({ "domain": name, "status": "ACTIVE", "expiresAt": "2027-06-12T10:02:10Z",
        "createdAt": "2026-06-12T10:02:10Z", "autoRenew": true, "privacy": false,
        "transferLock": true, "nameServers": ["ns01.domaincontrol.com", "ns02.domaincontrol.com"] })
}

async fn domains(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let size = query.get("pageSize").cloned().unwrap_or_default();
    if let Err(refusal) = gate(
        &books,
        &headers,
        format!("GET /domain-names?pageSize={size}"),
        false,
    ) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let items: Vec<Value> = books
        .zone
        .iter()
        .map(|zone| domain_json(&zone.name))
        .collect();
    Json(json!({ "items": items, "links": [] })).into_response()
}

fn zone_name(books: &Shared, name: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_named(name)
        .map(|zone| zone.name)
        .ok_or_else(|| {
            error(
                StatusCode::NOT_FOUND,
                "DOMAIN_NOT_FOUND",
                &format!("Domain {name} was not found."),
            )
        })
}

async fn one(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(domain): Path<String>,
) -> Response {
    let call = format!("GET /domain-names/{domain}");
    match gate(&books, &headers, call, false).and(zone_name(&books, &domain)) {
        Ok(name) => Json(domain_json(&name)).into_response(),
        Err(refusal) => refusal,
    }
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let wanted = query.get("name").cloned().unwrap_or_default();
    let call = format!("GET /zones/{zone}/dns-records?name={wanted}");
    let name = match gate(&books, &headers, call, false).and(zone_name(&books, &zone)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let books = books.lock().unwrap();
    let items: Vec<Value> = books
        .at(&full(&wanted, &name))
        .iter()
        .map(|record| json_of(record, &name))
        .collect();
    Json(json!({ "items": items, "links": [] })).into_response()
}

fn text(body: &Value, field: &str) -> String {
    body[field].as_str().unwrap_or_default().to_string()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /zones/{zone}/dns-records {body}");
    let name = match gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let made = books.lock().unwrap().add(
        &text(&body, "type"),
        &full(&text(&body, "name"), &name),
        &text(&body, "data"),
        false,
        body["ttl"].as_u64().unwrap_or(600),
    );
    match made {
        Ok(record) => (StatusCode::CREATED, Json(json_of(&record, &name))).into_response(),
        Err(why) => conflict(why),
    }
}

async fn replace(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /zones/{zone}/dns-records/{id} {body}");
    let name = match gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let ttl = body["ttl"].as_u64().unwrap_or(600);
    let made = books
        .lock()
        .unwrap()
        .update(&id_of(&id), &text(&body, "data"), false, ttl);
    match made {
        Ok(record) => Json(json_of(&record, &name)).into_response(),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /zones/{zone}/dns-records/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id_of(&id));
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}
