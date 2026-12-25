//! Signing in on a space's own domain: the hand-off. Every way of signing in lives on the hub's
//! own sign-in address (its passkeys belong to the service's relying party, and each provider
//! knows only that address to come back to), so a browser on the space's domain is sent there
//! and comes back with a one-time code, bound to the space, the domain and the browser that left
//! (`store::mint`, `store::redeem`). The session it opens is good on that domain only
//! (`tenancy::hosts::http::session_fits`).
//!
//! 1. On the domain, `/` or `/auth/login` signed out (or `/auth/handoff/start`): a cookie with a
//!    random value is set there, and the browser goes to the hub's `/auth/handoff` with the
//!    domain and the value's hash.
//! 2. On the hub's sign-in address, `/auth/handoff`: signed in there (or after signing in), as an
//!    account of the space that holds the domain, a code is made, and the browser goes back to
//!    the domain's `/auth/handoff/finish`.
//! 3. On the domain, `/auth/handoff/finish`: the code is spent with the cookie's value, and the
//!    domain's own session cookie is set.

pub mod tls;

use axum::{
    extract::{Query, Request, State},
    http::{HeaderMap, Method, StatusCode},
    middleware::Next,
    response::Response,
    routing::get,
};
use serde::Deserialize;

use super::store;
use crate::{
    AppState,
    commercial::tenancy::hosts::{TenantHost, http::base_url, model::normalize},
    identity::accounts::{hash, sessions::SESSION_MAX_SECS},
    ui::web::{
        cookie_value, encode, pages,
        routes::{Who, see_other, unavailable, who},
        safe_return_to,
    },
};

/// Where a space's domain starts a sign-in.
pub const START: &str = "/auth/handoff/start";
/// Where the hub's sign-in address makes the code.
pub const MINT: &str = "/auth/handoff";
/// Where a space's domain spends it.
pub const FINISH: &str = "/auth/handoff/finish";

/// The browser's half of the hand-off, on the space's domain.
fn cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Host-dg_handoff"
    } else {
        "dg_handoff"
    }
}

fn cookie(secure: bool, name: &str, value: &str, max_age: u64) -> String {
    let flag = if secure { "; Secure" } else { "" };
    format!("{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{flag}")
}

#[derive(Deserialize)]
pub struct Back {
    #[serde(default)]
    return_to: Option<String>,
}

/// Every request on a space's own domain passes here (inside the host layer): its sign-in is
/// handed off to the hub's sign-in address and back. Any other host goes on as before.
pub async fn on_custom_host(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let Some(here) = (request.extensions().get::<TenantHost>())
        .filter(|host| host.custom)
        .cloned()
    else {
        return next.run(request).await;
    };
    let Some(sign_in) = state.passkeys.clone() else {
        return next.run(request).await;
    };
    let path = request.uri().path().to_string();
    let starts = matches!(path.as_str(), "/" | "/auth/login" | START);
    if request.method() != Method::GET || !(starts || path == FINISH) {
        return next.run(request).await;
    }
    let query = request.uri().query().unwrap_or_default().to_string();
    let return_to = Query::<Back>::try_from_uri(request.uri())
        .ok()
        .and_then(|Query(back)| back.return_to)
        .unwrap_or_else(|| "/".to_string());
    if path == FINISH {
        return finish(&state, &here, request.headers(), &query, &return_to).await;
    }
    if sign_in.signed_in(request.headers()).await {
        return match path.as_str() {
            "/" => next.run(request).await,
            _ => see_other(safe_return_to(&return_to), &[]),
        };
    }
    start(&state, &here, safe_return_to(&return_to))
}

/// Step 1: the cookie, and on to the hub's sign-in address.
fn start(state: &AppState, here: &TenantHost, return_to: &str) -> Response {
    let config = &state.hub.config;
    let secure = config.public_url.starts_with("https://");
    let value = hex::encode(crate::engine::system::random::<32>());
    let to = format!(
        "{}{MINT}?host={}&state={}&return_to={}",
        config.auth_url(),
        encode(&here.host),
        hash(&value),
        encode(return_to)
    );
    let set = cookie(secure, cookie_name(secure), &value, 600);
    see_other(&to, &[set])
}

#[derive(Deserialize)]
pub struct MintQuery {
    host: String,
    state: String,
    #[serde(default)]
    return_to: Option<String>,
}

