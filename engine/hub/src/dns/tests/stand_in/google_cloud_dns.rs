//! Google Cloud DNS's REST API v1 and Google's OAuth 2.0 token endpoint, as their documentation
//! gives them (read 2026-12-23: https://dns.googleapis.com/$discovery/rest?version=v1,
//! https://docs.cloud.google.com/dns/docs/reference/rest/v1/managedZones/list,
//! `.../resourceRecordSets/list`, `.../changes/create`, https://docs.cloud.google.com/dns/quotas,
//! https://docs.cloud.google.com/resource-manager/docs/core_errors,
//! https://developers.google.com/identity/protocols/oauth2/service-account):
//!
//! - `POST /token` takes the form `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer` and
//!   `assertion`, a JWT whose payload's `iss` is the service account's email, `aud`
//!   `https://oauth2.googleapis.com/token` and `scope` the scopes asked for (its signature is not
//!   checked here); it answers `access_token`, `expires_in`, `token_type`, or refuses as RFC 6749
//!   §5.2 does with 400 and `{"error", "error_description"}`: `invalid_grant` "Invalid JWT
//!   Signature." for a key that is not the account's, `invalid_scope` "Invalid OAuth scope or ID
//!   token audience provided." (Google documents the words, not the status). The words for a
//!   wrong grant type or audience are this stand-in's own;
//! - the API takes only a token it issued: 401 `UNAUTHENTICATED` (`authError`) for another;
//!   throttling is a 429 `RESOURCE_EXHAUSTED` with the reason `rateLimitExceeded` and no
//!   `Retry-After` (none is documented);
//! - `GET /dns/v1/projects/{project}/managedZones?dnsName=` lists the project's zones of that
//!   name: the public one, and a private one of the same name (as a project may hold beside it,
//!   `visibility`), each `name`, `dnsName` with its trailing dot, `id` a uint64 as a string;
//! - `GET .../managedZones/{zone}/rrsets?name=` lists the sets at a name, each `name`, `type`,
//!   `ttl`, `rrdatas` (a TXT quoted, a CNAME's target with its trailing dot); an empty list comes
//!   without `rrsets`, as ProtoJSON omits empty lists (https://protobuf.dev/programming-guides/json/);
//! - `POST .../managedZones/{zone}/changes` makes a change all or none: each deletion must match
//!   its set exactly (TTL and values), each addition's set must not be there after the deletions,
//!   every name absolute (its trailing dot); it answers the `Change`, `status` `pending`.
//!
//! Errors are `{"error": {"code", "message", "errors": [{"domain", "reason", "message"}],
//! "status"}}`. Cloud DNS's own reasons and words for a refused change (a CNAME beside another
//! record, a set that exists, a deletion that does not match, a name refused) are not in its
//! documentation: the stand-in answers with the reasons and words of Google's standard errors
//! table, and the status `google/rpc/code.proto` maps them to.

use std::collections::{BTreeMap, HashMap};

use axum::{
    Form, Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};

use super::{Conflict, Gate, Held, Kit, Shared};

const PROJECT: &str = "dns-tests";
const EMAIL: &str = "dns-tests@dns-tests.iam.gserviceaccount.com";
const GRANT: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";
const AUDIENCE: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/ndev.clouddns.readwrite";
/// The standard table's words for `invalid`, which a write the test makes fail is answered with.
const INVALID: &str = "The request failed because it contained an invalid value.";

pub(crate) const KIT: Kit = Kit {
    id: "google-cloud-dns",
    credentials: &[
        ("project_id", PROJECT),
        (
            "service_account_key",
            "{service-account:dns-tests@dns-tests.iam.gserviceaccount.com}",
        ),
    ],
    key: EMAIL,
    router,
    zone_id,
    proxies: false,
    refused: "invalid_grant: Invalid JWT Signature.",
    next: "service account",
    failing: INVALID,
};

/// A managed zone's own name: lowercase letters, digits and dashes, from its domain.
fn zone_id(name: &str) -> String {
    name.replace('.', "-")
}

fn error(status: StatusCode, canonical: &str, reason: &str, message: &str) -> Response {
    let body = json!({ "error": { "code": status.as_u16(), "message": message,
        "errors": [{ "message": message, "domain": "global", "reason": reason }],
        "status": canonical } });
    (status, Json(body)).into_response()
}

