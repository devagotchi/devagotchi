//! Providers' typed endpoints (`.ai/engine/patterns/api.md`): each declared once as an `Endpoint`,
//! listed in `ENDPOINTS`, and mounted from its declaration by `routes()`.
//!
//! For Cloud Admin → Settings → Providers (`apps/web/src/routes/(cloud)/cloud/settings/providers`):
//!
//! - [`PROVIDERS_LIST`]: every kind's catalog and the accounts connected, to staff.
//! - [`PROVIDERS_CONNECT`]: connect an account, its credentials checked by the provider first.
//! - [`PROVIDERS_CHECK`]: ask the provider again.
//! - [`PROVIDERS_USE`]: the account a kind uses.
//! - [`PROVIDERS_DISCONNECT`]: forget an account and its sealed secrets.
//!
//! `providers:read` sees them, `providers:manage` changes them (`crate::identity::authz`). Asked from this
//! hub's own pages only; each change is on the audit chain, never with a credential.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{
    PROVIDERS_PATH, ProviderAccountRef, ProviderConnect, ProvidersAnswer, ProvidersChanged,
};
use crate::AppState;
use crate::identity::authz::http::{allowed, can};
use crate::identity::authz::model::Permission;
use crate::ops::audit::AuditEntry;

const LATER: Ai = Ai::Later(
    "platform-foundations.md R2: the providers tools come with the providers:manage permission",
);

/// `providers_list`: every kind's catalog, and the accounts connected.
pub const PROVIDERS_LIST: Endpoint = Endpoint {
    name: "providers_list",
    method: HttpMethod::Get,
    path: "/api/v1/providers",
    input: None,
    output: "ProvidersAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "issuer_unavailable",
    ],
    ai: LATER,
    gate: None,
};

/// `providers_connect`: an account at a provider, checked by it before anything is kept.
pub const PROVIDERS_CONNECT: Endpoint = Endpoint {
    name: "providers_connect",
    method: HttpMethod::Post,
    path: "/api/v1/providers/connect",
    input: Some("ProviderConnect"),
    output: "ProvidersChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "unknown_provider",
        "invalid_credentials",
        "invalid_label",
        "label_taken",
        "credentials_refused",
        "check_failed",
        "issuer_unavailable",
    ],
    ai: LATER,
    gate: None,
};

/// `providers_check`: ask the provider again whether an account's credentials work.
pub const PROVIDERS_CHECK: Endpoint = Endpoint {
    name: "providers_check",
    method: HttpMethod::Post,
    path: "/api/v1/providers/check",
    input: Some("ProviderAccountRef"),
    output: "ProvidersChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "account_not_found",
        "secret_unreadable",
        "unknown_provider",
        "issuer_unavailable",
    ],
    ai: LATER,
    gate: None,
};

/// `providers_use`: the account its kind uses.
pub const PROVIDERS_USE: Endpoint = Endpoint {
    name: "providers_use",
    method: HttpMethod::Post,
    path: "/api/v1/providers/use",
    input: Some("ProviderAccountRef"),
    output: "ProvidersChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "account_not_found",
        "issuer_unavailable",
    ],
    ai: LATER,
    gate: None,
};

/// `providers_disconnect`: forget an account and its sealed secrets.
pub const PROVIDERS_DISCONNECT: Endpoint = Endpoint {
    name: "providers_disconnect",
    method: HttpMethod::Post,
    path: "/api/v1/providers/disconnect",
    input: Some("ProviderAccountRef"),
    output: "ProvidersChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "account_not_found",
        "issuer_unavailable",
    ],
    ai: LATER,
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[
    PROVIDERS_LIST,
    PROVIDERS_CONNECT,
    PROVIDERS_CHECK,
    PROVIDERS_USE,
    PROVIDERS_DISCONNECT,
];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(PROVIDERS_LIST.path, get(list))
        .route(PROVIDERS_CONNECT.path, post(connect))
        .route(PROVIDERS_CHECK.path, post(check))
        .route(PROVIDERS_USE.path, post(put_in_use))
        .route(PROVIDERS_DISCONNECT.path, post(disconnect))
}

/// A refusal as a client reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store.",
        "Try again in a moment.",
    )
}

fn not_here() -> Response {
    refuse(
        StatusCode::NOT_FOUND,
        "not_found",
        "This hub keeps no accounts of its own, so it connects no providers.",
        "/",
    )
}

fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "unknown_provider" | "invalid_credentials" | "invalid_label" | "credentials_refused" => {
            StatusCode::BAD_REQUEST
        }
        "label_taken" => StatusCode::CONFLICT,
        "account_not_found" => StatusCode::NOT_FOUND,
        "check_failed" => StatusCode::BAD_GATEWAY,
        "secret_unreadable" => StatusCode::CONFLICT,
        _ => {
            tracing::error!(target: "hub", "providers: {}", error.message);
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, PROVIDERS_PATH)
}

fn invalid(rejection: &JsonRejection, shape: &str) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &format!("{} The answer is `{shape}`.", rejection.body_text()),
        PROVIDERS_PATH,
    )
}

async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let subject = match allowed(&state, &headers, Permission::ProvidersRead).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Some(providers) = state.hub.providers.clone() else {
        return not_here();
    };
    match providers.list().await {
        Ok(accounts) => answer(ProvidersAnswer {
            catalog: devagotchi_providers::answer(),
            accounts,
            may_change: can(&state, &subject.id, Permission::ProvidersManage),
        }),
        Err(error) => refused(&error),
    }
}

/// The change's answer, after its audit line: what it did, the check it ran, and the accounts
/// as they are now.
async fn changed(
    state: &AppState,
    subject: &str,
    tool: &str,
    recorded: String,
    check: Option<super::model::CheckResult>,
) -> Response {
    let Some(providers) = state.hub.providers.clone() else {
        return not_here();
    };
    let audited = state
        .hub
        .audit
        .record(&AuditEntry {
            subject,
            via: "console",
            tool,
            broker: "",
            operation_id: "",
            outcome: "ok",
        })
        .await;
    if let Err(error) = audited {
        tracing::error!(target: "hub",
            "providers: the audit refused {tool}: {}",
            error.message
        );
        return unavailable();
    }
    // Mail goes through the email provider in use from now on (`notify::mail`).
    if let Some(hub) = &state.passkeys
        && let Err(error) = hub.mail().apply(Some(&providers)).await
    {
        tracing::error!(target: "hub", "providers: mail: {}", error.message);
    }
    match providers.list().await {
        Ok(accounts) => answer(ProvidersChanged {
            recorded,
            check,
            accounts,
        }),
        Err(error) => refused(&error),
    }
}

async fn connect(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ProviderConnect>, JsonRejection>,
) -> Response {
    let subject = match allowed(&state, &headers, Permission::ProvidersManage).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, "ProviderConnect"),
    };
    let Some(providers) = state.hub.providers.clone() else {
        return not_here();
    };
    match providers.connect(&subject.id, &input).await {
        Ok((account, check)) => {
            let recorded = format!(
                "Connected {} ({}){}.",
                account.label,
                account.provider_name,
                if account.in_use { ", in use" } else { "" }
            );
            changed(
                &state,
                &subject.id,
                "providers.connect",
                recorded,
                Some(check),
            )
            .await
        }
        Err(error) => refused(&error),
    }
}

async fn check(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ProviderAccountRef>, JsonRejection>,
) -> Response {
    let subject = match allowed(&state, &headers, Permission::ProvidersManage).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, "ProviderAccountRef"),
    };
    let Some(providers) = state.hub.providers.clone() else {
        return not_here();
    };
    match providers.check(&input.id).await {
        Ok(result) => {
            let recorded = result.message.clone();
            changed(
                &state,
                &subject.id,
                "providers.check",
                recorded,
                Some(result),
            )
            .await
        }
        Err(error) => refused(&error),
    }
}

async fn put_in_use(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ProviderAccountRef>, JsonRejection>,
) -> Response {
    let subject = match allowed(&state, &headers, Permission::ProvidersManage).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, "ProviderAccountRef"),
    };
    let Some(providers) = state.hub.providers.clone() else {
        return not_here();
    };
    match providers.put_in_use(&input.id).await {
        Ok(account) => {
            let recorded = format!("{} is the {} in use.", account.label, account.kind.label());
            changed(&state, &subject.id, "providers.use", recorded, None).await
        }
        Err(error) => refused(&error),
    }
}

async fn disconnect(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ProviderAccountRef>, JsonRejection>,
) -> Response {
    let subject = match allowed(&state, &headers, Permission::ProvidersManage).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, "ProviderAccountRef"),
    };
    let Some(providers) = state.hub.providers.clone() else {
        return not_here();
    };
    match providers.disconnect(&input.id).await {
        Ok(account) => {
            let recorded = format!(
                "Disconnected {} ({}).",
                account.label, account.provider_name
            );
            changed(&state, &subject.id, "providers.disconnect", recorded, None).await
        }
        Err(error) => refused(&error),
    }
}
