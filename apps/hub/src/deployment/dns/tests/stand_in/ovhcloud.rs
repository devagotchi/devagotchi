//! OVHcloud's API v1 for DNS zones (EU region) and its OAuth 2.0 token endpoint, as OVHcloud
//! documents them (read 2026-12-23,
//! https://docs.ovhcloud.com/en/guides/account-and-service-management/account-information/authenticate-api-with-service-account,
//! https://api.eu.ovhcloud.com/v1/domain.json,
//! https://docs.ovhcloud.com/en/guides/web-cloud/domains/dns-zone-dkim,
//! https://raw.githubusercontent.com/ovh/terraform-provider-ovh/master/ovh/resource_domain_zone_record.go,
//! https://raw.githubusercontent.com/ovh/go-ovh/master/ovh/error.go): `POST /auth/oauth2/token`
//! on this same base takes the client credentials grant with `scope=all` and answers a bearer
//! token (`expires_in` 3599) that every API call then needs; `GET /v1/domain/zone` answers the
//! zones' names; a zone's records are listed as ids (`subDomain` filtered as a case-insensitive
//! LIKE, `_` and `%` wildcards) and read one by one (`id`, `zone`, `subDomain`, `fieldType`,
//! `target`, `ttl`), a TXT target answered quoted as the API quotes it; `POST` a record answers
//! it, `PUT` and `DELETE` answer `null`; `POST .../refresh` applies what is pending (each
//! change here is kept as a call, so a test sees each refresh). Errors are `{"class",
//! "message"}`; a missing object is 404 `{"message": "The requested object (...) does not
//! exist"}` in the DKIM guide's form. Not in OVHcloud's pages, and so in words of this stand-in's
//! own: the token endpoint's refusal of a wrong secret (RFC 6749 section 5.2's `invalid_client`,
//! at 401, with no description), the API's 401 for a token it did not issue, the 400 of a
//! record refused beside a CNAME or refused by the test (`Client::BadRequest`), and throttling
//! (OVHcloud documents no limit; 429 `Client::TooManyRequests` with `Retry-After` here).

use std::collections::HashMap;

use axum::{
    Form, Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Conflict, Gate, Held, Kit, Shared};

const CLIENT: &str = "0f0f0f0f0f0f0f0f";
const SECRET: &str = "dns-tests-0a1b2c3d4e5f60718293a4b5c6d7e8f9";

pub(crate) const KIT: Kit = Kit {
    id: "ovhcloud",
    credentials: &[("client_id", CLIENT), ("client_secret", SECRET)],
    key: SECRET,
    router,
    zone_id,
    proxies: false,
    refused: "invalid_client",
    next: "service account",
    failing: "Client::BadRequest",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

/// The token issued for `secret`: derived from it, never holding it.
fn token_for(secret: &str) -> String {
    let digest = hex::encode(Sha256::digest(format!("ovh-stand-in:{secret}").as_bytes()));
    format!("eyJhbGciOiJFUzI1NiJ9.{}", &digest[..40])
}

fn error(status: StatusCode, class: Option<&str>, message: &str) -> Response {
    let body = match class {
        Some(class) => json!({ "class": class, "message": message }),
        None => json!({ "message": message }),
    };
    (status, Json(body)).into_response()
}

fn token_error(status: StatusCode, error: &str) -> Response {
    (status, Json(json!({ "error": error }))).into_response()
}

async fn token(State(books): State<Shared>, Form(form): Form<HashMap<String, String>>) -> Response {
    let field = |name: &str| form.get(name).map(String::as_str).unwrap_or_default();
    let key = books.lock().unwrap().key.clone();
    if field("grant_type") != "client_credentials" {
        return token_error(StatusCode::BAD_REQUEST, "unsupported_grant_type");
    }
    if field("scope") != "all" {
        return token_error(StatusCode::BAD_REQUEST, "invalid_scope");
    }
    if field("client_id") != CLIENT || field("client_secret") != key {
        return token_error(StatusCode::UNAUTHORIZED, "invalid_client");
    }
    Json(
        json!({ "access_token": token_for(&key), "token_type": "Bearer",
        "expires_in": 3599, "scope": "all" }),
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

/// The call let through: the token issued for the current secret, then the zone it names.
fn gate(
    books: &Shared,
    headers: &HeaderMap,
    call: String,
    write: bool,
    zone: Option<&str>,
) -> Result<String, Response> {
    let mut held = books.lock().unwrap();
    let issued = token_for(&held.key);
    let key = (bearer(headers).as_deref() == Some(issued.as_str())).then(|| held.key.clone());
    match held.seen(call, write, key.as_deref()) {
        Gate::Pass => {}
        Gate::Throttle => {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                [("retry-after", "0")],
                Json(json!({ "class": "Client::TooManyRequests", "message": "Too many requests" })),
            )
                .into_response());
        }
        Gate::Refuse => {
            return Err(error(
                StatusCode::UNAUTHORIZED,
                Some("Client::Unauthorized"),
                "This token is not valid",
            ));
        }
    }
    let Some(zone) = zone else {
        return Ok(String::new());
    };
    held.zone_named(zone)
        .map(|zone| zone.name)
        .ok_or_else(|| missing("zoneName", zone))
}

fn missing(what: &str, value: &str) -> Response {
    error(
        StatusCode::NOT_FOUND,
        None,
        &format!("The requested object ({what} = {value}) does not exist"),
    )
}

fn conflict(why: Conflict, id: &str) -> Response {
    match why {
        Conflict::NotFound => missing("id", id),
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            Some("Client::BadRequest"),
            "A CNAME record cannot share its subdomain with another record",
        ),
        Conflict::Failing => error(
            StatusCode::BAD_REQUEST,
            Some("Client::BadRequest"),
            "Invalid record",
        ),
    }
}

