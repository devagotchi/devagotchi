//! Gandi's LiveDNS API v5 as its reference documents it (read 2026-12-23,
//! https://api.gandi.net/docs/livedns/, https://api.gandi.net/docs/authentication/,
//! https://api.gandi.net/docs/reference/): a bearer token (a Personal Access Token);
//! `GET /v5/livedns/domains` (`fqdn`, `domain_href`, `domain_records_href`) and
//! `/v5/livedns/domains/{fqdn}`; record sets by a name relative to the domain (`@` for the domain
//! itself) and a type, `{rrset_name, rrset_type, rrset_values, rrset_ttl, rrset_href}`; a name's
//! sets, one set (404 when the name and type hold none), a set made (201; 200 when the same set is
//! there; 409 when another is), overwritten (201), deleted (204). Errors are
//! `{cause, code, message, object}`: 403 for a token that has expired, lacks a permission or does
//! not exist. The reference gives those fields no example values, does not document 404 for a
//! domain LiveDNS does not hold, a refused write's status, a CNAME beside another record, or any
//! throttling answer (it limits calls to 1,000 a minute from one IP address): the words, the 404,
//! the 400 for a refused write and the 429 here are this stand-in's.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "gandi",
    credentials: &[("api_token", "pat_for-the-dns-tests-6c1e")],
    key: "pat_for-the-dns-tests-6c1e",
    router,
    zone_id,
    proxies: false,
    refused: "Forbidden Access to the resource is denied.",
    next: "Personal Access Token",
    failing: "Bad Request",
};

const BASE: &str = "https://api.gandi.net/v5/livedns";
/// The time to live of a set made without one: the reference's example's.
const TTL: u64 = 10800;

fn zone_id(name: &str) -> String {
    name.to_string()
}

fn error(status: StatusCode, cause: &str, message: &str) -> Response {
    let object = format!("HTTP{}", cause.replace(' ', ""));
    (
        status,
        Json(json!({ "code": status.as_u16(), "message": message, "object": object, "cause": cause })),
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
            "Too Many Requests",
            "More than 1000 requests a minute.",
        )),
        Gate::Refuse => Err(error(
            StatusCode::FORBIDDEN,
            "Forbidden",
            "Access to the resource is denied.",
        )),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => error(StatusCode::NOT_FOUND, "Not Found", "Not found."),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "A CNAME record cannot share its name with another record.",
        ),
        Conflict::Failing => error(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "The record set's values were refused.",
        ),
    }
}

fn created(message: &str) -> Response {
    (StatusCode::CREATED, Json(json!({ "message": message }))).into_response()
}

fn full(name: &str, zone: &str) -> String {
    if name == "@" {
        zone.to_string()
    } else {
        format!("{name}.{zone}")
    }
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/v5/livedns/domains", get(domains))
        .route("/v5/livedns/domains/{fqdn}", get(domain))
        .route("/v5/livedns/domains/{fqdn}/records/{name}", get(named))
        .route(
            "/v5/livedns/domains/{fqdn}/records/{name}/{kind}",
            get(one).post(create).put(overwrite).delete(delete),
        )
        .with_state(books)
}

fn domain_json(fqdn: &str) -> Value {
    json!({ "fqdn": fqdn, "domain_href": format!("{BASE}/domains/{fqdn}"),
        "domain_records_href": format!("{BASE}/domains/{fqdn}/records") })
}

async fn domains(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v5/livedns/domains".into(), false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let domains: Vec<Value> = books
        .zone
        .iter()
        .map(|zone| domain_json(&zone.name))
        .collect();
    Json(json!(domains)).into_response()
}

/// The domain's name, when LiveDNS holds it.
fn held(books: &Shared, fqdn: &str) -> Result<String, Response> {
    books
        .lock()
        .unwrap()
        .zone_named(fqdn)
        .map(|zone| zone.name)
        .ok_or_else(|| conflict(Conflict::NotFound))
}

