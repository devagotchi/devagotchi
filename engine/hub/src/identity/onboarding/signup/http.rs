//! Sign-up's typed endpoints (ADR 0020, POA&M 87): every account on a hosted hub but the master,
//! with an invite code or by the sign-up rule, each field held to every account's rules.
//!
//! - [`IDENTITY_SIGN_UP_GET`]: the rule now, and the age and password it asks for.
//! - [`IDENTITY_INVITE_CHECK`]: what a code gives, before the form is sent.
//! - [`IDENTITY_SIGN_UP`]: the account, made and signed in.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::HeaderMap,
    response::Response,
    routing::post,
};
use devagotchi_contracts::{BridgeError, Endpoint, HttpMethod};

use super::super::http::{AI, answer, answer_setting, audited, invalid, own, refused};
use super::super::model::{
    AccountMade, InviteCheck, InviteCheckIn, SIGN_UP_PATH, SignUpAnswer, SignUpIn,
};
use super::super::service;
use crate::AppState;
use crate::identity::http::unavailable;

/// `identity_sign_up_get`.
pub const IDENTITY_SIGN_UP_GET: Endpoint = Endpoint {
    name: "identity_sign_up_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/sign-up",
    input: None,
    output: "SignUpAnswer",
    refusals: &["not_found", "not_from_this_hub"],
    ai: AI,
    gate: None,
};

/// `identity_invite_check`.
pub const IDENTITY_INVITE_CHECK: Endpoint = Endpoint {
    name: "identity_invite_check",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sign-up/invite",
    input: Some("InviteCheckIn"),
    output: "InviteCheck",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_sign_up`.
pub const IDENTITY_SIGN_UP: Endpoint = Endpoint {
    name: "identity_sign_up",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sign-up",
    input: Some("SignUpIn"),
    output: "AccountMade",
    refusals: &[
        "invalid_username",
        "username_reserved",
        "username_taken",
        "invalid_email",
        "email_taken",
        "invalid_name",
        "too_young",
        "password_short",
        "password_weak",
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "sign_up_closed",
        "invite_invalid",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// [`IDENTITY_SIGN_UP_GET`].
pub async fn identity_sign_up_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let hub = match own(&state, &headers, false, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let mode = crate::tenancy::access::Admission::of(&state.hub.config).as_str();
    answer(SignUpAnswer {
        mode: mode.to_string(),
        password_min: hub.accounts().password_min_length(),
        age: hub.accounts().age_for_plan(None),
        sign_in: "/auth/login".to_string(),
    })
}

/// [`IDENTITY_INVITE_CHECK`].
pub async fn identity_invite_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InviteCheckIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, SIGN_UP_PATH),
    };
    let accounts = hub.accounts();
    match crate::tenancy::invites::service::live(accounts, &input.code).await {
        Ok(Some(invite)) => {
            let site = accounts.site();
            let plan_name = invite.plan.as_ref().and_then(|id| {
                site.info
                    .plans
                    .iter()
                    .find(|plan| &plan.id == id)
                    .map(|plan| crate::site::Ctx::new(&site).plain(&plan.name))
            });
            answer(InviteCheck {
                live: true,
                plan_name,
                age: accounts.age_for_plan(invite.plan.as_deref()),
                cohort: (!invite.cohort.is_empty()).then(|| invite.cohort.clone()),
            })
        }
        Ok(None) => answer(InviteCheck {
            live: false,
            plan_name: None,
            age: accounts.age_for_plan(None),
            cohort: None,
        }),
        Err(error) => refused(&error, SIGN_UP_PATH),
    }
}

/// [`IDENTITY_SIGN_UP`].
pub async fn identity_sign_up(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<SignUpIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, SIGN_UP_PATH),
    };
    let next = crate::web::safe_return_to(input.return_to.as_deref().unwrap_or(crate::web::ROOT));
    let next = next.to_string();
    let person = service::person_of(input.person);
    let accounts = hub.accounts().clone();
    let invite = input.invite.clone();
    // A task of its own, so a dropped connection never leaves half an account; still the
    // request's, so its lines in the log keep its id.
    let done = tokio::spawn(crate::identity::accounts::sessions::carried(async move {
        let made = accounts.sign_up_person(&person, invite.as_deref()).await?;
        let waiting = accounts
            .account_access(&made.id)
            .await?
            .is_some_and(|access| access.waiting);
        Ok::<_, BridgeError>((made, waiting, person.username))
    }))
    .await;
    let (made, waiting, username) = match done {
        Ok(Ok(made)) => made,
        Ok(Err(error)) => return refused(&error, SIGN_UP_PATH),
        Err(_) => return unavailable(),
    };
    let via = if input.invite.is_some() {
        "invite"
    } else {
        "sign-up"
    };
    if let Err(refusal) = audited(&state, &made.id, via, "account.sign_up").await {
        return refusal;
    }
    hub.end_session(&headers).await;
    let cookies = match crate::identity::web::session::signed_in_as(&hub, &made).await {
        Ok(cookies) => cookies,
        Err(error) => return refused(&error, SIGN_UP_PATH),
    };
    answer_setting(
        AccountMade {
            username: username.trim().to_ascii_lowercase(),
            waiting,
            next,
        },
        &cookies,
    )
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            IDENTITY_SIGN_UP_GET.path,
            axum::routing::get(identity_sign_up_get).post(identity_sign_up),
        )
        .route(IDENTITY_INVITE_CHECK.path, post(identity_invite_check))
}
