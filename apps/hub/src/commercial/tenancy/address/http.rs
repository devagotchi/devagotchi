//! The address page's typed endpoints (`.ai/patterns/api.md`), for the signed-in person on their
//! own space's page (`apps/web/src/routes/(space)/account/address/`). The edge's certificate check, which asks
//! after the spaces' live domains too, is `web::tls::tls_ask`.
//!
//! - [`TENANCY_ADDRESS_GET`]: where the space's AI apps connect, its username, its domains.
//! - [`TENANCY_USERNAME_TAKE`]: a username, where the plan gives one (C13).
//! - [`TENANCY_DOMAIN_ADD`], [`TENANCY_DOMAIN_CHECK`], [`TENANCY_DOMAIN_SET`],
//!   [`TENANCY_DOMAIN_REMOVE`]: a domain of the space's own (C15), behind the release flag
//!   `tenancy.own_domains` (`model::OWN_DOMAINS`): off, `not_available`, and the page's domains
//!   say `not_available`.
//!
//! Who is asking comes from the browser's session, from this hub's own pages only; a change must
//! carry this hub's origin. Each change is on the space's chain and in the audit.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, BridgeResult, Endpoint, Gate, HttpMethod};
use serde_json::json;

use super::model::{
    ADDRESS_PATH, AddressChanged, DomainAdd, DomainNamed, DomainSet, OWN_DOMAINS, Switched,
    UsernameTake,
};
use crate::AppState;
use crate::engine::store::Store;
use crate::identity::Subject;
use crate::ui::web::{
    encode,
    routes::{Who, who},
};

const LATER: Ai = Ai::Later(
    "poam.md 97: an AI may read and check its person's own address and domain; no tool does yet",
);
const PERSON: Ai = Ai::PersonOnly(
    "the space's own address and its DNS: its person chooses them, signed in on its page",
);

const SEEN: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "no_addresses",
    "issuer_unavailable",
];

/// `tenancy_address_get`: the space's addresses, username and domains.
pub const TENANCY_ADDRESS_GET: Endpoint = Endpoint {
    name: "tenancy_address_get",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/address",
    input: None,
    output: "AddressAnswer",
    refusals: SEEN,
    ai: LATER,
    gate: None,
};

/// `tenancy_username_take`: a username for the space's address.
pub const TENANCY_USERNAME_TAKE: Endpoint = Endpoint {
    name: "tenancy_username_take",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/address/username",
    input: Some("UsernameTake"),
    output: "AddressChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "no_addresses",
        "invalid_request",
        "invalid_name",
        "name_reserved",
        "name_blocked",
        "name_is_email",
        "name_taken",
        "username_held",
        "plan_limit",
        "issuer_unavailable",
    ],
    ai: PERSON,
    gate: None,
};

const DOMAIN: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "not_available",
    "no_addresses",
    "invalid_request",
    "invalid_domain",
    "domain_not_offered",
    "domain_not_found",
    "issuer_unavailable",
];

/// `tenancy_domain_add`: a domain of the space's own, waiting for its two records.
pub const TENANCY_DOMAIN_ADD: Endpoint = Endpoint {
    name: "tenancy_domain_add",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/address/domains",
    input: Some("DomainAdd"),
    output: "AddressChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_available",
        "no_addresses",
        "invalid_request",
        "invalid_domain",
        "domain_not_offered",
        "domain_is_the_service",
        "domain_is_an_address",
        "domain_added",
        "domain_waiting",
        "plan_limit",
        "issuer_unavailable",
    ],
    ai: PERSON,
    gate: Some(Gate::flag(OWN_DOMAINS.key)),
};

/// `tenancy_domain_check`: ask DNS for the domain's records now; live when both check out.
pub const TENANCY_DOMAIN_CHECK: Endpoint = Endpoint {
    name: "tenancy_domain_check",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/address/domains/check",
    input: Some("DomainNamed"),
    output: "AddressChanged",
    refusals: DOMAIN,
    ai: LATER,
    gate: Some(Gate::flag(OWN_DOMAINS.key)),
};

/// `tenancy_domain_set`: set the records through the space's own DNS connection, then check.
pub const TENANCY_DOMAIN_SET: Endpoint = Endpoint {
    name: "tenancy_domain_set",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/address/domains/set",
    input: Some("DomainSet"),
    output: "AddressChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_available",
        "no_addresses",
        "invalid_request",
        "invalid_domain",
        "domain_not_offered",
        "domain_not_found",
        "connection_not_found",
        "connection_key",
        "dns_not_supported",
        "dns_no_zone",
        "dns_refused",
        "dns_failed",
        "records_in_the_way",
        "turned_off",
        "issuer_unavailable",
    ],
    ai: PERSON,
    gate: Some(Gate::flag(OWN_DOMAINS.key)),
};

