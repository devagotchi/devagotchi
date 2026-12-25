//! DigitalOcean's API v2 for domains as its OpenAPI file documents it (read 2026-12-21,
//! https://github.com/digitalocean/openapi `specification/resources/domains/`;
//! https://docs.digitalocean.com/reference/api/reference/domain-records/): a bearer token;
//! `GET /v2/domains` and `/v2/domains/{domain}` (404 `not_found`); a name's records by its full
//! name, each answered with a numeric id and a relative name (`@` for the domain itself);
//! create (201), overwrite (200), delete (204); refusals `{"id", "message"}`: 401
//! `unauthorized` "Unable to authenticate you.", 422 `unprocessable_entity` (a record beside a
//! CNAME, as DigitalOcean's users report it), 429 `too_many_requests` with `retry-after`.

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
    id: "digitalocean",
    credentials: &[("api_token", "dop_v1_for-the-dns-tests-81d0")],
    key: "dop_v1_for-the-dns-tests-81d0",
    router,
    zone_id,
    proxies: false,
    refused: "unauthorized Unable to authenticate you.",
    next: "personal access token",
    failing: "unprocessable_entity",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn error(status: StatusCode, id: &str, message: &str) -> Response {
    (status, Json(json!({ "id": id, "message": message }))).into_response()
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
            [("retry-after", "0"), ("ratelimit-remaining", "0")],
            Json(json!({ "id": "too_many_requests", "message": "API rate limit exceeded." })),
        )
            .into_response()),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Unable to authenticate you.",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(
            StatusCode::NOT_FOUND,
            "not_found",
            "The resource you requested could not be found.",
        ),
        Conflict::Cname => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unprocessable_entity",
            "records cannot share a name with a CNAME record",
        ),
        Conflict::Failing => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unprocessable_entity",
            "request payload validation failed",
        ),
    }
}

/// A full name as DigitalOcean answers it: relative, `@` for the domain itself.
fn relative(name: &str, domain: &str) -> String {
    if name == domain {
        "@".into()
    } else {
        name.trim_end_matches(&format!(".{domain}")).to_string()
    }
}

fn full(name: &str, domain: &str) -> String {
    if name == "@" {
        domain.to_string()
    } else {
        format!("{name}.{domain}")
    }
}

fn json_of(record: &Held, domain: &str) -> Value {
    json!({ "id": record.id.parse::<u64>().unwrap(), "type": record.kind,
        "name": relative(&record.name, domain), "data": record.content, "priority": null,
        "port": null, "ttl": record.ttl, "weight": null, "flags": null, "tag": null })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v2/domains", get(domains))
        .route("/v2/domains/{domain}", get(one))
        .route("/v2/domains/{domain}/records", get(list).post(create))
        .route(
            "/v2/domains/{domain}/records/{id}",
            put(overwrite).delete(delete),
        )
        .with_state(books)
}

async fn domains(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v2/domains".into(), false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let domains: Vec<Value> = books
        .zone
        .iter()
        .map(|zone| json!({ "name": zone.name, "ttl": 1800, "zone_file": null }))
        .collect();
    Json(json!({ "domains": domains, "links": {}, "meta": { "total": domains.len() } }))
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
        Ok(name) => Json(json!({ "domain": { "name": name, "ttl": 1800, "zone_file": "" } }))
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
    let wanted = query.get("name").cloned().unwrap_or_default();
    let call = format!("GET /v2/domains/{domain}/records?name={wanted}");
    let name = match gate(&books, &headers, call, false).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let books = books.lock().unwrap();
    let records: Vec<Value> = books
        .at(&wanted)
        .iter()
        .map(|record| json_of(record, &name))
        .collect();
    Json(json!({ "domain_records": records, "links": {}, "meta": { "total": records.len() } }))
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
        body["ttl"].as_u64().unwrap_or(1800),
    );
    match made {
        Ok(record) => (
            StatusCode::CREATED,
            Json(json!({ "domain_record": json_of(&record, &name) })),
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
    let call = format!("PUT /v2/domains/{domain}/records/{id} {body}");
    let name = match gate(&books, &headers, call, true).and(held(&books, &domain)) {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let ttl = body["ttl"].as_u64().unwrap_or(1800);
    let made = books
        .lock()
        .unwrap()
        .update(&id, &text(&body, "data"), false, ttl);
    match made {
        Ok(record) => Json(json!({ "domain_record": json_of(&record, &name) })).into_response(),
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
