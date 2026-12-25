//! The bunny.net API for DNS zones as its OpenAPI files document it (read 2026-12-23,
//! https://bunny.net/docs/api-reference/core/openapi.json and
//! https://core-api-public-docs.b-cdn.net/docs/v3/public.json; the records' fields as
//! https://bunny.net/docs/dns/records.md describes them): the `AccessKey` header;
//! `GET /dnszone` (`search`, `page`, `perPage`; `{Items, CurrentPage, TotalItems,
//! HasMoreItems}`); `GET /dnszone/{id}`, the zone with its `Records` (404 when none); records by
//! a numeric `Id`, a numeric `Type` (0 A, 1 AAAA, 2 CNAME, 3 TXT, 4 MX, …), a `Name` relative to
//! the zone (empty for the zone itself), `Value`, `Ttl` and `Accelerated` (CDN Acceleration);
//! `PUT /dnszone/{zoneId}/records` adds one (201, the record), `POST .../records/{id}` updates
//! one (204), `DELETE` deletes one (204); 404 for a zone or record it does not hold. A refusal
//! is 401 ("The request authorization failed") with no documented body, so none is sent; a
//! refused write is 400 with `{ErrorKey, Field, Message}`, which the reference gives no example
//! values for: the values here, what `search` matches (a part of the domain, any case), the
//! refusal of a CNAME beside another record and the 429 (no rate limit is documented) are this
//! stand-in's own.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "bunny",
    credentials: &[("api_key", "bny-for-the-dns-tests-0f3a9c27")],
    key: "bny-for-the-dns-tests-0f3a9c27",
    router,
    zone_id,
    proxies: true,
    refused: "401 Unauthorized",
    next: "Scoped API keys",
    failing: "The record's value was refused.",
};

/// A zone's id: a number, as bunny.net gives one.
fn zone_id(_name: &str) -> String {
    "418273".into()
}

const TYPES: [&str; 16] = [
    "A", "AAAA", "CNAME", "TXT", "MX", "REDIRECT", "FLATTEN", "PULLZONE", "SRV", "CAA", "PTR",
    "SCRIPT", "NS", "SVCB", "HTTPS", "TLSA",
];
const STAMP: &str = "2026-12-23T00:00:00Z";
/// The time to live a record is given when none is sent: this stand-in's own (none is
/// documented).
const TTL: u64 = 300;

fn error(field: &str, message: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "ErrorKey": "dnsrecord.validation", "Field": field, "Message": message })),
    )
        .into_response()
}

fn gate(books: &Shared, headers: &HeaderMap, call: String, write: bool) -> Result<(), Response> {
    let key = headers
        .get("accesskey")
        .and_then(|value| value.to_str().ok());
    match books.lock().unwrap().seen(call, write, key) {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err(StatusCode::TOO_MANY_REQUESTS.into_response()),
        Gate::Refuse => Err(StatusCode::UNAUTHORIZED.into_response()),
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::NotFound => StatusCode::NOT_FOUND.into_response(),
        Conflict::Cname => error(
            "Name",
            "A CNAME record cannot share its name with another record.",
        ),
        Conflict::Failing => error("Value", "The record's value was refused."),
    }
}

fn full(name: &str, zone: &str) -> String {
    if name.is_empty() || name == "@" {
        zone.to_string()
    } else {
        format!("{name}.{zone}")
    }
}

fn relative(name: &str, zone: &str) -> String {
    if name == zone {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{zone}")).to_string()
    }
}

fn record_json(record: &Held, zone: &str) -> Value {
    let kind = TYPES
        .iter()
        .position(|kind| *kind == record.kind)
        .unwrap_or(3);
    json!({ "Id": record.id.parse::<u64>().unwrap(), "Type": kind, "Ttl": record.ttl,
        "Value": record.content, "Name": relative(&record.name, zone), "Weight": 0,
        "Priority": 0, "Port": 0, "Flags": 0, "Tag": "", "Accelerated": record.proxied,
        "AcceleratedPullZoneId": if record.proxied { 7311 } else { 0 }, "LinkName": "",
        "MonitorStatus": 0, "MonitorType": 0, "GeolocationLatitude": 0.0,
        "GeolocationLongitude": 0.0, "EnviromentalVariables": [], "LatencyZone": null,
        "SmartRoutingType": 0, "Disabled": false, "Comment": null, "AutoSslIssuance": true,
        "AccelerationStatus": if record.proxied { 3 } else { 0 } })
}