async fn domain(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(fqdn): Path<String>,
) -> Response {
    let call = format!("GET /v5/livedns/domains/{fqdn}");
    match gate(&books, &headers, call, false).and(held(&books, &fqdn)) {
        Ok(name) => {
            let mut answer = domain_json(&name);
            answer["domain_keys_href"] = json!(format!("{BASE}/domains/{name}/keys"));
            answer["automatic_snapshots"] = json!(true);
            Json(answer).into_response()
        }
        Err(refusal) => refusal,
    }
}

/// The set `kind` at `name`, as LiveDNS answers one; none when it holds no value.
fn set_json(books: &Shared, zone: &str, name: &str, kind: &str) -> Option<Value> {
    let held: Vec<_> = books
        .lock()
        .unwrap()
        .at(&full(name, zone))
        .into_iter()
        .filter(|record| record.kind == kind)
        .collect();
    let first = held.first()?;
    let values: Vec<&str> = held.iter().map(|record| record.content.as_str()).collect();
    let href = format!(
        "{BASE}/domains/{zone}/records/{}/{kind}",
        name.replace('@', "%40")
    );
    Some(
        json!({ "rrset_name": name, "rrset_type": kind, "rrset_ttl": first.ttl,
        "rrset_values": values, "rrset_href": href }),
    )
}

async fn named(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((fqdn, name)): Path<(String, String)>,
) -> Response {
    let call = format!("GET /v5/livedns/domains/{fqdn}/records/{name}");
    let zone = match gate(&books, &headers, call, false).and(held(&books, &fqdn)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let mut kinds: Vec<String> = books
        .lock()
        .unwrap()
        .at(&full(&name, &zone))
        .into_iter()
        .map(|record| record.kind)
        .collect();
    kinds.sort();
    kinds.dedup();
    let sets: Vec<Value> = kinds
        .iter()
        .filter_map(|kind| set_json(&books, &zone, &name, kind))
        .collect();
    Json(json!(sets)).into_response()
}

async fn one(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((fqdn, name, kind)): Path<(String, String, String)>,
) -> Response {
    let call = format!("GET /v5/livedns/domains/{fqdn}/records/{name}/{kind}");
    let zone = match gate(&books, &headers, call, false).and(held(&books, &fqdn)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    match set_json(&books, &zone, &name, &kind) {
        Some(set) => Json(set).into_response(),
        None => conflict(Conflict::NotFound),
    }
}

fn values_of(body: &Value) -> Vec<String> {
    body["rrset_values"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str().map(str::to_string))
        .collect()
}

/// The set made to hold what `body` gives.
fn put_set(books: &Shared, zone: &str, (name, kind): (&str, &str), body: &Value) -> Response {
    let ttl = body["rrset_ttl"].as_u64().unwrap_or(TTL);
    let made = books
        .lock()
        .unwrap()
        .set(&full(name, zone), kind, &values_of(body), ttl);
    match made {
        Ok(()) => created("DNS Record Created"),
        Err(why) => conflict(why),
    }
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((fqdn, name, kind)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /v5/livedns/domains/{fqdn}/records/{name}/{kind} {body}");
    let zone = match gate(&books, &headers, call, true).and(held(&books, &fqdn)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    if let Some(set) = set_json(&books, &zone, &name, &kind) {
        let mut now = values_of(&set);
        let mut asked = values_of(&body);
        now.sort();
        asked.sort();
        if now == asked {
            return Json(json!({ "message": "Same record already exists. Nothing was changed." }))
                .into_response();
        }
        return error(
            StatusCode::CONFLICT,
            "Conflict",
            "A record with that name / type pair already exists.",
        );
    }
    put_set(&books, &zone, (&name, &kind), &body)
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((fqdn, name, kind)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /v5/livedns/domains/{fqdn}/records/{name}/{kind} {body}");
    match gate(&books, &headers, call, true).and(held(&books, &fqdn)) {
        Ok(zone) => put_set(&books, &zone, (&name, &kind), &body),
        Err(refusal) => refusal,
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((fqdn, name, kind)): Path<(String, String, String)>,
) -> Response {
    let call = format!("DELETE /v5/livedns/domains/{fqdn}/records/{name}/{kind}");
    let zone = match gate(&books, &headers, call, true).and(held(&books, &fqdn)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let made = books
        .lock()
        .unwrap()
        .set(&full(&name, &zone), &kind, &[], TTL);
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}