/// `tenancy_domain_remove`: the domain no longer opens the space.
pub const TENANCY_DOMAIN_REMOVE: Endpoint = Endpoint {
    name: "tenancy_domain_remove",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/address/domains/remove",
    input: Some("DomainNamed"),
    output: "AddressChanged",
    refusals: DOMAIN,
    ai: PERSON,
    gate: Some(Gate::flag(OWN_DOMAINS.key)),
};

fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store.",
        "Try again in a moment.",
    )
}

/// A refusal of the address page's, with its status and what to do next.
fn refused(state: &AppState, error: &BridgeError) -> Response {
    let plans = state
        .hub
        .config
        .site()
        .plans_url(&state.hub.config.public_url);
    let (status, next) = match error.code.as_str() {
        "no_addresses" | "domain_not_offered" => (StatusCode::NOT_FOUND, "/home"),
        "plan_limit" => (StatusCode::FORBIDDEN, plans.as_str()),
        "domain_not_found" | "connection_not_found" => (StatusCode::NOT_FOUND, ADDRESS_PATH),
        "invalid_request" | "invalid_name" | "invalid_domain" | "name_reserved"
        | "name_blocked" | "name_is_email" => (StatusCode::BAD_REQUEST, ADDRESS_PATH),
        "name_taken"
        | "username_held"
        | "domain_is_the_service"
        | "domain_is_an_address"
        | "domain_added"
        | "domain_waiting"
        | "dns_not_supported"
        | "dns_no_zone"
        | "records_in_the_way"
        | "connection_key" => (StatusCode::CONFLICT, ADDRESS_PATH),
        "dns_refused" | "dns_failed" => (StatusCode::BAD_GATEWAY, ADDRESS_PATH),
        code if code.starts_with("vaultix_") => (StatusCode::BAD_GATEWAY, ADDRESS_PATH),
        _ => {
            tracing::error!(target: "hub", "address: {}", error.message);
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, next)
}

/// The signed-in person and the store, asked from this hub's own pages only; a change (a post)
/// must also carry this hub's origin; `endpoint`'s flag on for them (`crate::ops::flags::http::gate`).
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    endpoint: &Endpoint,
) -> Result<(Subject, Store), Box<Response>> {
    let changing = endpoint.method != HttpMethod::Get;
    let not_here = || {
        refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub gives its spaces no addresses of their own.",
            "/home",
        )
    };
    let Some(sign_in) = state
        .passkeys
        .as_ref()
        .filter(|_| state.hub.config.multi_tenant())
    else {
        return Err(Box::new(not_here()));
    };
    let site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok());
    let from_here = !changing || crate::ui::web::from_this_hub(headers, &state.hub.config);
    if site.is_some_and(|site| site != "same-origin") || !from_here {
        return Err(Box::new(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages show or change your address.",
            ADDRESS_PATH,
        )));
    }
    match who(state, headers).await {
        Who::Person(subject) if subject.tenant.is_some() => {
            match crate::ops::flags::http::gate(state, endpoint, Some(&subject)) {
                Some(refused) => Err(Box::new(refused)),
                None => Ok((subject, sign_in.accounts().store().clone())),
            }
        }
        Who::SignedOut => Err(Box::new(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see and change your address.",
            &format!("/auth/login?return_to={}", encode(ADDRESS_PATH)),
        ))),
        Who::Unavailable => Err(Box::new(unavailable())),
        _ => Err(Box::new(not_here())),
    }
}

/// What is on for `subject` on this page (`crate::ops::flags`).
fn switched(state: &AppState, subject: &Subject) -> Switched {
    let on = |key| crate::ops::flags::http::on(state, key, Some(subject));
    let untried = crate::deployment::dns::model::UNTRIED_ADAPTERS.key;
    Switched {
        own_domains: on(OWN_DOMAINS.key),
        untried_adapters: on(untried),
    }
}

fn invalid(rejection: &JsonRejection) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        ADDRESS_PATH,
    )
}

