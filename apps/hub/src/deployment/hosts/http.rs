//! The service's names' typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Settings ›
//! Domains: read with `service:read`, changed with `service:manage`, from this hub's own pages.
//!
//! - [`HOSTS_LIST`]: every name the server answers to, what each is for, its proof, and where each
//!   part is reached from the name the page is open on.
//! - [`HOSTS_ADD`]: a name (any ending) or an address on the list, with the part it serves at its
//!   root; checked at once.
//! - [`HOSTS_CHECK`]: check a name now: DNS, then HTTPS.
//! - [`HOSTS_REMOVE`]: take a name Cloud Admin added off the list.
//!
//! Who asks comes from the browser: the hub's owner by their session, or on a hosted hub a staff
//! member by the panel's own session (`crate::commercial::tenancy::web::roles::runner`) whose roles include the
//! permission. Anyone else gets the empty `not_found`. A change also carries this hub's origin, and
//! each is in the audit.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, BridgeResult, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{DOMAINS_PATH, HostAdd, HostNamed, HostsChanged};
use crate::AppState;
use crate::engine::store::Store;
use crate::identity::Subject;
use crate::identity::authz::http::{can, from_here};
use crate::identity::authz::model::Permission;
use crate::ui::web::routes::Who;

/// The operator names the service; no AI does.
const OPERATOR: Ai = Ai::PersonOnly(
    "the operator chooses the service's names from Cloud Admin; each one changes where people sign in",
);

const SEEN: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "not_permitted",
    "issuer_unavailable",
];

/// `hosts_list`: what the Domains page shows.
pub const HOSTS_LIST: Endpoint = Endpoint {
    name: "hosts_list",
    method: HttpMethod::Get,
    path: "/api/v1/hosts",
    input: None,
    output: "HostsAnswer",
    refusals: SEEN,
    ai: OPERATOR,
    gate: None,
};

/// `hosts_add`: a name or an address on the list, with its part.
pub const HOSTS_ADD: Endpoint = Endpoint {
    name: "hosts_add",
    method: HttpMethod::Post,
    path: "/api/v1/hosts/add",
    input: Some("HostAdd"),
    output: "HostsChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "invalid_name",
        "invalid_part",
        "address_takes_no_part",
        "name_is_a_space_address",
        "name_is_a_space_domain",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// `hosts_check`: check a name now.
pub const HOSTS_CHECK: Endpoint = Endpoint {
    name: "hosts_check",
    method: HttpMethod::Post,
    path: "/api/v1/hosts/check",
    input: Some("HostNamed"),
    output: "HostsChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "name_not_found",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// `hosts_remove`: a name Cloud Admin added, off the list.
pub const HOSTS_REMOVE: Endpoint = Endpoint {
    name: "hosts_remove",
    method: HttpMethod::Post,
    path: "/api/v1/hosts/remove",
    input: Some("HostNamed"),
    output: "HostsChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "name_not_found",
        "name_from_install",
        "name_in_use",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// Every endpoint of the service's names, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[HOSTS_LIST, HOSTS_ADD, HOSTS_CHECK, HOSTS_REMOVE];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(HOSTS_LIST.path, get(hosts_list))
        .route(HOSTS_ADD.path, post(hosts_add))
        .route(HOSTS_CHECK.path, post(hosts_check))
        .route(HOSTS_REMOVE.path, post(hosts_remove))
}

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/")
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store. Nothing was changed; try again in a minute.",
        DOMAINS_PATH,
    )
}

