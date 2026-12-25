//! The welcome page's typed endpoints (POA&M 325; `identity::accounts::welcome`), behind the app's
//! welcome page (`apps/web/src/routes/(access)/join/`), which a customer staff added opens from their welcome link:
//!
//! - [`IDENTITY_WELCOME_CHECK`]: what the link gives: their address and first name, what they
//!   receive (the plan, a grant, their friendly address), the team's note and their offers, and the
//!   shortest password. A link used, expired or unknown is refused `invalid_link`, which says
//!   nothing of any account.
//! - [`IDENTITY_WELCOME_SET`]: their first password, held to the rules every new password is; the
//!   link spent, the browser signed in, and `next` the page that asks the rest of what every
//!   account says (their username and age attestation).
//!
//! Each change is on the hub's audit chain; the link is never in an answer or a log.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::post,
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::super::http::{AI, answer, answer_setting, audited, invalid, own, refused};
use super::super::model::{JOIN_PATH, WelcomeCheck, WelcomeDone, WelcomeIn, WelcomeSet};
use crate::AppState;
use crate::commercial::tenancy::hosts::HostKind;
use crate::identity::accounts::Accounts;
use crate::identity::http::{refuse, unavailable};

/// `identity_welcome_check`.
pub const IDENTITY_WELCOME_CHECK: Endpoint = Endpoint {
    name: "identity_welcome_check",
    method: HttpMethod::Post,
    path: "/api/v1/identity/join",
    input: Some("WelcomeIn"),
    output: "WelcomeCheck",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "invalid_link",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_welcome_set`.
pub const IDENTITY_WELCOME_SET: Endpoint = Endpoint {
    name: "identity_welcome_set",
    method: HttpMethod::Post,
    path: "/api/v1/identity/join/password",
    input: Some("WelcomeSet"),
    output: "WelcomeDone",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "invalid_link",
        "password_short",
        "password_weak",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// A welcome link that no longer works, said the same whatever the reason.
fn spent() -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_link",
        "This welcome link was used, has expired, or your password is set already. Sign in, or \
ask for a password reset.",
        "/auth/login",
    )
}

/// The friendly address `tenant`'s space answers at, whole, when it holds one.
async fn friendly(
    accounts: &Accounts,
    tenant: &str,
) -> Result<Option<String>, devagotchi_contracts::BridgeError> {
    let hosts =
        crate::commercial::tenancy::hosts::store::hosts_of(accounts.store(), tenant).await?;
    Ok(hosts
        .into_iter()
        .find(|(_, kind)| *kind == HostKind::Username)
        .map(|(host, _)| {
            crate::commercial::tenancy::hosts::http::base_url(&host, &accounts.public_url)
        }))
}

/// [`IDENTITY_WELCOME_CHECK`].
pub async fn identity_welcome_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<WelcomeIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, JOIN_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, JOIN_PATH),
    };
    let accounts = hub.accounts();
    let welcome = match accounts.welcome(input.token.trim()).await {
        Ok(welcome) => welcome,
        Err(error) if error.code == "invalid_link" => return spent(),
        Err(error) => return refused(&error, JOIN_PATH),
    };
    let address = match friendly(accounts, &welcome.account.tenant).await {
        Ok(address) => address,
        Err(error) => return refused(&error, JOIN_PATH),
    };
    let site = accounts.site();
    let (plan_name, receives, note, offers) = match &welcome.invite {
        Some(invite) => {
            let says = crate::commercial::tenancy::invites::service::message(
                &site,
                invite,
                "",
                0,
                address.as_deref(),
            );
            let plan = crate::commercial::tenancy::invites::model::name_of_plan(
                &site,
                invite.plan.as_deref(),
            );
            (Some(plan), says.receives, says.note, says.offers)
        }
        None => (None, Vec::new(), String::new(), Vec::new()),
    };
    answer(WelcomeCheck {
        email: welcome.email,
        first_name: welcome.first_name,
        plan_name,
        receives,
        note,
        offers,
        address,
        password_min: accounts.password_min_length(),
    })
}

/// [`IDENTITY_WELCOME_SET`].
pub async fn identity_welcome_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<WelcomeSet>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, JOIN_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, JOIN_PATH),
    };
    let accounts = hub.accounts().clone();
    // A task of its own, so a dropped connection never leaves the link half spent.
    let done = tokio::spawn(async move {
        accounts
            .welcome_set(input.token.trim(), &input.password)
            .await
    })
    .await;
    let account = match done {
        Ok(Ok(account)) => account,
        Ok(Err(error)) if error.code == "invalid_link" => return spent(),
        Ok(Err(error)) => return refused(&error, JOIN_PATH),
        Err(_) => return unavailable(),
    };
    if let Err(refusal) = audited(&state, &account.id, "welcome", "account.welcomed").await {
        return refusal;
    }
    // Whoever this browser was signed in as, it goes on as the person the link was for.
    hub.end_session(&headers).await;
    let cookies = match crate::identity::web::session::signed_in_as(&hub, &account).await {
        Ok(cookies) => cookies,
        Err(error) => return refused(&error, JOIN_PATH),
    };
    answer_setting(
        WelcomeDone {
            next: crate::identity::model::WELCOME_PATH.to_string(),
        },
        &cookies,
    )
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(IDENTITY_WELCOME_CHECK.path, post(identity_welcome_check))
        .route(IDENTITY_WELCOME_SET.path, post(identity_welcome_set))
}
