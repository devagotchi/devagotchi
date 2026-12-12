//! The sign-in hand-off's two pages (C14, `identity::accounts::handoff`):
//!
//! - `GET /auth/handoff?host=…&return_to=…`, on the hub's own address: signs the person in
//!   there if they are not (passkeys live on this address), then sends them to `host` with a
//!   one-time code, when `host` is their own hub's. A tenant's host sends sign-in here
//!   (`tenancy::hosts::http`).
//! - `GET /auth/handoff/return?code=…`, on the tenant's host: spends the code for a session of
//!   that host's own (a host-only cookie) and lands on the page the person asked for.

use axum::{
    Extension,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use crate::{
    AppState,
    identity::accounts::sessions::SESSION_MAX_SECS,
    tenancy::hosts::{TenantHost, http::base_url, model::normalize},
    web::{
        pages,
        routes::{see_other, unavailable},
        safe_return_to,
    },
};

#[derive(Deserialize)]
pub struct Start {
    host: String,
    #[serde(default)]
    return_to: Option<String>,
}

pub async fn start(
    State(state): State<AppState>,
    headers: HeaderMap,
    on: Option<Extension<TenantHost>>,
    Query(start): Query<Start>,
) -> Response {
    // Only the hub's own address hands off.
    let (Some(hub), None) = (&state.passkeys, on) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(host) = normalize(&start.host) else {
        return pages::message(
            StatusCode::BAD_REQUEST,
            "No such address",
            "That is not an address a hub has.",
            Some(("/account/address", "Your hub's address")),
        );
    };
    let return_to = safe_return_to(start.return_to.as_deref().unwrap_or("/app"));
    let subject = match hub.who(&headers).await {
        Ok(Some(subject)) => subject,
        Ok(None) => {
            let here = form_urlencoded::Serializer::new(String::new())
                .append_pair("host", &host)
                .append_pair("return_to", return_to)
                .finish();
            let back = form_urlencoded::Serializer::new(String::new())
                .append_pair("return_to", &format!("/auth/handoff?{here}"))
                .finish();
            return see_other(&format!("/auth/login?{back}"), &[]);
        }
        Err(()) => return unavailable(),
    };
    match hub.accounts().hand_off(&subject.id, &host, return_to).await {
        Ok(code) => {
            let base = base_url(&host, &state.hub.config.public_url);
            see_other(&format!("{base}/auth/handoff/return?code={code}"), &[])
        }
        Err(refused) if refused.code == "not_your_hub" => pages::message(
            StatusCode::FORBIDDEN,
            "Not your hub's address",
            &refused.message,
            Some(("/account/address", "Your hub's address")),
        ),
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            unavailable()
        }
    }
}

#[derive(Deserialize)]
pub struct Finish {
    code: String,
}

pub async fn finish(
    State(state): State<AppState>,
    on: Option<Extension<TenantHost>>,
    Query(finish): Query<Finish>,
) -> Response {
    // Only a tenant's host spends a hand-off.
    let (Some(hub), Some(Extension(on))) = (&state.passkeys, on) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match hub.accounts().take_handoff(&finish.code, &on.host).await {
        Ok(Some((token, return_to))) => see_other(
            safe_return_to(&return_to),
            &[hub.cookie(hub.session_cookie(), &token, SESSION_MAX_SECS)],
        ),
        Ok(None) => pages::message(
            StatusCode::BAD_REQUEST,
            "This sign-in has ended",
            "It was used already, or it waited too long. Sign in again.",
            Some(("/auth/login", "Sign in")),
        ),
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            unavailable()
        }
    }
}