/// SQL's ILIKE: `%` any run of characters, `_` any one, the rest as it is in any case.
fn ilike(value: &[u8], pattern: &[u8]) -> bool {
    match pattern.split_first() {
        None => value.is_empty(),
        Some((b'%', rest)) => (0..=value.len()).any(|at| ilike(&value[at..], rest)),
        Some((b'_', rest)) => !value.is_empty() && ilike(&value[1..], rest),
        Some((byte, rest)) => {
            value
                .first()
                .is_some_and(|first| first.eq_ignore_ascii_case(byte))
                && ilike(&value[1..], rest)
        }
    }
}

/// A full name relative to the zone: empty for the zone itself.
fn sub_domain(name: &str, zone: &str) -> String {
    if name == zone {
        String::new()
    } else {
        name.trim_end_matches(&format!(".{zone}")).to_string()
    }
}

fn full(sub: &str, zone: &str) -> String {
    if sub.is_empty() {
        zone.to_string()
    } else {
        format!("{sub}.{zone}").to_ascii_lowercase()
    }
}

fn json_of(record: &Held, zone: &str) -> Value {
    let target = if record.kind == "TXT" {
        format!("\"{}\"", record.content)
    } else {
        record.content.clone()
    };
    json!({ "id": record.id.parse::<u64>().unwrap(), "zone": zone,
        "subDomain": sub_domain(&record.name, zone), "fieldType": record.kind,
        "target": target, "ttl": record.ttl })
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/auth/oauth2/token", post(token))
        .route("/v1/domain/zone", get(zones))
        .route("/v1/domain/zone/{zone}/record", get(list).post(create))
        .route(
            "/v1/domain/zone/{zone}/record/{id}",
            get(one).put(overwrite).delete(delete),
        )
        .route("/v1/domain/zone/{zone}/refresh", post(refresh))
        .with_state(books)
}

async fn zones(State(books): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(refusal) = gate(&books, &headers, "GET /v1/domain/zone".into(), false, None) {
        return refusal;
    }
    let names: Vec<String> = books
        .lock()
        .unwrap()
        .zone
        .iter()
        .map(|zone| zone.name.clone())
        .collect();
    Json(json!(names)).into_response()
}

