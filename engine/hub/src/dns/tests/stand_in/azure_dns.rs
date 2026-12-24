//! Azure DNS through Azure Resource Manager (api-version 2018-05-01) and the Microsoft identity
//! platform's token endpoint, as Microsoft documents them (read 2026-12-23,
//! https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-client-creds-grant-flow,
//! https://learn.microsoft.com/en-us/entra/identity-platform/reference-error-codes,
//! https://learn.microsoft.com/en-us/rest/api/dns/zones/list-by-resource-group?view=rest-dns-2018-05-01,
//! `.../record-sets/list-by-dns-zone`, `.../record-sets/create-or-update`,
//! `.../record-sets/delete`, https://learn.microsoft.com/en-us/azure/dns/dns-zones-records,
//! https://learn.microsoft.com/en-us/azure/azure-resource-manager/troubleshooting/common-deployment-errors,
//! https://learn.microsoft.com/en-us/azure/azure-resource-manager/management/request-limits-and-throttling):
//! `POST /{tenant}/oauth2/v2.0/token` on this same base takes the client credentials grant and
//! answers a bearer token, refusing a wrong secret as RFC 6749 section 5.2 does (401
//! `invalid_client`, AADSTS7000215 in Microsoft's table's words, "Invalid client secret is
//! provided."); every API call needs the token it issued for the current secret and
//! `api-version`. The group's zones and a zone's record sets come in pages (`value`,
//! `nextLink` with `$skipToken`): Resource Manager may give fewer than `$top`, and this one gives
//! at most four record sets a page, so the adapter's paging is used. `PUT` a set answers 201 when
//! it is new, 200 when it changed; `DELETE` 200, or 204 when there was none. Refusals are
//! `{"error": {"code", "message"}}`; throttling is 429 `SubscriptionRequestsThrottled` with
//! `Retry-After`. Not in Microsoft's pages: the words of a token Resource Manager does not take
//! (`InvalidAuthenticationToken` "The access token is invalid.", as users report it), the code
//! of a set refused beside a CNAME (`BadRequest` here, with the rule in the zones-and-records
//! page's words), and the words of a missing api-version, subscription, group or zone (the codes
//! are the deployment-errors page's). The zone holds no SOA or NS sets: the books keep only what
//! a test makes.

use std::collections::HashMap;

use axum::{
    Form, Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Conflict, Gate, Held, Kit, Shared};

const TENANT: &str = "aaaabbbb-0000-cccc-1111-dddd2222eeee";
const CLIENT: &str = "00001111-aaaa-2222-bbbb-3333cccc4444";
const SECRET: &str = "A1bC2dE3fH4iJ5kL6mN7oP8qR9sT0u-dns-tests";
const SUBSCRIPTION: &str = "11112222-bbbb-3333-cccc-4444dddd5555";
const GROUP: &str = "dns-tests";
const SCOPE: &str = "https://management.azure.com/.default";
const API_VERSION: &str = "2018-05-01";
/// The most record sets this stand-in answers a page.
const PAGE: usize = 4;

pub(crate) const KIT: Kit = Kit {
    id: "azure-dns",
    credentials: &[
        ("tenant_id", TENANT),
        ("client_id", CLIENT),
        ("client_secret", SECRET),
        ("subscription_id", SUBSCRIPTION),
        ("resource_group", GROUP),
    ],
    key: SECRET,
    router,
    zone_id,
    proxies: false,
    refused: "invalid_client: AADSTS7000215: Invalid client secret is provided.",
    next: "client secret",
    failing: "BadRequest",
};

fn zone_id(name: &str) -> String {
    name.to_string()
}

/// The token issued for `secret`: derived from it, never holding it.
fn token_for(secret: &str) -> String {
    let digest = hex::encode(Sha256::digest(
        format!("azure-stand-in:{secret}").as_bytes(),
    ));
    format!("eyJ0eXAiOiJKV1QiLCJhbGciOiJSUzI1NiJ9.{}", &digest[..32])
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({ "error": { "code": code, "message": message } })),
    )
        .into_response()
}