fn not_found() -> Response {
    error(
        StatusCode::NOT_FOUND,
        "NOT_FOUND",
        "notFound",
        "The requested operation failed because a resource associated with the request could not be found.",
    )
}

fn token_error(error: &str, description: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": error, "error_description": description })),
    )
        .into_response()
}

/// A JWT's payload, decoded (base64url), when its header says RS256.
fn claims(assertion: &str) -> Option<Value> {
    let mut parts = assertion.split('.');
    let (header, payload, _signature) = (parts.next()?, parts.next()?, parts.next()?);
    let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header).ok()?).ok()?;
    (header["alg"] == "RS256").then_some(())?;
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).ok()?).ok()
}

/// The token endpoint: a token for the kit's service account only. Not a call to the API, so
/// not throttled.
async fn token(State(books): State<Shared>, Form(form): Form<HashMap<String, String>>) -> Response {
    if form.get("grant_type").map(String::as_str) != Some(GRANT) {
        return token_error("unsupported_grant_type", "Invalid grant_type.");
    }
    let Some(claims) = form
        .get("assertion")
        .and_then(|assertion| claims(assertion))
    else {
        return token_error("invalid_grant", "Invalid JWT Signature.");
    };
    let issuer = claims["iss"].as_str().unwrap_or_default();
    if issuer != books.lock().unwrap().key {
        return token_error("invalid_grant", "Invalid JWT Signature.");
    }
    if claims["aud"] != AUDIENCE {
        return token_error(
            "invalid_grant",
            "Invalid JWT: the audience is not the token endpoint.",
        );
    }
    let scopes = claims["scope"].as_str().unwrap_or_default();
    if !scopes.split(' ').any(|scope| scope == SCOPE) {
        return token_error(
            "invalid_scope",
            "Invalid OAuth scope or ID token audience provided.",
        );
    }
    Json(
        json!({ "access_token": format!("ya29.{}", URL_SAFE_NO_PAD.encode(issuer)),
        "expires_in": 3600, "token_type": "Bearer" }),
    )
    .into_response()
}

/// The service account a bearer token was issued to, when it is one this stand-in issued.
fn account(headers: &HeaderMap) -> Option<String> {
    let token = headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ya29.")?;
    String::from_utf8(URL_SAFE_NO_PAD.decode(token).ok()?).ok()
}

fn gate(books: &Shared, headers: &HeaderMap, call: String, write: bool) -> Result<(), Response> {
    match books
        .lock()
        .unwrap()
        .seen(call, write, account(headers).as_deref())
    {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err(error(
            StatusCode::TOO_MANY_REQUESTS,
            "RESOURCE_EXHAUSTED",
            "rateLimitExceeded",
            "Too many requests have been sent within a given time span.",
        )),
        Gate::Refuse => Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHENTICATED",
            "authError",
            "The authorization credentials provided for the request are invalid.",
        )),
    }
}

/// The call let through, for the kit's project and (when named) its zone.
fn allowed(
    books: &Shared,
    headers: &HeaderMap,
    call: String,
    write: bool,
    (project, zone): (&str, Option<&str>),
) -> Result<(), Response> {
    gate(books, headers, call, write)?;
    let books = books.lock().unwrap();
    let held = zone.is_none_or(|zone| books.zone_by_id(zone).is_some());
    if project != PROJECT || !held {
        return Err(not_found());
    }
    Ok(())
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/token", post(token))
        .route("/dns/v1/projects/{project}/managedZones", get(zones))
        .route(
            "/dns/v1/projects/{project}/managedZones/{zone}/rrsets",
            get(sets),
        )
        .route(
            "/dns/v1/projects/{project}/managedZones/{zone}/changes",
            post(change),
        )
        .with_state(books)
}

fn plain(name: &str) -> String {
    name.trim_end_matches('.').to_ascii_lowercase()
}