fn zone_json(books: &super::Books, zone: &super::Zone) -> Value {
    let records: Vec<Value> = books
        .records
        .iter()
        .map(|record| record_json(record, &zone.name))
        .collect();
    json!({ "Id": zone.id.parse::<u64>().unwrap(), "Domain": zone.name, "Records": records,
        "DateModified": STAMP, "DateCreated": STAMP,
        "NameserversDetected": zone.status == "active", "CustomNameserversEnabled": false,
        "Nameserver1": "kiki.bunny.net", "Nameserver2": "coco.bunny.net",
        "SoaEmail": "hostmaster@bunny.net", "NameserversNextCheck": STAMP,
        "LoggingEnabled": false, "LoggingIPAnonymizationEnabled": false,
        "LogAnonymizationType": 0, "DnsSecEnabled": false, "CertificateKeyType": 0 })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/dnszone", get(zones))
        .route("/dnszone/{id}", get(zone))
        .route("/dnszone/{id}/records", put(create))
        .route(
            "/dnszone/{id}/records/{record}",
            post(update).delete(delete),
        )
        .with_state(books)
}

async fn zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let search = query.get("search").cloned().unwrap_or_default();
    if let Err(refusal) = gate(
        &books,
        &headers,
        format!("GET /dnszone?search={search}"),
        false,
    ) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let items: Vec<Value> = books
        .zone
        .iter()
        .filter(|zone| zone.name.contains(&search.to_ascii_lowercase()))
        .map(|zone| zone_json(&books, zone))
        .collect();
    let total = items.len();
    Json(json!({ "Items": items, "CurrentPage": 1, "TotalItems": total, "HasMoreItems": false }))
        .into_response()
}

/// The zone `id`, when the account holds it.
fn held(books: &Shared, id: &str) -> Result<super::Zone, Response> {
    books
        .lock()
        .unwrap()
        .zone_by_id(id)
        .ok_or_else(|| conflict(Conflict::NotFound))
}

async fn zone(State(books): State<Shared>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let call = format!("GET /dnszone/{id}");
    match gate(&books, &headers, call, false).and(held(&books, &id)) {
        Ok(zone) => Json(zone_json(&books.lock().unwrap(), &zone)).into_response(),
        Err(refusal) => refusal,
    }
}

/// A body's type, by its number.
fn kind(body: &Value) -> Option<&'static str> {
    TYPES
        .get(usize::try_from(body["Type"].as_u64()?).ok()?)
        .copied()
}

fn text(body: &Value, field: &str) -> String {
    body[field].as_str().unwrap_or_default().to_string()
}

async fn create(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /dnszone/{id}/records {body}");
    let zone = match gate(&books, &headers, call, true).and(held(&books, &id)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let Some(kind) = kind(&body) else {
        return error("Type", "The record's type is not one.");
    };
    let made = books.lock().unwrap().add(
        kind,
        &full(&text(&body, "Name"), &zone.name),
        &text(&body, "Value"),
        body["Accelerated"].as_bool().unwrap_or(false),
        body["Ttl"].as_u64().unwrap_or(TTL),
    );
    match made {
        Ok(record) => (StatusCode::CREATED, Json(record_json(&record, &zone.name))).into_response(),
        Err(why) => conflict(why),
    }
}

async fn update(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((id, record)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /dnszone/{id}/records/{record} {body}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(held(&books, &id)) {
        return refusal;
    }
    let Some(now) = books.lock().unwrap().by_id(&record) else {
        return conflict(Conflict::NotFound);
    };
    if kind(&body).is_some_and(|kind| kind != now.kind) {
        return error("Type", "A record's type cannot be changed.");
    }
    let made = books.lock().unwrap().update(
        &record,
        &text(&body, "Value"),
        body["Accelerated"].as_bool().unwrap_or(false),
        body["Ttl"].as_u64().unwrap_or(now.ttl),
    );
    match made {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((id, record)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /dnszone/{id}/records/{record}");
    if let Err(refusal) = gate(&books, &headers, call, true).and(held(&books, &id)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&record);
    match made {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => conflict(why),
    }
}
