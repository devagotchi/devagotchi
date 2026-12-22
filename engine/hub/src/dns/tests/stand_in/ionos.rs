//! IONOS's DNS API v1 as its OpenAPI file documents it (version 1.0.2, read 2026-12-21,
//! https://developer.hosting.ionos.com/assets/kms-swagger-specs/dns.yaml; the rate limit at
//! https://developer.hosting.ionos.com/docs/getstarted): the key in `X-API-Key`; `GET /v1/zones`;
//! `GET /v1/zones/{zone}?recordName=` (full names); create a list of records (201), change one
//! record's content (200), delete one (200, no body); refusals a list of `{code, message}`: 401
//! `UNAUTHORIZED`, 400 `INVALID_RECORD`, 404 `RECORD_NOT_FOUND`; throttled, 429
//! `{"message": "API rate limit exceeded"}`. Which code IONOS gives a record beside a CNAME is
//! not documented: `INVALID_RECORD` here.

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
    id: "ionos",
    credentials: &[
        ("public_prefix", "014a58734f704b3fa254d3fb843ce371"),
        ("secret", "for-the-dns-tests-9e41"),
    ],
    key: "014a58734f704b3fa254d3fb843ce371.for-the-dns-tests-9e41",
    router,
    zone_id,
    proxies: false,
    refused: "UNAUTHORIZED The customer is not authorized to do this operation.",
    next: "API access to Hosting Services",
    failing: "INVALID_RECORD Record is invalid.",
};

fn zone_id(_: &str) -> String {
    "11af3414-ebba-11e9-8df5-66fbe8a334b4".into()
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (status, Json(json!([{ "code": code, "message": message }]))).into_response()
}

fn gate(books: &Shared, headers: &HeaderMap, call: String, write: bool) -> Result<(), Response> {
    let key = headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok());
    match books.lock().unwrap().seen(call, write, key) {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "message": "API rate limit exceeded" })),
        )
            .into_response()),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "The customer is not authorized to do this operation.",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::NOT_FOUND,
            "RECORD_NOT_FOUND",
            "Record does not exist.",
        ),
        Conflict::Cname | Conflict::Failing => error(
            StatusCode::BAD_REQUEST,
            "INVALID_RECORD",
            "Record is invalid.",
        ),
    }
}

fn json_of(record: &Held, zone: &str) -> Value {
    json!({ "id": record.id, "name": record.name, "rootName": zone, "type": record.kind,
        "content": record.content, "changeDate": "2026-12-21T00:00:00.000Z", "ttl": record.ttl,
        "prio": 0, "disabled": false })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v1/zones", get(zones))
        .route("/v1/zones/{zone}", get(zone))
        .route("/v1/zones/{zone}/records", axum::routing::post(create))
        .route(
            "/v1/zones/{zone}/records/{id}",
            put(overwrite).delete(delete),
        )
        .with_state(books)
}

async fn zones(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v1/zones".into(), false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let zones: Vec<Value> = books
        .zone
        .iter()
        .map(|zone| json!({ "id": zone.id, "name": zone.name, "type": "NATIVE" }))
        .collect();
    Json(Value::Array(zones)).into_response()
}

fn zone_name(books: &Shared, zone: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_by_id(zone)
        .map(|zone| zone.name)
        .ok_or_else(|| {
            error(
                StatusCode::NOT_FOUND,
                "ZONE_NOT_FOUND",
                "Zone does not exist.",
            )
        })
}

async fn zone(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let wanted = query.get("recordName").cloned().unwrap_or_default();
    let call = format!("GET /v1/zones/{zone}?recordName={wanted}");
    let name = match gate(&books, &headers, call, false).and(zone_name(&books, &zone)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let books = books.lock().unwrap();
    let records: Vec<Value> = books
        .at(&wanted)
        .iter()
        .map(|record| json_of(record, &name))
        .collect();
    Json(json!({ "id": zone, "name": name, "type": "NATIVE", "records": records })).into_response()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /v1/zones/{zone}/records {body}");
    let name = match gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let Some(records) = body.as_array().filter(|records| !records.is_empty()) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(
                json!([{ "code": "INVALID_RECORD", "message": "Record is invalid.",
                "parameters": { "requiredFields": ["type"] } }]),
            ),
        )
            .into_response();
    };
    let mut made = Vec::new();
    for record in records {
        let text = |field: &str| record[field].as_str().unwrap_or_default().to_string();
        let ttl = record["ttl"].as_u64().unwrap_or(3600);
        let held =
            books
                .lock()
                .unwrap()
                .add(&text("type"), &text("name"), &text("content"), false, ttl);
        match held {
            Ok(held) => made.push(json_of(&held, &name)),
            Err(why) => return conflict(why),
        }
    }
    (StatusCode::CREATED, Json(Value::Array(made))).into_response()
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /v1/zones/{zone}/records/{id} {body}");
    let name = match gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let content = body["content"].as_str().unwrap_or_default().to_string();
    let ttl = body["ttl"].as_u64().unwrap_or(3600);
    let made = books.lock().unwrap().update(&id, &content, false, ttl);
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
    let call = format!("DELETE /v1/zones/{zone}/records/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(zone_name(&books, &zone)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => StatusCode::OK.into_response(),
        Err(why) => conflict(why),
    }
}