async fn zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(project): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let wanted = query.get("dnsName").cloned();
    let call = format!(
        "GET /dns/v1/projects/{project}/managedZones?dnsName={}",
        wanted.clone().unwrap_or_default()
    );
    if let Err(refusal) = allowed(&books, &headers, call, false, (&project, None)) {
        return refusal;
    }
    let books = books.lock().unwrap();
    let mut zones = Vec::new();
    if let Some(zone) = books.zone.as_ref()
        && wanted
            .as_deref()
            .is_none_or(|wanted| plain(wanted) == zone.name)
    {
        let servers: Vec<String> = (1..=4)
            .map(|n| format!("ns-cloud-a{n}.googledomains.com."))
            .collect();
        for (name, visibility, id) in [
            (
                format!("{}-private", zone.id),
                "private",
                "1185512763958129801",
            ),
            (zone.id.clone(), "public", "4927384756389012345"),
        ] {
            zones.push(json!({ "kind": "dns#managedZone", "name": name,
                "dnsName": format!("{}.", zone.name), "description": "", "id": id,
                "nameServers": servers, "creationTime": "2026-12-23T00:00:00.000Z",
                "visibility": visibility }));
        }
    }
    let mut body = json!({ "kind": "dns#managedZonesListResponse" });
    if !zones.is_empty() {
        body["managedZones"] = Value::Array(zones);
    }
    Json(body).into_response()
}

/// A value as Cloud DNS answers it.
fn rrdata(kind: &str, content: &str) -> String {
    match kind {
        "TXT" => format!("\"{}\"", content.replace('\\', "\\\\").replace('"', "\\\"")),
        "CNAME" => format!("{content}."),
        _ => content.to_string(),
    }
}

/// A value as sent, as the books hold it: a TXT's quoted strings joined, a CNAME's dot dropped.
fn content(kind: &str, rrdata: &str) -> String {
    match kind {
        "TXT" if rrdata.starts_with('"') => {
            let (mut out, mut quoted, mut escaped) = (String::new(), false, false);
            for c in rrdata.chars() {
                match (escaped, c) {
                    (true, c) => {
                        out.push(c);
                        escaped = false;
                    }
                    (false, '\\') => escaped = true,
                    (false, '"') => quoted = !quoted,
                    (false, c) if quoted => out.push(c),
                    _ => {}
                }
            }
            out
        }
        "CNAME" => rrdata.trim_end_matches('.').to_string(),
        _ => rrdata.to_string(),
    }
}

/// The sets at `name`, by type, as Cloud DNS answers them.
fn sets_at(books: &super::Books, name: &str) -> Vec<Value> {
    let mut by_type: BTreeMap<String, Vec<Held>> = BTreeMap::new();
    for record in books.at(name) {
        by_type.entry(record.kind.clone()).or_default().push(record);
    }
    by_type
        .into_iter()
        .map(|(kind, held)| {
            let values: Vec<String> = held
                .iter()
                .map(|record| rrdata(&kind, &record.content))
                .collect();
            json!({ "kind": "dns#resourceRecordSet", "name": format!("{}.", plain(name)),
                "type": kind, "ttl": held[0].ttl, "rrdatas": values })
        })
        .collect()
}

