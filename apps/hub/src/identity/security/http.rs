//! The Security page's typed endpoints (`.ai/engine/patterns/api.md`), listed in identity's
//! `ENDPOINTS` and mounted by identity's `routes()`:
//!
//! - [`IDENTITY_SECURITY_GET`]: where the person is signed in, and their password.
//! - [`IDENTITY_SESSION_END`]: end one of those sessions.
//! - [`IDENTITY_SESSIONS_END_OTHERS`]: end every one but this browser's.
//! - [`IDENTITY_PASSWORD_CHANGE`]: change the password, which ends every other session.
//!
//! Who is asking comes from the browser's session, never from the request; a change comes from
//! this hub's own page only. [`origin`] runs around every request, so a session opened during
//! one keeps where it came from.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Request, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{
    BrowserSession, PasswordChange, PasswordState, SECURITY_PATH, SecurityAnswer, SessionEnd,
    device_of,
};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::accounts::sessions::{FRESH_SECS, Origin, from_origin};
use crate::identity::http::{refuse, unavailable};
use crate::identity::web::passkeys::HubSignIn;
use crate::ui::web::routes::{Who, who};

const AI: Ai = Ai::PersonOnly("where a person is signed in, and their password, are theirs alone");

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "issuer_unavailable",
];

/// `identity_security_get`.
pub const IDENTITY_SECURITY_GET: Endpoint = Endpoint {
    name: "identity_security_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/security",
    input: None,
    output: "SecurityAnswer",
    refusals: REFUSALS,
    ai: AI,
    gate: None,
};

/// `identity_session_end`.
pub const IDENTITY_SESSION_END: Endpoint = Endpoint {
    name: "identity_session_end",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sessions/end",
    input: Some("SessionEnd"),
    output: "SecurityAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
        "invalid_request",
        "session_not_found",
    ],
    ai: AI,
    gate: None,
};

/// `identity_sessions_end_others`.
pub const IDENTITY_SESSIONS_END_OTHERS: Endpoint = Endpoint {
    name: "identity_sessions_end_others",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sessions/end-others",
    input: None,
    output: "SecurityAnswer",
    refusals: REFUSALS,
    ai: AI,
    gate: None,
};

/// `identity_password_change`.
pub const IDENTITY_PASSWORD_CHANGE: Endpoint = Endpoint {
    name: "identity_password_change",
    method: HttpMethod::Post,
    path: "/api/v1/identity/password",
    input: Some("PasswordChange"),
    output: "SecurityAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
        "invalid_request",
        "reauth_required",
        "password_wrong",
        "password_short",
        "invalid_email",
        "email_taken",
    ],
    ai: AI,
    gate: None,
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(IDENTITY_SECURITY_GET.path, get(identity_security_get))
        .route(IDENTITY_SESSION_END.path, post(identity_session_end))
        .route(
            IDENTITY_SESSIONS_END_OTHERS.path,
            post(identity_sessions_end_others),
        )
        .route(
            IDENTITY_PASSWORD_CHANGE.path,
            post(identity_password_change),
        )
}

/// Around every request: where it came from (its `User-Agent`, and its address through
/// `tenancy.trusted_proxies`), for a session opened while serving it.
pub(crate) async fn origin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let user_agent = request
        .headers()
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(|agent| agent.chars().take(400).collect());
    let address = crate::commercial::tenancy::web::hosted::client_address(
        &state,
        request.extensions(),
        request.headers(),
    );
    // The name it came on (ADR 0011): its URI's authority (HTTP/2), else its `Host`, else the
    // public URL's host (a request that names none, as the tests send them).
    let name = request
        .uri()
        .authority()
        .map(|authority| authority.as_str().to_string())
        .or_else(|| {
            request
                .headers()
                .get(header::HOST)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })
        .and_then(|raw| crate::commercial::tenancy::hosts::model::normalize(&raw))
        .or_else(|| crate::engine::config::url_host(&state.hub.config.public_url));
    let origin = Origin {
        user_agent,
        address: Some(address.to_string()),
        name,
    };
    from_origin(origin, next.run(request)).await
}

/// The signed-in person, the hub's sign-in and this browser's session token, or the refusal.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
) -> Result<(Arc<HubSignIn>, Subject, String), Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    let foreign = site.is_some_and(|site| site != "same-origin")
        || changing && !crate::ui::web::from_this_hub(headers, &state.hub.config);
    if foreign {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read or change where you are signed in.",
            SECURITY_PATH,
        ));
    }
    let Some(hub) = state.passkeys.clone() else {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no accounts of its own.",
            "/",
        ));
    };
    let signed_out = || {
        refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see where you are signed in.",
            &format!("/auth/login?return_to={SECURITY_PATH}"),
        )
    };
    let Some(token) = crate::ui::web::cookie_value(headers, hub.session_cookie()) else {
        return Err(signed_out());
    };
    match who(state, headers).await {
        Who::Person(subject) => Ok((hub, subject, token)),
        Who::SignedOut => Err(signed_out()),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no browser sign-in.",
            "/",
        )),
        Who::Unavailable => Err(unavailable()),
    }
}

