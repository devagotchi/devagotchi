//! Hetzner's Cloud API for DNS as its OpenAPI file documents it (read 2026-12-21,
//! https://docs.hetzner.cloud/cloud.spec.json, the Zones, Zone RRSets and RRSet Actions
//! sections): a bearer token; `GET /zones?name=` (a numeric id, `mode`, the delegation status);
//! record sets by relative name (`@` for the zone itself) and type, `{records: [{value}]}`;
//! `add_records`, `set_records` and `remove_records` actions (the set made when values are
//! added to none, deleted when its last value goes), each answered with an action that is
//! `running` at first and `success` at `GET /actions/{id}`; refusals `{"error": {code, message,
//! details}}`: 401 `unauthorized` "unable to authenticate", 422 `invalid_input`, 429
//! `rate_limit_exceeded` (no `Retry-After`; Hetzner sends `RateLimit-Reset`). The words of a
//! refusal whose code the specification lists without a message are this stand-in's.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "hetzner",
    credentials: &[("api_token", "hetzner-token-for-the-dns-tests-3b9f")],
    key: "hetzner-token-for-the-dns-tests-3b9f",
    router,
    zone_id,
    proxies: false,
    refused: "unauthorized unable to authenticate",
    next: "Read & Write",
    failing: "invalid_input",
};

fn zone_id(_: &str) -> String {
    "42".into()
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({ "error": { "code": code, "message": message, "details": null } })),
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
        Gate::Throttle => Err(error(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "limit of 3600 requests per hour reached",
        )),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "unable to authenticate",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(StatusCode::NOT_FOUND, "not_found", "Entity not found."),
        Conflict::Cname => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_input",
            "a CNAME record cannot be beside another record",
        ),
        Conflict::Failing => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_input",
            "invalid input in field 'records'",
        ),
    }
}

/// An action as Hetzner answers it: `running` the first time, `success` after.
fn action(id: usize, command: &str, running: bool) -> Value {
    json!({ "id": id, "command": command, "status": if running { "running" } else { "success" },
        "progress": if running { 50 } else { 100 }, "started": "2026-12-21T00:00:00Z",
        "finished": if running { Value::Null } else { json!("2026-12-21T00:00:01Z") },
        "resources": [{ "id": 42, "type": "zone" }], "error": null })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/zones", get(zones))
        .route("/zones/{zone}/rrsets", get(rrsets))
        .route(
            "/zones/{zone}/rrsets/{name}/{kind}/actions/{action}",
            post(set_action),
        )
        .route("/actions/{id}", get(an_action))
        .with_state(books)
}

async fn zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let name = query.get("name").cloned().unwrap_or_default();
    if let Err(refusal) = gate(&books, &headers, format!("GET /zones?name={name}"), false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let zones: Vec<Value> = books
        .zone
        .iter()
        .filter(|zone| name.is_empty() || zone.name == name)
        .map(|zone| {
            let delegation = if zone.status == "active" { "valid" } else { zone.status.as_str() };
            json!({ "id": 42, "name": zone.name, "mode": "primary", "status": "ok", "ttl": 3600,
                "record_count": books.records.len(), "protection": { "delete": false },
                "labels": {}, "registrar": "other", "primary_nameservers": [],
                "authoritative_nameservers": {
                    "assigned": ["hydrogen.ns.hetzner.com.", "oxygen.ns.hetzner.com.", "helium.ns.hetzner.de."],
                    "delegated": [], "delegation_last_check": null, "delegation_status": delegation } })
        })
        .collect();
    Json(json!({ "zones": zones, "meta": { "pagination": { "page": 1, "per_page": 25,
        "previous_page": null, "next_page": null, "last_page": 1, "total_entries": zones.len() } } }))
    .into_response()
}

/// The zone's name, when the path's id is its id.
fn zone_name(books: &Shared, zone: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_by_id(zone)
        .map(|zone| zone.name)
        .ok_or_else(|| conflict(Conflict::NotFound))
}

fn full(name: &str, zone: &str) -> String {
    if name == "@" {
        zone.to_string()
    } else {
        format!("{name}.{zone}")
    }
}

async fn rrsets(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let name = query.get("name").cloned().unwrap_or_default();
    let call = format!("GET /zones/{zone}/rrsets?name={name}");
    let zone_name = match gate(&books, &headers, call, false).and(zone_name(&books, &zone)) {
        Ok(zone_name) => zone_name,
        Err(refusal) => return refusal,
    };
    let held = books.lock().unwrap().at(&full(&name, &zone_name));
    let mut kinds: Vec<String> = held.iter().map(|record| record.kind.clone()).collect();
    kinds.sort();
    kinds.dedup();
    let sets: Vec<Value> = kinds
        .iter()
        .map(|kind| {
            let records: Vec<Value> = held
                .iter()
                .filter(|record| &record.kind == kind)
                .map(|record| json!({ "value": record.content, "comment": null }))
                .collect();
            json!({ "id": format!("{name}/{kind}"), "name": name, "type": kind, "ttl": null,
                "labels": {}, "protection": { "change": false }, "records": records, "zone": 42 })
        })
        .collect();
    Json(json!({ "rrsets": sets, "meta": { "pagination": { "page": 1, "per_page": 50,
        "previous_page": null, "next_page": null, "last_page": 1, "total_entries": sets.len() } } }))
    .into_response()
}

async fn set_action(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, name, kind, act)): Path<(String, String, String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /zones/{zone}/rrsets/{name}/{kind}/actions/{act} {body}");
    let zone_name = match gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        Ok(zone_name) => zone_name,
        Err(refusal) => return refusal,
    };
    let given: Vec<String> = body["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["value"].as_str().map(str::to_string))
        .collect();
    let host = full(&name, &zone_name);
    let mut books = books.lock().unwrap();
    let now: Vec<String> = books
        .at(&host)
        .into_iter()
        .filter(|record| record.kind == kind)
        .map(|record| record.content)
        .collect();
    let values: Vec<String> = match act.as_str() {
        "add_records" => now.iter().chain(&given).cloned().collect(),
        "set_records" => given,
        "remove_records" => now
            .into_iter()
            .filter(|value| !given.contains(value))
            .collect(),
        _ => return conflict(Conflict::NotFound),
    };
    let command = act.replace("_records", "_rrset_records");
    let id = books.writes.len();
    match books.set(&host, &kind, &values, 3600) {
        Ok(()) => (
            StatusCode::CREATED,
            Json(json!({ "action": action(id, &command, id == 1) })),
        )
            .into_response(),
        Err(why) => conflict(why),
    }
}

async fn an_action(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<usize>,
) -> Response {
    if let Err(refusal) = gate(&books, &headers, format!("GET /actions/{id}"), false) {
        return refusal;
    }
    Json(json!({ "action": action(id, "set_rrset_records", false) })).into_response()
}