/// The token endpoint's error (RFC 6749 section 5.2), as Microsoft's example shows it.
fn token_error(status: StatusCode, error: &str, code: u64, words: &str) -> Response {
    let trace = "0000aaaa-11bb-cccc-dd22-eeeeee333333";
    let correlation = "aaaa0000-bb11-2222-33cc-444444dddddd";
    let at = "2026-12-23 00:00:00Z";
    (
        status,
        Json(json!({
            "error": error,
            "error_description": format!("AADSTS{code}: {words}\r\nTrace ID: {trace}\r\nCorrelation ID: {correlation}\r\nTimestamp: {at}"),
            "error_codes": [code],
            "timestamp": at,
            "trace_id": trace,
            "correlation_id": correlation,
        })),
    )
        .into_response()
}

async fn token(
    State(books): State<Shared>,
    Path(tenant): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let field = |name: &str| form.get(name).map(String::as_str).unwrap_or_default();
    let key = books.lock().unwrap().key.clone();
    if tenant != TENANT {
        return token_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            90002,
            "InvalidTenantName - The tenant name wasn't found in the data store.",
        );
    }
    if field("grant_type") != "client_credentials" {
        return token_error(
            StatusCode::BAD_REQUEST,
            "unsupported_grant_type",
            70003,
            "The app requested an unsupported grant type.",
        );
    }
    if field("scope") != SCOPE {
        return token_error(
            StatusCode::BAD_REQUEST,
            "invalid_scope",
            70011,
            "The provided value for the input parameter 'scope' is not valid.",
        );
    }
    if field("client_id") != CLIENT {
        return token_error(
            StatusCode::BAD_REQUEST,
            "unauthorized_client",
            700016,
            "UnauthorizedClient_DoesNotMatchRequest - The application wasn't found in the directory/tenant.",
        );
    }
    if field("client_secret") != key {
        return token_error(
            StatusCode::UNAUTHORIZED,
            "invalid_client",
            7000215,
            "Invalid client secret is provided.",
        );
    }
    Json(json!({ "token_type": "Bearer", "expires_in": 3599, "access_token": token_for(&key) }))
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

/// The call let through: the token issued for the current secret, then its scope.
fn gate(
    books: &Shared,
    headers: &HeaderMap,
    call: String,
    write: bool,
    (params, query): (&HashMap<String, String>, &HashMap<String, String>),
) -> Result<(), Response> {
    let mut held = books.lock().unwrap();
    let issued = token_for(&held.key);
    let key = (bearer(headers).as_deref() == Some(issued.as_str())).then(|| held.key.clone());
    match held.seen(call, write, key.as_deref()) {
        Gate::Pass => {}
        Gate::Throttle => {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                [("retry-after", "0")],
                Json(json!({ "error": { "code": "SubscriptionRequestsThrottled",
                    "message": format!("Number of requests for subscription '{SUBSCRIPTION}' and operation 'GET/SUBSCRIPTIONS/RESOURCEGROUPS/PROVIDERS/MICROSOFT.NETWORK/DNSZONES' exceeded the backend storage limit. Please try again after '0' seconds.") } })),
            )
                .into_response());
        }
        Gate::Refuse => {
            return Err(error(
                StatusCode::UNAUTHORIZED,
                "InvalidAuthenticationToken",
                "The access token is invalid.",
            ));
        }
    }
    if query.get("api-version").map(String::as_str) != Some(API_VERSION) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "InvalidApiVersionParameter",
            "The api-version is missing or not supported.",
        ));
    }
    let subscription = params.get("subscription").map(String::as_str);
    if subscription != Some(SUBSCRIPTION) {
        return Err(error(
            StatusCode::NOT_FOUND,
            "SubscriptionNotFound",
            "The subscription could not be found.",
        ));
    }
    if params.get("group").map(String::as_str) != Some(GROUP) {
        return Err(error(
            StatusCode::NOT_FOUND,
            "ResourceGroupNotFound",
            "The resource group could not be found.",
        ));
    }
    if let Some(zone) = params.get("zone")
        && held.zone_named(zone).is_none()
    {
        return Err(error(
            StatusCode::NOT_FOUND,
            "ResourceNotFound",
            &format!(
                "The Resource 'Microsoft.Network/dnsZones/{zone}' under resource group '{GROUP}' was not found."
            ),
        ));
    }
    Ok(())
}

fn zones_path() -> String {
    format!(
        "/subscriptions/{SUBSCRIPTION}/resourceGroups/{GROUP}/providers/Microsoft.Network/dnsZones"
    )
}

