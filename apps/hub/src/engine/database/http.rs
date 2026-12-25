//! The database's typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Settings ›
//! Database, each declared once as an `Endpoint`, listed in `ENDPOINTS`, and mounted from its
//! declaration by `routes()`:
//!
//! - [`DATABASE_GET`]: the database's version, size, connections, health, extensions and
//!   migrations (`service:read`).
//! - [`DATABASE_VAULT_GET`]: every secret the service keeps sealed, by name, never its value
//!   (`service:read`).
//!
//! Who asks comes from the browser's session (G8), through the one gate
//! (`crate::identity::authz::http::allowed`), as the access matrix says (`authz/matrix/model.rs`): anyone not
//! on the staff gets the empty `not_found`, staff without the permission `not_permitted`. A store
//! that fails is `issuer_unavailable`, never an empty answer.

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::model::DATABASE_PATH;
use crate::AppState;
use crate::identity::authz::model::Permission;

const OPERATOR: Ai = Ai::PersonOnly(
    "the database and what its vault keeps are for the people who run the service, in Cloud Admin",
);

const READ: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "issuer_unavailable",
];

/// `database_get`: what Settings › Database shows of the database itself.
pub const DATABASE_GET: Endpoint = Endpoint {
    name: "database_get",
    method: HttpMethod::Get,
    path: "/api/v1/database",
    input: None,
    output: "DatabaseAnswer",
    refusals: READ,
    ai: OPERATOR,
    gate: None,
};

/// `database_vault_get`: what Settings › Database shows of the vault.
pub const DATABASE_VAULT_GET: Endpoint = Endpoint {
    name: "database_vault_get",
    method: HttpMethod::Get,
    path: "/api/v1/database/vault",
    input: None,
    output: "VaultAnswer",
    refusals: READ,
    ai: OPERATOR,
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[DATABASE_GET, DATABASE_VAULT_GET];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(DATABASE_GET.path, get(database_get))
        .route(DATABASE_VAULT_GET.path, get(database_vault_get))
}

/// [`DATABASE_GET`].
pub async fn database_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(refusal) =
        crate::identity::authz::http::allowed(&state, &headers, Permission::ServiceRead).await
    {
        return refusal;
    }
    let Some(hub) = state.passkeys.as_ref() else {
        return not_found();
    };
    match super::service::database(hub.accounts().store()).await {
        Ok(answer) => answered(answer),
        Err(error) => unavailable(&error),
    }
}

/// [`DATABASE_VAULT_GET`].
pub async fn database_vault_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(refusal) =
        crate::identity::authz::http::allowed(&state, &headers, Permission::ServiceRead).await
    {
        return refusal;
    }
    let Some(hub) = state.passkeys.as_ref() else {
        return not_found();
    };
    match super::service::vault(hub.accounts(), state.hub.providers.as_deref()).await {
        Ok(answer) => answered(answer),
        Err(error) => unavailable(&error),
    }
}

fn answered(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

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

fn unavailable(error: &BridgeError) -> Response {
    tracing::error!(target: "hub", code = %error.code, "database: {}", error.message);
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not read its database just now. Try again in a minute.",
        DATABASE_PATH,
    )
}