fn refused_page(status: StatusCode, title: &str, text: &str) -> Response {
    pages::message(status, title, text, None)
}

/// Step 2, on the hub's sign-in address: signed in as an account of the space that holds
/// `host`, a code for it, and back to the domain.
pub async fn mint(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<MintQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let Ok(Query(query)) = query else {
        return refused_page(
            StatusCode::BAD_REQUEST,
            "Sign-in did not start",
            "Open your space's address again to sign in.",
        );
    };
    let Some(sign_in) = state.passkeys.clone() else {
        return refused_page(
            StatusCode::NOT_FOUND,
            "No sign-in here",
            "This hub has no sign-in of its own.",
        );
    };
    let store = sign_in.accounts().store().clone();
    let suffixes = &state.hub.config.tenancy.domains;
    let host = normalize(&query.host).unwrap_or_default();
    let custom = !suffixes
        .iter()
        .any(|suffix| super::model::within(&host, suffix));
    let tenant = match crate::commercial::tenancy::hosts::store::live_tenant_of(&store, &host).await
    {
        Ok(Some(tenant)) if custom => tenant,
        Ok(_) => {
            return refused_page(
                StatusCode::NOT_FOUND,
                "No space at this address",
                "That address is not a space's here.",
            );
        }
        Err(_) => return unavailable(),
    };
    let fine = query.state.len() == 64 && query.state.bytes().all(|b| b.is_ascii_hexdigit());
    if !fine {
        return refused_page(
            StatusCode::BAD_REQUEST,
            "Sign-in did not start",
            "Open your space's address again to sign in.",
        );
    }
    let return_to = safe_return_to(query.return_to.as_deref().unwrap_or("/")).to_string();
    let subject = match who(&state, &headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => {
            let back = format!(
                "{MINT}?host={}&state={}&return_to={}",
                encode(&host),
                query.state,
                encode(&return_to)
            );
            return see_other(&format!("/auth/login?return_to={}", encode(&back)), &[]);
        }
        Who::Unavailable => return unavailable(),
        Who::NotSetUp => {
            return refused_page(
                StatusCode::NOT_FOUND,
                "No sign-in here",
                "This hub has no sign-in of its own.",
            );
        }
    };
    if subject.tenant.as_deref() != Some(tenant.as_str()) {
        return refused_page(
            StatusCode::FORBIDDEN,
            "This address is another space's",
            "You are signed in with an account of another space. Sign out, then sign in with an account of the space this address belongs to.",
        );
    }
    let now = crate::engine::system::now_secs();
    match store::mint(&store, &tenant, &host, &subject.id, &query.state, now).await {
        Ok(code) => {
            let base = base_url(&host, &state.hub.config.public_url);
            let to = format!(
                "{base}{FINISH}?code={code}&return_to={}",
                encode(&return_to)
            );
            see_other(&to, &[])
        }
        Err(error) => {
            tracing::error!(target: "hub", "hand-off: {}", error.message);
            unavailable()
        }
    }
}

/// Step 3, on the domain: the code spent with this browser's cookie, and its session set.
async fn finish(
    state: &AppState,
    here: &TenantHost,
    headers: &HeaderMap,
    query: &str,
    return_to: &str,
) -> Response {
    let Some(sign_in) = state.passkeys.clone() else {
        return unavailable();
    };
    let secure = sign_in.secure();
    let code = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("code="))
        .unwrap_or_default();
    let value = cookie_value(headers, cookie_name(secure)).unwrap_or_default();
    let stale = || {
        refused_page(
            StatusCode::BAD_REQUEST,
            "This sign-in expired",
            "It took too long, was already used, or was started in another browser. Open the address again to sign in.",
        )
    };
    if code.is_empty() || value.is_empty() {
        return stale();
    }
    let store = sign_in.accounts().store();
    let now = crate::engine::system::now_secs();
    match store::redeem(store, &here.tenant, &here.host, code, &hash(&value), now).await {
        Ok(Some(token)) => {
            let session = cookie(secure, sign_in.session_cookie(), &token, SESSION_MAX_SECS);
            let spent = cookie(secure, cookie_name(secure), "", 0);
            see_other(safe_return_to(return_to), &[session, spent])
        }
        Ok(None) => stale(),
        Err(error) => {
            tracing::error!(target: "hub", "hand-off: {}", error.message);
            unavailable()
        }
    }
}

pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new().route(MINT, get(mint))
}