fn router(books: Shared) -> Router {
    let zones =
        "/subscriptions/{subscription}/resourceGroups/{group}/providers/Microsoft.Network/dnsZones";
    Router::new()
        .route("/{tenant}/oauth2/v2.0/token", post(token))
        .route(zones, get(list_zones))
        .route(&format!("{zones}/{{zone}}/recordsets"), get(list_sets))
        .route(
            &format!("{zones}/{{zone}}/{{kind}}/{{name}}"),
            put(write).delete(remove),
        )
        .with_state(books)
}

async fn list_zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(params): Path<HashMap<String, String>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let call = "GET dnsZones".to_string();
    if let Err(refusal) = gate(&books, &headers, call, false, (&params, &query)) {
        return refusal;
    }
    let zones: Vec<Value> = books.lock().unwrap().zone.iter().map(|zone| {
        json!({ "id": format!("{}/{}", zones_path(), zone.name), "etag": "00000000-0000-0000-0000-000000000000",
            "location": "global", "name": zone.name, "type": "Microsoft.Network/dnsZones",
            "properties": { "maxNumberOfRecordSets": 10000, "numberOfRecordSets": 2, "zoneType": "Public",
                "nameServers": ["ns1-01.azure-dns.com", "ns2-01.azure-dns.net", "ns3-01.azure-dns.org", "ns4-01.azure-dns.info"] } })
    }).collect();
    Json(json!({ "value": zones })).into_response()
}

/// A full name relative to the zone, `@` for the zone itself.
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
        format!("{name}.{zone}").to_ascii_lowercase()
    }
}

/// A TXT value as Azure answers it: strings of at most 255 characters.
fn strings(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    if chars.is_empty() {
        return vec![String::new()];
    }
    chars
        .chunks(255)
        .map(|part| part.iter().collect())
        .collect()
}

/// One record set as Azure answers it.
fn set_json(zone: &str, name: &str, kind: &str, held: &[Held]) -> Value {
    let relative = relative(name, zone);
    let mut properties = json!({ "TTL": held.first().map_or(3600, |record| record.ttl),
        "fqdn": format!("{name}."), "provisioningState": "Succeeded" });
    let values = held.iter().map(|record| record.content.as_str());
    let (field, records): (&str, Value) = match kind {
        "A" => (
            "ARecords",
            values.map(|v| json!({ "ipv4Address": v })).collect(),
        ),
        "AAAA" => (
            "AAAARecords",
            values.map(|v| json!({ "ipv6Address": v })).collect(),
        ),
        "CNAME" => (
            "CNAMERecord",
            json!({ "cname": held.first().map(|r| r.content.as_str()) }),
        ),
        "TXT" => (
            "TXTRecords",
            values.map(|v| json!({ "value": strings(v) })).collect(),
        ),
        "MX" => (
            "MXRecords",
            values
                .map(|v| json!({ "preference": 10, "exchange": v }))
                .collect(),
        ),
        "NS" => (
            "NSRecords",
            values.map(|v| json!({ "nsdname": v })).collect(),
        ),
        _ => (
            "PTRRecords",
            values.map(|v| json!({ "ptrdname": v })).collect(),
        ),
    };
    properties[field] = records;
    json!({ "id": format!("{}/{zone}/{kind}/{relative}", zones_path()),
        "etag": "00000000-0000-0000-0000-000000000000", "name": relative,
        "type": format!("Microsoft.Network/dnsZones/{kind}"), "properties": properties })
}

async fn list_sets(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(params): Path<HashMap<String, String>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let zone = params.get("zone").cloned().unwrap_or_default();
    let skip: usize = query
        .get("$skipToken")
        .and_then(|skip| skip.parse().ok())
        .unwrap_or(0);
    let call = format!("GET dnsZones/{zone}/recordsets?$skipToken={skip}");
    if let Err(refusal) = gate(&books, &headers, call, false, (&params, &query)) {
        return refusal;
    }
    let top: usize = query
        .get("$top")
        .and_then(|top| top.parse().ok())
        .unwrap_or(100);
    let books = books.lock().unwrap();
    let zone = books.zone_named(&zone).expect("gated").name;
    let mut keys: Vec<(String, String)> = books
        .records
        .iter()
        .map(|record| (record.name.clone(), record.kind.clone()))
        .collect();
    keys.sort();
    keys.dedup();
    let page = top.clamp(1, PAGE);
    let sets: Vec<Value> = keys
        .iter()
        .skip(skip)
        .take(page)
        .map(|(name, kind)| {
            let held: Vec<Held> = books
                .at(name)
                .into_iter()
                .filter(|record| &record.kind == kind)
                .collect();
            set_json(&zone, name, kind, &held)
        })
        .collect();
    let mut answer = json!({ "value": sets });
    if skip + page < keys.len() {
        answer["nextLink"] = format!(
            "https://management.azure.com{}/{zone}/recordsets?api-version={API_VERSION}&$top={top}&$skipToken={}",
            zones_path(),
            skip + page
        )
        .into();
    }
    Json(answer).into_response()
}

