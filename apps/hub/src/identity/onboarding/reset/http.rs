//! Password reset by email's typed endpoints (ADR 0020; `identity::accounts::reset`), behind the
//! app's reset page (`apps/web/src/routes/(access)/reset/`):
//!
//! - [`IDENTITY_PASSWORD_RESET_GET`]: whether this hub can send the link (it has a mail server, from
//!   the email provider in use or its configuration), and the shortest password it takes.
//! - [`IDENTITY_PASSWORD_RESET_ASK`]: mail a link to the account an address or username reaches.
//!   The answer is the same whether or not it reaches one, so nobody learns who has an account.
//! - [`IDENTITY_PASSWORD_RESET`]: spend the link, with the new password; every session ends.
//!
//! Each step is on the hub's audit chain; the link is never in an answer or a log.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{get, post},
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::super::http::{AI, answer, audited, invalid, own, refused};
use super::super::model::{RESET_PATH, ResetAnswer, ResetAsk, ResetAsked, ResetDone, ResetSet};
use crate::AppState;
use crate::identity::http::{refuse, unavailable};

/// The most reset links one account is sent in an hour.
const PER_HOUR: usize = 5;

/// `identity_password_reset_get`.
pub const IDENTITY_PASSWORD_RESET_GET: Endpoint = Endpoint {
    name: "identity_password_reset_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/password-reset",
    input: None,
    output: "ResetAnswer",
    refusals: &["not_found", "not_from_this_hub"],
    ai: AI,
    gate: None,
};

/// `identity_password_reset_ask`.
pub const IDENTITY_PASSWORD_RESET_ASK: Endpoint = Endpoint {
    name: "identity_password_reset_ask",
    method: HttpMethod::Post,
    path: "/api/v1/identity/password-reset/ask",
    input: Some("ResetAsk"),
    output: "ResetAsked",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "no_mail",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_password_reset`.
pub const IDENTITY_PASSWORD_RESET: Endpoint = Endpoint {
    name: "identity_password_reset",
    method: HttpMethod::Post,
    path: "/api/v1/identity/password-reset",
    input: Some("ResetSet"),
    output: "ResetDone",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "invalid_link",
        "builtin_reset",
        "password_short",
        "password_weak",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// [`IDENTITY_PASSWORD_RESET_GET`].
pub async fn identity_password_reset_get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let hub = match own(&state, &headers, false, RESET_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    answer(ResetAnswer {
        mail: hub.mail().available(),
        password_min: hub.accounts().password_min_length(),
        sign_in: "/auth/login".to_string(),
    })
}

/// [`IDENTITY_PASSWORD_RESET_ASK`].
pub async fn identity_password_reset_ask(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ResetAsk>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, RESET_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, RESET_PATH),
    };
    let mail = hub.mail().clone();
    if !mail.available() {
        return refuse(
            StatusCode::CONFLICT,
            "no_mail",
            "This hub cannot send email yet, so it cannot mail a reset link. Ask whoever runs it.",
            "/auth/login",
        );
    }
    let accounts = hub.accounts();
    let target = match accounts.reset_target(&input.login).await {
        Ok(target) => target,
        Err(error) => return refused(&error, RESET_PATH),
    };
    // The same answer whoever asks: a link goes only to an address that has an account.
    let asked = ResetAsked {
        sent: true,
        minutes: (crate::identity::accounts::reset::RESET_TTL_SECS / 60) as u32,
    };
    let Some(target) = target else {
        return answer(asked);
    };
    match accounts.resets_in_the_last_hour(&target.account).await {
        Ok(n) if n >= PER_HOUR => return answer(asked),
        Ok(_) => {}
        Err(error) => return refused(&error, RESET_PATH),
    }
    let token = match accounts.issue_reset(&target).await {
        Ok(token) => token,
        Err(error) => return refused(&error, RESET_PATH),
    };
    let site = hub.site();
    let product = site.name();
    // The page on the name this request came on (ADR 0011); the token after `#` reaches no log.
    let link = format!("{}{RESET_PATH}#{token}", state.hub.config.app_url());
    let body = format!(
        "Someone asked to reset the password of your {product} account.\n\n\
Open this link within {minutes} minutes to choose a new one. It works once:\n\n{link}\n\n\
Choosing a new password signs you out everywhere you are signed in. If you did not ask, do \
nothing: your password stays as it is.\n",
        minutes = asked.minutes,
    );
    let subject = format!("Reset your {product} password");
    let to = target.email.clone();
    // Sent in the background, so an address with an account answers as fast as one without.
    tokio::spawn(async move {
        if let Err(error) = mail
            .send(
                crate::clients::notify::mail::model::Purpose::PasswordReset,
                &to,
                &subject,
                &body,
            )
            .await
        {
            tracing::warn!(target: "hub", "a password reset email was not sent: {error}");
        }
    });
    if let Err(refusal) = audited(
        &state,
        &target.account,
        "email",
        "account.password_reset_asked",
    )
    .await
    {
        return refusal;
    }
    answer(asked)
}

/// [`IDENTITY_PASSWORD_RESET`].
pub async fn identity_password_reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ResetSet>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, RESET_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, RESET_PATH),
    };
    let accounts = hub.accounts().clone();
    let done = tokio::spawn(async move {
        accounts
            .reset_password(&input.token, None, &input.password)
            .await
    })
    .await;
    let account = match done {
        Ok(Ok(account)) => account,
        Ok(Err(error)) if error.code == "invalid_link" => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_link",
                "This reset link was used, has expired, or a newer one was sent. Ask for a new one.",
                RESET_PATH,
            );
        }
        Ok(Err(error)) if error.code == "builtin_reset" => {
            return refuse(
                StatusCode::FORBIDDEN,
                "builtin_reset",
                &error.message,
                "/auth/login",
            );
        }
        Ok(Err(error)) => return refused(&error, RESET_PATH),
        Err(_) => return unavailable(),
    };
    if let Err(refusal) = audited(&state, &account.id, "email", "account.password_reset").await {
        return refusal;
    }
    answer(ResetDone {
        next: "/auth/login".to_string(),
    })
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            IDENTITY_PASSWORD_RESET_GET.path,
            get(identity_password_reset_get).post(identity_password_reset),
        )
        .route(
            IDENTITY_PASSWORD_RESET_ASK.path,
            post(identity_password_reset_ask),
        )
}