async fn list(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let sub = query.get("subDomain").cloned();
    let kind = query.get("fieldType").cloned();
    let call = format!("GET /v1/domain/zone/{zone}/record?subDomain={sub:?}&fieldType={kind:?}");
    let zone = match gate(&books, &headers, call, false, Some(&zone)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let books = books.lock().unwrap();
    let ids: Vec<u64> = books
        .records
        .iter()
        .filter(|record| {
            sub.as_deref()
                .is_none_or(|sub| ilike(sub_domain(&record.name, &zone).as_bytes(), sub.as_bytes()))
        })
        .filter(|record| {
            kind.as_deref()
                .is_none_or(|kind| ilike(record.kind.as_bytes(), kind.as_bytes()))
        })
        .map(|record| record.id.parse().unwrap())
        .collect();
    Json(json!(ids)).into_response()
}

async fn one(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
) -> Response {
    let call = format!("GET /v1/domain/zone/{zone}/record/{id}");
    let zone = match gate(&books, &headers, call, false, Some(&zone)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    match books.lock().unwrap().by_id(&id) {
        Some(record) => Json(json_of(&record, &zone)).into_response(),
        None => missing("id", &id),
    }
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
    let call = format!("POST /v1/domain/zone/{zone}/record {body}");
    let zone = match gate(&books, &headers, call, true, Some(&zone)) {
        Ok(zone) => zone,
        Err(refusal) => return refusal,
    };
    let (kind, target) = (text(&body, "fieldType"), text(&body, "target"));
    if kind.is_empty() || target.is_empty() {
        return error(
            StatusCode::BAD_REQUEST,
            Some("Client::BadRequest"),
            "Missing parameter fieldType or target",
        );
    }
    let name = full(&text(&body, "subDomain"), &zone);
    let ttl = body["ttl"].as_u64().unwrap_or(0);
    let made = books.lock().unwrap().add(&kind, &name, &target, false, ttl);
    match made {
        Ok(record) => Json(json_of(&record, &zone)).into_response(),
        Err(why) => conflict(why, ""),
    }
}

async fn overwrite(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("PUT /v1/domain/zone/{zone}/record/{id} {body}");
    if let Err(refusal) = gate(&books, &headers, call, true, Some(&zone)) {
        return refusal;
    }
    let mut books = books.lock().unwrap();
    let Some(held) = books.by_id(&id) else {
        return missing("id", &id);
    };
    let target = body["target"]
        .as_str()
        .map_or(held.content.clone(), str::to_string);
    let ttl = body["ttl"].as_u64().unwrap_or(held.ttl);
    match books.update(&id, &target, false, ttl) {
        Ok(_) => Json(Value::Null).into_response(),
        Err(why) => conflict(why, &id),
    }
}

async fn delete(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
) -> Response {
    let call = format!("DELETE /v1/domain/zone/{zone}/record/{id}");
    if let Err(refusal) = gate(&books, &headers, call, true, Some(&zone)) {
        return refusal;
    }
    let made = books.lock().unwrap().remove(&id);
    match made {
        Ok(()) => Json(Value::Null).into_response(),
        Err(why) => conflict(why, &id),
    }
}

async fn refresh(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
) -> Response {
    let call = format!("POST /v1/domain/zone/{zone}/refresh");
    match gate(&books, &headers, call, true, Some(&zone)) {
        Ok(_) => Json(Value::Null).into_response(),
        Err(refusal) => refusal,
    }
}

/// OVHcloud's own catches: a change is served only after its zone is refreshed, and the
/// `subDomain` filter is a LIKE.
#[cfg(test)]
mod tests {
    use super::KIT;
    use crate::deployment::dns::tests::conformance::lab;
    use crate::deployment::dns::zone::model::NewRecord;

    #[tokio::test]
    async fn each_change_is_followed_by_a_refresh_of_its_zone() {
        let lab = lab(&KIT).await;
        let zone = lab.zone.find("example.localhost").await.unwrap().unwrap();
        let www = "www.example.localhost";
        let record = |content| NewRecord {
            kind: "A",
            name: www,
            content,
        };
        lab.zone.create(&zone, record("192.0.2.1")).await.unwrap();
        let id = lab.zone.records(&zone, www).await.unwrap()[0].id.clone();
        lab.zone
            .overwrite(&zone, &id, record("203.0.113.7"))
            .await
            .unwrap();
        lab.zone.delete(&zone, &id).await.unwrap();
        let writes = lab.vendor.writes();
        assert_eq!(writes.len(), 6, "{writes:?}");
        for pair in writes.chunks(2) {
            assert!(!pair[0].contains("/refresh"), "{writes:?}");
            assert_eq!(
                pair[1], "POST /v1/domain/zone/example.localhost/refresh",
                "{writes:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_name_s_records_are_its_own_though_the_filter_matches_others() {
        let lab = lab(&KIT).await;
        lab.vendor
            .add("A", "a_b.example.localhost", "192.0.2.1", false);
        lab.vendor
            .add("A", "axb.example.localhost", "192.0.2.2", false);
        lab.vendor
            .add("TXT", "example.localhost", "v=spf1 -all", false);
        let zone = lab
            .zone
            .find("a_b.example.localhost")
            .await
            .unwrap()
            .unwrap();
        let held = lab
            .zone
            .records(&zone, "A_B.example.localhost")
            .await
            .unwrap();
        let contents: Vec<&str> = held.iter().map(|record| record.content.as_str()).collect();
        assert_eq!(contents, ["192.0.2.1"]);
        let apex = lab.zone.records(&zone, "example.localhost").await.unwrap();
        assert_eq!(apex.len(), 1, "{apex:?}");
        assert_eq!(
            apex[0].content, "\"v=spf1 -all\"",
            "a TXT target is answered quoted"
        );
    }
}
