//! Invites' typed endpoints (`.ai/engine/patterns/api.md`), listed with the operator's
//! (`tenancy::operator::http::ENDPOINTS`), one `tenancy` client: Cloud Admin › Sign-ups › Invites.
//! Each passes the one gate (`crate::authz::http::allowed`): the list asks `customers:read`, a new
//! invite and a revoked one `invites:manage`. Each change is on the home tenant's chain
//! (`store.rs`).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{INVITES_PATH, InviteMake, InviteRevoke, InvitesAnswer};
use super::{service, store};
use crate::AppState;
use crate::authz::http::{allowed, can, refuse};
use crate::authz::model::Permission;
use crate::identity::Subject;

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_invite",
    "unknown_plan",
    "unknown_invite",
];

const STAFF_ONLY: Ai = Ai::PersonOnly(
    "the hub's staff: who may sign up while sign-ups are closed is a person's to decide, in Cloud Admin",
);

/// `tenancy_invites_list`: every invite, who used each, the plans one may give and the sign-up
/// rule now.
pub const TENANCY_INVITES_LIST: Endpoint = Endpoint {
    name: "tenancy_invites_list",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/invites",
    input: None,
    output: "InvitesAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_invite_make`: a new invite, single or multi use, live for some days, giving a plan or
/// an early-adopter grant; its code shown this once.
pub const TENANCY_INVITE_MAKE: Endpoint = Endpoint {
    name: "tenancy_invite_make",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/invites",
    input: Some("InviteMake"),
    output: "InviteMade",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_invite_revoke`: end an invite now; nobody signs up with it again.
pub const TENANCY_INVITE_REVOKE: Endpoint = Endpoint {
    name: "tenancy_invite_revoke",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/invites/revoke",
    input: Some("InviteRevoke"),
    output: "InvitesAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

fn answer(body: impl serde::Serialize) -> Response {
    (
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        Json(body),
    )
        .into_response()
}

fn refused(error: &BridgeError) -> Response {
    match error.code.as_str() {
        "invalid_invite" | "unknown_plan" | "invalid_request" => refuse(
            StatusCode::BAD_REQUEST,
            &error.code,
            &error.message,
            INVITES_PATH,
        ),
        _ => {
            tracing::error!(target: "hub", "invites: {}", error.message);
            crate::web::routes::unavailable()
        }
    }
}

fn invalid(rejection: JsonRejection) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        INVITES_PATH,
    )
}

/// Every invite as `me` sees them.
async fn list_for(state: &AppState, me: &Subject) -> Result<InvitesAnswer, BridgeError> {
    let hub = state
        .passkeys
        .as_ref()
        .ok_or_else(|| BridgeError::new("unavailable", "this hub has no accounts"))?;
    let accounts = hub.accounts();
    let site = accounts.site();
    let now = crate::machines::now_secs();
    let mut names = std::collections::BTreeMap::new();
    let mut invites = Vec::new();
    for (invite, used) in store::list(accounts.store()).await? {
        let by = invite.created_by.clone();
        if !names.contains_key(&by) {
            let name = match accounts.get(&by).await? {
                Some(account) if !account.name.is_empty() => account.name,
                _ => by.clone(),
            };
            names.insert(by.clone(), name);
        }
        invites.push(service::row(&site, &invite, used, &names[&by], now));
    }
    Ok(InvitesAnswer {
        can_change: can(state, &me.id, Permission::InvitesManage),
        sign_up: crate::tenancy::access::Admission::of(&state.hub.config)
            .as_str()
            .to_string(),
        invites,
        plans: service::plans(&site),
    })
}

/// [`TENANCY_INVITES_LIST`].
pub async fn tenancy_invites_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match allowed(&state, &headers, Permission::CustomersRead).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    match list_for(&state, &me).await {
        Ok(view) => answer(view),
        Err(error) => refused(&error),
    }
}

/// [`TENANCY_INVITE_MAKE`].
pub async fn tenancy_invite_make(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InviteMake>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::InvitesManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    let Some(hub) = &state.passkeys else {
        return crate::web::routes::unavailable();
    };
    // The link names the app on the name this request came on (ADR 0011).
    let base = state.hub.config.app_url();
    match service::make(hub.accounts(), &input, &me.id, &base).await {
        Ok(mut made) => {
            made.invite.created_by = me.name.clone().unwrap_or(me.id);
            answer(made)
        }
        Err(error) => refused(&error),
    }
}

/// [`TENANCY_INVITE_REVOKE`].
pub async fn tenancy_invite_revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InviteRevoke>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::InvitesManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    let Some(hub) = &state.passkeys else {
        return crate::web::routes::unavailable();
    };
    let now = crate::machines::now_secs();
    match store::revoke(hub.accounts().store(), &input.id, &me.id, now).await {
        Ok(true) => match list_for(&state, &me).await {
            Ok(view) => answer(view),
            Err(error) => refused(&error),
        },
        Ok(false) => refuse(
            StatusCode::BAD_REQUEST,
            "unknown_invite",
            "No live invite has that id: it may be revoked already.",
            INVITES_PATH,
        ),
        Err(error) => refused(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            TENANCY_INVITES_LIST.path,
            get(tenancy_invites_list).post(tenancy_invite_make),
        )
        .route(TENANCY_INVITE_REVOKE.path, post(tenancy_invite_revoke))
}