/// The change's audit line and answer: what it recorded, and the page as it is now.
async fn changed(
    state: &AppState,
    store: &Store,
    subject: &Subject,
    endpoint: &Endpoint,
    target: &str,
    done: BridgeResult<String>,
) -> Response {
    let place = subject.tenant.clone().unwrap_or_default();
    match state
        .hub
        .recorded(subject, endpoint.name, &place, target, done)
        .await
    {
        Ok(rmcp::Json(recorded)) => match state
            .hub
            .address(store, subject, switched(state, subject))
            .await
        {
            Ok(address) => (
                [(header::CACHE_CONTROL, "no-store")],
                Json(AddressChanged { recorded, address }),
            )
                .into_response(),
            Err(error) => refused(state, &error),
        },
        Err(rmcp::Json(error)) => refused(state, &error),
    }
}

/// [`TENANCY_ADDRESS_GET`].
pub async fn tenancy_address_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (subject, store) = match person(&state, &headers, &TENANCY_ADDRESS_GET).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let on = switched(&state, &subject);
    match state.hub.address(&store, &subject, on).await {
        Ok(address) => ([(header::CACHE_CONTROL, "no-store")], Json(address)).into_response(),
        Err(error) => refused(&state, &error),
    }
}

/// [`TENANCY_USERNAME_TAKE`].
pub async fn tenancy_username_take(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<UsernameTake>, JsonRejection>,
) -> Response {
    let (subject, store) = match person(&state, &headers, &TENANCY_USERNAME_TAKE).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let taken = (state.hub)
        .take_username(&store, &subject, &input.label, &input.suffix)
        .await
        .map(|host| format!("{host}: taken"));
    let endpoint = &TENANCY_USERNAME_TAKE;
    changed(&state, &store, &subject, endpoint, &input.label, taken).await
}

/// [`TENANCY_DOMAIN_ADD`].
pub async fn tenancy_domain_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DomainAdd>, JsonRejection>,
) -> Response {
    let (subject, store) = match person(&state, &headers, &TENANCY_DOMAIN_ADD).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let added = state.hub.domain_add(&store, &subject, &input).await;
    changed(
        &state,
        &store,
        &subject,
        &TENANCY_DOMAIN_ADD,
        &input.domain,
        added,
    )
    .await
}

/// [`TENANCY_DOMAIN_CHECK`].
pub async fn tenancy_domain_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DomainNamed>, JsonRejection>,
) -> Response {
    let (subject, store) = match person(&state, &headers, &TENANCY_DOMAIN_CHECK).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let checked = state
        .hub
        .domain_check(&store, &subject, &input.domain)
        .await;
    changed(
        &state,
        &store,
        &subject,
        &TENANCY_DOMAIN_CHECK,
        &input.domain,
        checked,
    )
    .await
}

/// [`TENANCY_DOMAIN_SET`]. The connection's key is used by the hub and never answered or
/// recorded.
pub async fn tenancy_domain_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DomainSet>, JsonRejection>,
) -> Response {
    let (subject, store) = match person(&state, &headers, &TENANCY_DOMAIN_SET).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let connections = crate::connections::model::ON.key;
    if let Some(off) = crate::ops::flags::http::refuse_off(&state, connections, Some(&subject)) {
        return off;
    }
    let untried = switched(&state, &subject).untried_adapters;
    let set = state
        .hub
        .domain_set(&store, &subject, &input, untried)
        .await;
    changed(
        &state,
        &store,
        &subject,
        &TENANCY_DOMAIN_SET,
        &input.domain,
        set,
    )
    .await
}

/// [`TENANCY_DOMAIN_REMOVE`].
pub async fn tenancy_domain_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DomainNamed>, JsonRejection>,
) -> Response {
    let (subject, store) = match person(&state, &headers, &TENANCY_DOMAIN_REMOVE).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let removed = state
        .hub
        .domain_remove(&store, &subject, &input.domain)
        .await;
    changed(
        &state,
        &store,
        &subject,
        &TENANCY_DOMAIN_REMOVE,
        &input.domain,
        removed,
    )
    .await
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(TENANCY_ADDRESS_GET.path, get(tenancy_address_get))
        .route(TENANCY_USERNAME_TAKE.path, post(tenancy_username_take))
        .route(TENANCY_DOMAIN_ADD.path, post(tenancy_domain_add))
        .route(TENANCY_DOMAIN_CHECK.path, post(tenancy_domain_check))
        .route(TENANCY_DOMAIN_SET.path, post(tenancy_domain_set))
        .route(TENANCY_DOMAIN_REMOVE.path, post(tenancy_domain_remove))
}