fn store_failed(error: &BridgeError) -> Response {
    tracing::error!(target: "hub", "security: {}", error.message);
    unavailable()
}

/// The page as `subject` reads it from the browser holding `token`, with `notice`.
async fn shown(
    hub: &HubSignIn,
    subject: &Subject,
    token: &str,
    notice: Option<String>,
) -> Response {
    let accounts = hub.accounts();
    let (sessions, profile) = match (
        accounts.sessions_of(&subject.id, Some(token)).await,
        accounts.profile(&subject.id).await,
    ) {
        (Ok(sessions), Ok(profile)) => (sessions, profile),
        (Err(error), _) | (_, Err(error)) => return store_failed(&error),
    };
    // The product's own app names it in its `User-Agent`: the site's name, never the code's.
    let product = hub.site().name().to_string();
    let now = crate::engine::system::now_secs();
    let fresh = sessions
        .iter()
        .find(|session| session.current)
        .is_some_and(|session| now.saturating_sub(session.created_at) <= FRESH_SECS);
    let email = profile.and_then(|profile| profile.sign_in_email);
    let answer = SecurityAnswer {
        sessions: sessions
            .into_iter()
            .map(|session| {
                let (device, kind) = device_of(session.user_agent.as_deref(), &product);
                BrowserSession {
                    id: session.id,
                    device,
                    kind: kind.to_string(),
                    address: session.address,
                    signed_in_at: session.created_at,
                    last_active: session.last_seen,
                    current: session.current,
                }
            })
            .collect(),
        password: PasswordState {
            set: email.is_some(),
            needs_current: email.is_some() && !fresh,
            email,
            min_length: accounts.password_min_length(),
        },
        notice,
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
}

/// [`IDENTITY_SECURITY_GET`].
pub async fn identity_security_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match person(&state, &headers, false).await {
        Ok((hub, subject, token)) => shown(&hub, &subject, &token, None).await,
        Err(refusal) => refusal,
    }
}

/// [`IDENTITY_SESSION_END`]. Ending this browser's own session signs it out.
pub async fn identity_session_end(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<SessionEnd>, JsonRejection>,
) -> Response {
    let (hub, subject, token) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Ok(Json(end)) = body else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Say which session to end.",
            SECURITY_PATH,
        );
    };
    match hub
        .accounts()
        .end_session_of(&subject.id, end.id.trim())
        .await
    {
        Ok(true) => {
            let notice = Some("Signed out there.".to_string());
            shown(&hub, &subject, &token, notice).await
        }
        Ok(false) => refuse(
            StatusCode::NOT_FOUND,
            "session_not_found",
            "That session has already ended.",
            SECURITY_PATH,
        ),
        Err(error) => store_failed(&error),
    }
}

/// [`IDENTITY_SESSIONS_END_OTHERS`].
pub async fn identity_sessions_end_others(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let (hub, subject, token) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    match hub
        .accounts()
        .end_sessions_but(&subject.id, Some(&token))
        .await
    {
        Ok(ended) => {
            let notice = Some(match ended {
                0 => "You were signed in nowhere else.".to_string(),
                1 => "Signed out of 1 other session.".to_string(),
                n => format!("Signed out of {n} other sessions."),
            });
            shown(&hub, &subject, &token, notice).await
        }
        Err(error) => store_failed(&error),
    }
}

/// [`IDENTITY_PASSWORD_CHANGE`]: every other session ends with it.
pub async fn identity_password_change(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<PasswordChange>, JsonRejection>,
) -> Response {
    let (hub, subject, token) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Ok(Json(change)) = body else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Say the email and the new password.",
            SECURITY_PATH,
        );
    };
    let changed = hub
        .accounts()
        .change_password(
            &subject.id,
            &change.email,
            &change.password,
            change.current.as_deref(),
            &token,
        )
        .await;
    match changed {
        Ok(()) => {
            let notice = Some(
                "Password changed. Every other place you were signed in is signed out.".to_string(),
            );
            shown(&hub, &subject, &token, notice).await
        }
        Err(error) => {
            let status = match error.code.as_str() {
                "password_wrong" | "reauth_required" => StatusCode::FORBIDDEN,
                "password_short" | "invalid_email" | "email_taken" => StatusCode::BAD_REQUEST,
                "sign_in_required" => StatusCode::UNAUTHORIZED,
                _ => return store_failed(&error),
            };
            let message = match error.code.as_str() {
                "password_wrong" => "Your current password is wrong.".to_string(),
                "reauth_required" => "Enter your current password to change it.".to_string(),
                _ => capitalised(&error.message),
            };
            refuse(status, &error.code, &message, SECURITY_PATH)
        }
    }
}

/// `message` as a sentence: its first letter capital, a full stop at the end.
fn capitalised(message: &str) -> String {
    let mut chars = message.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string());
    let mut said = first.unwrap_or_default() + chars.as_str();
    if !said.ends_with('.') {
        said.push('.');
    }
    said
}
