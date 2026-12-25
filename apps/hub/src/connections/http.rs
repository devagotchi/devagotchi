//! Connections' typed endpoints (`.ai/engine/patterns/api.md`), each declared in [`ENDPOINTS`],
//! served by its handler here and mounted from its declaration.
//!
//! For the connections screen (`apps/web/src/routes/(space)/connections/`), as the signed-in person:
//!
//! - [`CONNECTIONS_LIST`]: the account's connections (never a key), the services it can add,
//!   and where an app calls them.
//! - [`CONNECTIONS_ADD`]: connect a service; its key is checked against the service before
//!   anything is kept (`Connections::add`). It is the MCP tool `connection_add` too, which an AI
//!   calls without the key: the person types it on the hub's own page (`crate::agenticff::input`), and
//!   every door writes the tool's one audit line.
//! - [`CONNECTIONS_REMOVE`]: end a connection.
//!
//! Who is asking comes from the browser's session, never from the request (G8), from this hub's
//! own pages only; a change must also carry this hub's origin. Each change is on the account's
//! chain and in the audit (G7).
//!
//! For an app: `connections_call` (`super::apps::http`), listed here with the domain's others.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, AiFacet, BridgeError, Effect, Endpoint, Gate, HttpMethod};
use serde_json::json;

use super::model::{ADD_PATH, ConnectionAdd, ConnectionRemove, ConnectionsChanged, ON};
use super::service::Connections;
use super::vaultix::ADMIN_PATH;
use crate::AppState;
use crate::identity::Subject;
use crate::ui::web::{
    encode,
    routes::{Who, who},
};

/// `connections_list`: the account's connections, the services it can add, and where an app
/// calls them.
pub const CONNECTIONS_LIST: Endpoint = Endpoint {
    name: "connections_list",
    method: HttpMethod::Get,
    path: "/api/v1/connections",
    input: None,
    output: "ConnectionsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "turned_off",
        "issuer_unavailable",
    ],
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: the `connections` tool lists the same connections in another shape (`ConnectionsView`); F3 joins an endpoint to its tool",
    ),
    gate: Some(Gate::flag(ON.key)),
};

/// `connections_add`: connect a service, its key checked first. The same action as the MCP
/// tool `connection_add`, which an AI calls without the key (`model::ConnectionAddCall`): only
/// the person types it, on the hub's own page, so an AI can start the action and only the
/// person can finish it.
pub const CONNECTIONS_ADD: Endpoint = Endpoint {
    name: "connections_add",
    method: HttpMethod::Post,
    path: "/api/v1/connections/add",
    input: Some("ConnectionAdd"),
    output: "ConnectionsChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "unknown_service",
        "invalid_name",
        "invalid_key",
        "key_refused",
        "check_failed",
        "service_unreachable",
        "invalid_reference",
        "vaultix_not_offered",
        "vaultix_not_set",
        "vaultix_sign_in",
        "vaultix_denied",
        "vaultix_secret_missing",
        "vaultix_unreachable",
        "turned_off",
        "issuer_unavailable",
    ],
    ai: Ai::Tool(AiFacet {
        tool: "connection_add",
        // Closed to API keys, as every connection tool is (`connections-gateway.md` X3): only a
        // person's own signed-in AI client calls it.
        scope: None,
        effect: Effect::Write,
        anchor: "connections.add.submit",
    }),
    gate: Some(Gate::flag(ON.key)),
};

/// `connections_remove`: end a connection.
pub const CONNECTIONS_REMOVE: Endpoint = Endpoint {
    name: "connections_remove",
    method: HttpMethod::Post,
    path: "/api/v1/connections/remove",
    input: Some("ConnectionRemove"),
    output: "ConnectionsChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "connection_not_found",
        "turned_off",
        "issuer_unavailable",
    ],
    ai: Ai::Later("agenticff-factory-flow.md F3b: an AI may end a connection; no tool does yet"),
    gate: Some(Gate::flag(ON.key)),
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[
    CONNECTIONS_LIST,
    CONNECTIONS_ADD,
    CONNECTIONS_REMOVE,
    super::apps::http::CONNECTIONS_CALL,
];

/// A refusal as a client reads it: `{error: {code, message, next}}`.
pub(super) fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

pub(super) fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

pub(super) fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store.",
        "Try again in a moment.",
    )
}

fn not_from_this_hub() -> Response {
    refuse(
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
        "Only this hub's own pages show or change your connections.",
        ADD_PATH,
    )
}

/// The person this browser is signed in to, with the connections and their tenant, asked from
/// this hub's own pages only; a change (a post) must also carry this hub's origin; `endpoint`'s
/// switch on for them.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    endpoint: &Endpoint,
) -> Result<(Arc<Connections>, Subject, String), Box<Response>> {
    let changing = endpoint.method != HttpMethod::Get;
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return Err(Box::new(not_from_this_hub()));
    }
    if changing && !crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Err(Box::new(not_from_this_hub()));
    }
    let not_here = || {
        refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub keeps no accounts of its own, so it holds no connections.",
            "Ask the hub's operator where your connections are kept.",
        )
    };
    let Some(connections) = state.hub.connections.clone() else {
        return Err(Box::new(not_here()));
    };
    match who(state, headers).await {
        Who::Person(subject) => match subject.tenant.clone() {
            Some(tenant) => match crate::ops::flags::http::gate(state, endpoint, Some(&subject)) {
                Some(off) => Err(Box::new(off)),
                None => Ok((connections, subject, tenant)),
            },
            None => Err(Box::new(not_here())),
        },
        Who::SignedOut => Err(Box::new(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see and change your connections.",
            &format!("/auth/login?return_to={}", encode(ADD_PATH)),
        ))),
        Who::NotSetUp => Err(Box::new(not_here())),
        Who::Unavailable => Err(Box::new(unavailable())),
    }
}

