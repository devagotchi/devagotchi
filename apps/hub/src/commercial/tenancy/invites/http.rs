//! Invites' typed endpoints (`.ai/engine/patterns/api.md`), listed with the operator's
//! (`tenancy::operator::http::ENDPOINTS`), one `tenancy` client: Cloud Admin › Sign-ups › Invites.
//! Each passes the one gate (`crate::identity::authz::http::allowed`): the list asks `customers:read`, a new
//! invite, its preview and a revoked one `invites:manage`. Each change is on the home tenant's
//! chain (`store.rs`). An invite to one person (POA&M 316) is emailed to them when the hub sends
//! mail, and otherwise its link and its whole message are answered to hand over. The friendly
//! address the invite form asks while staff type is `address::http`'s (POA&M 322).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{INVITES_PATH, InviteMade, InviteMake, InviteRevoke, InvitesAnswer};
use super::{service, store};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{allowed, can, refuse};
use crate::identity::authz::model::Permission;

pub(super) const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_invite",
    "invalid_address",
    "unknown_plan",
    "unknown_invite",
];

pub(super) const STAFF_ONLY: Ai = Ai::PersonOnly(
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

/// `tenancy_invite_preview`: what an invite would say to its person, before it is made.
pub const TENANCY_INVITE_PREVIEW: Endpoint = Endpoint {
    name: "tenancy_invite_preview",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/invites/preview",
    input: Some("InviteMake"),
    output: "InviteMessage",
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

pub(super) fn answer(body: impl serde::Serialize) -> Response {
    (
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        Json(body),
    )
        .into_response()
}

pub(super) fn refused(error: &BridgeError) -> Response {
    match error.code.as_str() {
        "invalid_invite" | "invalid_address" | "unknown_plan" | "invalid_request" => refuse(
            StatusCode::BAD_REQUEST,
            &error.code,
            &error.message,
            INVITES_PATH,
        ),
        _ => {
            tracing::error!(target: "hub", "invites: {}", error.message);
            crate::ui::web::routes::unavailable()
        }
    }
}

pub(super) fn invalid(rejection: JsonRejection) -> Response {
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
    let now = crate::engine::system::now_secs();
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
        let address =
            (invite.address.as_deref()).and_then(|label| accounts.invite_address_url(label));
        invites.push(service::row(
            &site,
            &invite,
            used,
            &names[&by],
            now,
            address,
        ));
    }
    Ok(InvitesAnswer {
        can_change: can(state, &me.id, Permission::InvitesManage),
        sign_up: crate::commercial::tenancy::access::Admission::of(&state.hub.config)
            .as_str()
            .to_string(),
        invites,
        plans: service::plans(&site),
        note: Some(site.info.early_access.invite.note.clone()),
        mail: Some(hub.mail().available()),
        address_suffix: accounts.address_suffix().map(str::to_string),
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
        return crate::ui::web::routes::unavailable();
    };
    // The link names the app on the name this request came on (ADR 0011).
    let base = state.hub.config.app_url();
    let mut made = match service::make(hub.accounts(), &input, &me.id, &base).await {
        Ok(made) => made,
        Err(error) => return refused(&error),
    };
    if let Err(error) = deliver(hub, &mut made, &me.id).await {
        return refused(&error);
    }
    made.invite.created_by = me.name.clone().unwrap_or(me.id);
    answer(made)
}

/// Send a new invite to its person: by email when the hub sends mail, else its link and message
/// stay in the answer for staff to hand over; how it went is kept (`store::sent`). A mail server's
/// refusal is said in the answer (`email_error`), and the invite is handed over by its link.
async fn deliver(
    hub: &crate::identity::web::passkeys::HubSignIn,
    made: &mut InviteMade,
    by: &str,
) -> Result<(), BridgeError> {
    let (Some(to), Some(message)) = (made.invite.email.clone(), made.message.clone()) else {
        return Ok(());
    };
    let mail = hub.mail();
    let via = if mail.available() {
        let sent = mail
            .send(
                crate::clients::notify::mail::model::Purpose::Invite,
                &to,
                &message.subject,
                &message.body,
            )
            .await;
        match sent {
            Ok(_) => "email",
            Err(error) => {
                tracing::warn!(target: "hub", "an invite was not emailed: {error}");
                made.email_error = Some(error.to_string());
                "link"
            }
        }
    } else {
        "link"
    };
    let now = crate::engine::system::now_secs();
    store::sent(hub.accounts().store(), &made.invite.id, via, by, now).await?;
    made.invite.sent_via = Some(via.to_string());
    made.invite.sent_at = Some(now);
    Ok(())
}

/// [`TENANCY_INVITE_PREVIEW`].
pub async fn tenancy_invite_preview(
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
        return crate::ui::web::routes::unavailable();
    };
    match service::preview(hub.accounts(), &input, &me.id).await {
        Ok(message) => answer(message),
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
        return crate::ui::web::routes::unavailable();
    };
    let now = crate::engine::system::now_secs();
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
        .route(TENANCY_INVITE_PREVIEW.path, post(tenancy_invite_preview))
        .merge(super::address::http::routes())
}