async fn sets(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((project, zone)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let name = query.get("name").cloned().unwrap_or_default();
    let call = format!("GET /dns/v1/projects/{project}/managedZones/{zone}/rrsets?name={name}");
    if let Err(refusal) = allowed(&books, &headers, call, false, (&project, Some(&zone))) {
        return refusal;
    }
    let rrsets = sets_at(&books.lock().unwrap(), &name);
    let mut body = json!({ "kind": "dns#resourceRecordSetsListResponse" });
    if !rrsets.is_empty() {
        body["rrsets"] = Value::Array(rrsets);
    }
    Json(body).into_response()
}

/// One set of a change: its full name, type, TTL and values as the books hold them.
struct Rrset {
    name: String,
    kind: String,
    ttl: u64,
    values: Vec<String>,
}

/// What the books hold of `set`'s name and type.
fn held(books: &super::Books, set: &Rrset) -> Vec<Held> {
    books
        .at(&set.name)
        .into_iter()
        .filter(|record| record.kind == set.kind)
        .collect()
}

/// The sets of `field`, when each reads, its name absolute and in the zone.
fn rrsets(body: &Value, field: &str, zone: &str) -> Option<Vec<Rrset>> {
    let sets = match &body[field] {
        Value::Null => return Some(Vec::new()),
        sets => sets.as_array()?,
    };
    sets.iter()
        .map(|set| {
            let name = set["name"].as_str()?;
            let kind = set["type"].as_str()?.to_string();
            let full = plain(name);
            let inside = full == zone || full.ends_with(&format!(".{zone}"));
            (name.ends_with('.') && inside).then_some(())?;
            let values = set["rrdatas"]
                .as_array()?
                .iter()
                .map(|value| value.as_str().map(|value| content(&kind, value)))
                .collect::<Option<Vec<_>>>()?;
            Some(Rrset {
                name: full,
                ttl: set["ttl"].as_u64()?,
                kind,
                values,
            })
        })
        .collect()
}

async fn change(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path((project, zone)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let call = format!("POST /dns/v1/projects/{project}/managedZones/{zone}/changes {body}");
    if let Err(refusal) = allowed(&books, &headers, call, true, (&project, Some(&zone))) {
        return refusal;
    }
    let mut books = books.lock().unwrap();
    let domain = books.zone.clone().map(|zone| zone.name).unwrap_or_default();
    let (Some(deletions), Some(additions)) = (
        rrsets(&body, "deletions", &domain),
        rrsets(&body, "additions", &domain),
    ) else {
        return error(
            StatusCode::BAD_REQUEST,
            "INVALID_ARGUMENT",
            "invalidParameter",
            "The request failed because it contained an invalid parameter or parameter value.",
        );
    };
    let conflict = || {
        error(
            StatusCode::CONFLICT,
            "ABORTED",
            "conflict",
            "The API request cannot be completed because the requested operation would conflict with an existing item.",
        )
    };
    // The set each change leaves, by name and type: deletions first, then additions.
    let mut after: BTreeMap<(String, String), (Vec<String>, u64)> = BTreeMap::new();
    for set in &deletions {
        let now = held(&books, set);
        let mut values: Vec<&String> = now.iter().map(|record| &record.content).collect();
        let mut asked: Vec<&String> = set.values.iter().collect();
        values.sort();
        asked.sort();
        if now.is_empty() || values != asked || now.iter().any(|record| record.ttl != set.ttl) {
            return conflict();
        }
        after.insert((set.name.clone(), set.kind.clone()), (Vec::new(), set.ttl));
    }
    for set in &additions {
        let key = (set.name.clone(), set.kind.clone());
        let emptied = after.get(&key).is_some_and(|(values, _)| values.is_empty());
        if !held(&books, set).is_empty() && !emptied {
            return error(
                StatusCode::CONFLICT,
                "ALREADY_EXISTS",
                "duplicate",
                "The requested operation failed because it tried to create a resource that already exists.",
            );
        }
        after.insert(key, (set.values.clone(), set.ttl));
    }
    for ((name, kind), (values, ttl)) in &after {
        match books.set(name, kind, values, *ttl) {
            Ok(()) => {}
            Err(Conflict::Cname) => return conflict(),
            Err(Conflict::Failing) => {
                return error(
                    StatusCode::BAD_REQUEST,
                    "INVALID_ARGUMENT",
                    "invalid",
                    INVALID,
                );
            }
            Err(Conflict::NotFound) => return not_found(),
        }
    }
    let mut change = body.clone();
    change["kind"] = "dns#change".into();
    change["id"] = books.calls.len().to_string().into();
    change["startTime"] = "2026-12-23T00:00:00.000Z".into();
    change["status"] = "pending".into();
    change["isServing"] = true.into();
    Json(change).into_response()
}

/// A credential value a kit names as `{service-account:<client_email>}`: a service account's key
/// file as Google makes one (JSON with `client_email`, `private_key`, `private_key_id`), its key
/// a fresh RSA key made once per test run, so no private key is committed.
pub(crate) fn service_account(email: &str) -> String {
    static KEY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let key = KEY.get_or_init(|| crate::test_keys::rsa().pkcs8_pem);
    serde_json::json!({
        "type": "service_account",
        "project_id": "dns-tests",
        "private_key_id": "test-key-1",
        "private_key": key,
        "client_email": email,
        "token_uri": "https://oauth2.googleapis.com/token",
    })
    .to_string()
}