/// The person behind a request to the Domains page, whether they may change the list, and the
/// store. A change must carry this hub's origin; a read must come from its pages.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    change: bool,
) -> Result<(Subject, bool, Store), Response> {
    let here = if change {
        crate::ui::web::from_this_hub(headers, &state.hub.config)
    } else {
        from_here(state, headers)
    };
    if !here {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Open Cloud Admin › Settings › Domains on this hub itself; nothing was changed.",
            DOMAINS_PATH,
        ));
    }
    let Some(sign_in) = state.passkeys.as_ref() else {
        return Err(not_found());
    };
    let subject = match crate::commercial::tenancy::web::roles::runner(state, headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => {
            return Err(refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in as someone who runs this hub to see its names.",
                &format!(
                    "/auth/login?return_to={}",
                    crate::ui::web::encode(DOMAINS_PATH)
                ),
            ));
        }
        Who::Unavailable => return Err(unavailable()),
        Who::NotSetUp => return Err(not_found()),
    };
    // Anyone who holds no permission finds nothing here (a one-owner hub has no staff: its owner
    // holds them all).
    if !state.hub.config.is_owner(&subject.id)
        && !crate::identity::authz::http::on_staff(state, &subject.id)
    {
        return Err(not_found());
    }
    let may = |permission| can(state, &subject.id, permission);
    let needs = if change {
        Permission::ServiceManage
    } else {
        Permission::ServiceRead
    };
    if !may(needs) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_permitted",
            &format!(
                "Your role does not include {}, so nothing was changed. Ask the hub's operator for a role that does.",
                needs.as_str()
            ),
            DOMAINS_PATH,
        ));
    }
    let can_change = may(Permission::ServiceManage);
    Ok((subject, can_change, sign_in.accounts().store().clone()))
}

/// A refusal of a change, with its status.
fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_name" | "invalid_part" | "address_takes_no_part" => StatusCode::BAD_REQUEST,
        "name_not_found" => StatusCode::NOT_FOUND,
        "name_is_a_space_address"
        | "name_is_a_space_domain"
        | "name_from_install"
        | "name_in_use" => StatusCode::CONFLICT,
        _ => {
            tracing::error!(target: "hub", "hosts: {}", error.message);
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, DOMAINS_PATH)
}

fn invalid(rejection: &JsonRejection) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        DOMAINS_PATH,
    )
}

/// A change's audit line and answer: what it recorded, and the list as it is now.
async fn changed(
    state: &AppState,
    subject: &Subject,
    can_change: bool,
    endpoint: &Endpoint,
    target: &str,
    done: BridgeResult<String>,
) -> Response {
    match state
        .hub
        .recorded(subject, endpoint.audit_name(), "hub", target, done)
        .await
    {
        Ok(rmcp::Json(recorded)) => (
            [(header::CACHE_CONTROL, "no-store")],
            Json(HostsChanged {
                recorded,
                hosts: state.hub.hosts_answer(can_change),
            }),
        )
            .into_response(),
        Err(rmcp::Json(error)) => refused(&error),
    }
}

/// [`HOSTS_LIST`].
pub async fn hosts_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match person(&state, &headers, false).await {
        Ok((_, can_change, _)) => (
            [(header::CACHE_CONTROL, "no-store")],
            Json(state.hub.hosts_answer(can_change)),
        )
            .into_response(),
        Err(refusal) => refusal,
    }
}

/// [`HOSTS_ADD`].
pub async fn hosts_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<HostAdd>, JsonRejection>,
) -> Response {
    let (subject, can_change, store) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let added = state.hub.hosts_add(&store, &subject, &input).await;
    changed(&state, &subject, can_change, &HOSTS_ADD, &input.name, added).await
}

/// [`HOSTS_CHECK`].
pub async fn hosts_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<HostNamed>, JsonRejection>,
) -> Response {
    let (subject, can_change, store) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let checked = state.hub.hosts_check(&store, &input.name).await;
    changed(
        &state,
        &subject,
        can_change,
        &HOSTS_CHECK,
        &input.name,
        checked,
    )
    .await
}

/// [`HOSTS_REMOVE`].
pub async fn hosts_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<HostNamed>, JsonRejection>,
) -> Response {
    let (subject, can_change, store) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection),
    };
    let removed = state.hub.hosts_remove(&store, &input.name).await;
    changed(
        &state,
        &subject,
        can_change,
        &HOSTS_REMOVE,
        &input.name,
        removed,
    )
    .await
}