/// A change refused, with what to do next.
fn change_refused(error: &BridgeError) -> Response {
    if let Some((status, next)) = vaultix_refused(&error.code) {
        return refuse(status, &error.code, &error.message, next);
    }
    let (status, next) = match error.code.as_str() {
        "unknown_service" | "invalid_name" | "invalid_key" | "key_refused" | "invalid_request" => {
            (StatusCode::BAD_REQUEST, ADD_PATH)
        }
        "connection_not_found" => (StatusCode::NOT_FOUND, ADD_PATH),
        "check_failed" | "service_unreachable" => (
            StatusCode::BAD_GATEWAY,
            "Try again in a moment; nothing was kept.",
        ),
        _ => {
            tracing::error!(target: "hub", "connections: {}", error.message);
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, next)
}

/// A refusal about a Vaultix reference (X5): its status, and what to do next. The same on the
/// screen and for an app's call.
pub(super) fn vaultix_refused(code: &str) -> Option<(StatusCode, &'static str)> {
    Some(match code {
        "invalid_reference" | "vaultix_secret_missing" => (StatusCode::BAD_REQUEST, ADD_PATH),
        "vaultix_not_offered" => (StatusCode::FORBIDDEN, ADD_PATH),
        "vaultix_not_set" => (StatusCode::CONFLICT, ADMIN_PATH),
        "vaultix_sign_in" => (StatusCode::BAD_GATEWAY, ADMIN_PATH),
        "vaultix_denied" => (
            StatusCode::FORBIDDEN,
            "Give the hub's machine identity read access to that secret in Vaultix.",
        ),
        "vaultix_unreachable" => (
            StatusCode::BAD_GATEWAY,
            "Try again in a moment; Vaultix did not answer.",
        ),
        _ => return None,
    })
}

fn invalid(rejection: &JsonRejection, shape: &str) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &format!("{} The answer is `{shape}`.", rejection.body_text()),
        ADD_PATH,
    )
}

/// The change's answer: what it recorded, and the connections as they are now.
async fn changed(
    state: &AppState,
    connections: &Connections,
    tenant: &str,
    recorded: String,
) -> Response {
    match connections.list(tenant, &state.hub.config.public_url).await {
        Ok(list) => answer(ConnectionsChanged { recorded, list }),
        Err(error) => change_refused(&error),
    }
}

/// [`CONNECTIONS_LIST`].
pub async fn connections_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (connections, _, tenant) = match person(&state, &headers, &CONNECTIONS_LIST).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    match connections
        .list(&tenant, &state.hub.config.public_url)
        .await
    {
        Ok(list) => answer(list),
        Err(error) => change_refused(&error),
    }
}

/// [`CONNECTIONS_ADD`]. Audited as the action's line, the tool's (`connection_add`): the
/// connection's name and its service, never the key.
pub async fn connections_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ConnectionAdd>, JsonRejection>,
) -> Response {
    let (connections, subject, tenant) = match person(&state, &headers, &CONNECTIONS_ADD).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let input = match input {
        Ok(Json(input)) => input,
        Err(rejection) => return invalid(&rejection, "{service, name, key, reference}"),
    };
    let added = connections.add(&tenant, &subject.id, &input).await;
    let (place, target) = Connections::line(&input.service, &input.name);
    match state
        .hub
        .recorded(
            &subject,
            CONNECTIONS_ADD.audit_name(),
            &place,
            &target,
            added,
        )
        .await
    {
        Ok(rmcp::Json(recorded)) => changed(&state, &connections, &tenant, recorded).await,
        Err(rmcp::Json(error)) => change_refused(&error),
    }
}

/// [`CONNECTIONS_REMOVE`].
pub async fn connections_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ConnectionRemove>, JsonRejection>,
) -> Response {
    let (connections, subject, tenant) = match person(&state, &headers, &CONNECTIONS_REMOVE).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let input = match input {
        Ok(Json(input)) => input,
        Err(rejection) => return invalid(&rejection, "{name}"),
    };
    let removed = connections
        .remove(&tenant, &subject.id, &input.name)
        .await
        .map(|name| format!("{name}: removed"));
    match state
        .hub
        .recorded(&subject, CONNECTIONS_REMOVE.name, &input.name, "", removed)
        .await
    {
        Ok(rmcp::Json(recorded)) => changed(&state, &connections, &tenant, recorded).await,
        Err(rmcp::Json(error)) => change_refused(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(CONNECTIONS_LIST.path, get(connections_list))
        .route(CONNECTIONS_ADD.path, post(connections_add))
        .route(CONNECTIONS_REMOVE.path, post(connections_remove))
        .merge(super::apps::http::routes())
}