/// The values a set's body holds for its type, one string a record.
fn values_in(kind: &str, properties: &Value) -> Option<Vec<String>> {
    let each = |field: &str, key: &str| -> Option<Vec<String>> {
        properties[field].as_array().map(|items| {
            items
                .iter()
                .filter_map(|item| item[key].as_str().map(str::to_string))
                .collect()
        })
    };
    match kind {
        "A" => each("ARecords", "ipv4Address"),
        "AAAA" => each("AAAARecords", "ipv6Address"),
        "CNAME" => properties["CNAMERecord"]["cname"]
            .as_str()
            .map(|target| vec![target.to_string()]),
        "TXT" => properties["TXTRecords"].as_array().map(|items| {
            items
                .iter()
                .map(|item| {
                    item["value"]
                        .as_array()
                        .map(|parts| parts.iter().filter_map(Value::as_str).collect())
                        .unwrap_or_default()
                })
                .collect()
        }),
        _ => None,
    }
}

fn conflict(why: Conflict) -> Response {
    match why {
        Conflict::Cname => error(
            StatusCode::BAD_REQUEST,
            "BadRequest",
            "CNAME record sets can't coexist with other record sets with the same name.",
        ),
        Conflict::Failing | Conflict::NotFound => error(
            StatusCode::BAD_REQUEST,
            "BadRequest",
            "The record set could not be written.",
        ),
    }
}

async fn write(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(params): Path<HashMap<String, String>>,
    Query(query): Query<HashMap<String, String>>,
    Json(body): Json<Value>,
) -> Response {
    let (zone, kind, name) = (&params["zone"], &params["kind"], &params["name"]);
    let call = format!("PUT dnsZones/{zone}/{kind}/{name} {body}");
    if let Err(refusal) = gate(&books, &headers, call, true, (&params, &query)) {
        return refusal;
    }
    let properties = &body["properties"];
    let Some(values) = values_in(kind, properties) else {
        return error(
            StatusCode::BAD_REQUEST,
            "BadRequest",
            &format!("The request body is not a record set of type {kind}."),
        );
    };
    let ttl = properties["TTL"].as_u64().unwrap_or(3600);
    let mut books = books.lock().unwrap();
    let zone = books.zone_named(zone).expect("gated").name;
    let host = full(name, &zone);
    let existed = books.at(&host).iter().any(|record| &record.kind == kind);
    match books.set(&host, kind, &values, ttl) {
        Ok(()) => {
            let held: Vec<Held> = books
                .at(&host)
                .into_iter()
                .filter(|record| &record.kind == kind)
                .collect();
            let status = if existed {
                StatusCode::OK
            } else {
                StatusCode::CREATED
            };
            (status, Json(set_json(&zone, &host, kind, &held))).into_response()
        }
        Err(why) => conflict(why),
    }
}

async fn remove(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(params): Path<HashMap<String, String>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let (zone, kind, name) = (&params["zone"], &params["kind"], &params["name"]);
    let call = format!("DELETE dnsZones/{zone}/{kind}/{name}");
    if let Err(refusal) = gate(&books, &headers, call, true, (&params, &query)) {
        return refusal;
    }
    let mut books = books.lock().unwrap();
    let zone = books.zone_named(zone).expect("gated").name;
    let host = full(name, &zone);
    let held: Vec<Held> = books
        .at(&host)
        .into_iter()
        .filter(|record| &record.kind == kind)
        .collect();
    let Some(first) = held.first() else {
        return StatusCode::NO_CONTENT.into_response();
    };
    match books.set(&host, kind, &[], first.ttl) {
        Ok(()) => StatusCode::OK.into_response(),
        Err(why) => conflict(why),
    }
}
