//! The shell of the hub's pages in a browser: the router that merges each domain's pages
//! (`routes.rs`; every domain keeps its own in its `web/`, such as `crate::identity::web`),
//! the typed endpoints of the domains without pages (`http.rs`),
//! the page kit (`pages`), the phone app's frame and home (`app/`), the shared scripts and
//! styles (`assets/`, `style/`, `hub.css`), the bar every page wears and the checks every
//! page shares (`from_this_hub`, `safe_return_to`).
//!
//! People sign in, and see who they are signed in as and the machines they can reach, each
//! online or offline. A hub in `auth.mode hub` signs people in itself with passkeys
//! (`crate::identity::web::passkeys`); in `auth.mode nomen` with a `web` section, through
//! Nomen as below (`crate::identity::web::nomen`).
//!
//! Nomen sign-in is the OAuth 2.0 authorization code flow with PKCE (RFC 7636) against Nomen, as
//! a public client: no secret ships with the hub for it. The access token Nomen returns is
//! checked by the same introspection as every bearer token (accepted clients, audience,
//! exact account ID), so a browser session is never weaker than an MCP call.
//!
//! - The browser holds only a random session id; the hub keeps that id's SHA-256 and,
//!   sealed on disk, Nomen's tokens (`crate::identity::web::sessions`), so a restart signs nobody out.
//! - The hub asks for `offline_access`. With a refresh token from Nomen, the session lasts
//!   up to 90 days and ends after 30 days unused. The hub renews the access token through
//!   Nomen as it runs out, one refresh at a time, keeping the rotated refresh token.
//!   Nomen refusing a refresh ends the session. Without a refresh token, a session never
//!   outlives its access token or [`crate::identity::web::nomen::NO_REFRESH_MAX`].
//! - Every page re-checks the access token (Nomen's answer is reused for up to a minute),
//!   so an account disabled in Nomen loses its page within a minute.
//! - Signing out removes the session and revokes its refresh token at Nomen.
//! - `state` is bound to the browser with a short-lived cookie (login CSRF), is single-use,
//!   and the page to return to is kept on the hub, only ever a path on this hub.
//! - Cookies carry the `__Host-` prefix, `Secure`, `HttpOnly` and `SameSite=Lax`
//!   (plain names without `Secure` only when the hub runs on loopback http, for tests).
//! - Redirects are not followed when talking to Nomen.

pub(crate) mod app;
pub(crate) mod http;
pub(crate) mod pages;
pub(crate) mod routes;
pub(crate) mod style;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod ui_build;

use axum::http::{HeaderMap, header};

/// Unix seconds as `YYYY-MM-DD HH:MM UTC`, as the hub's pages and log show times.
pub(crate) fn utc(secs: u64) -> String {
    pages::utc(secs)
}

pub use routes::router;

/// The person signed in on this browser, for routes outside the web pages (`orgs::api`).
pub(crate) async fn session_subject(
    state: &crate::AppState,
    headers: &axum::http::HeaderMap,
) -> Option<crate::identity::Subject> {
    match routes::who(state, headers).await {
        routes::Who::Person(subject) => Some(subject),
        _ => None,
    }
}

/// The origins of the hub's own pages for the request being served, as a browser writes an
/// origin (ADR 0011): the name the request came on, when it is one of the service's own or a
/// tenant's, and the public URL's (a request that names no host, as the tests send them). A page
/// changes things on its own name only: a page on another name is another origin.
pub(crate) fn page_origins(config: &crate::engine::config::HubConfig) -> Vec<String> {
    let mut origins: Vec<String> = crate::identity::web::passkeys::origin_of(&config.public_url)
        .into_iter()
        .collect();
    if let Some(here) = crate::deployment::hosts::paths::service::here()
        && (here.own || crate::commercial::tenancy::hosts::http::here().is_some())
        && let Some(origin) = crate::identity::web::passkeys::origin_of(&here.origin)
        && !origins.contains(&origin)
    {
        origins.push(origin);
    }
    // On a tenant's host, the page the request came from is the hub's own at that address.
    if let Some(tenant) = crate::commercial::tenancy::hosts::http::here() {
        origins.push(tenant.base());
    }
    origins
}

/// Where a form may lead, beside its own origin: the parts' own names that are proven, which a
/// sign-in's redirects reach (a browser holds a form's redirects to the page's `form-action`
/// too). Empty while no part has a proven name of its own: `'self'` is all there is.
pub(crate) fn form_origins(config: &crate::engine::config::HubConfig) -> String {
    let Some(here) = crate::deployment::hosts::paths::service::here() else {
        return String::new();
    };
    let mut origins: Vec<String> = crate::deployment::hosts::Part::ALL
        .into_iter()
        .filter_map(|part| here.snapshot.proven(part))
        .filter(|name| *name != here.name)
        .filter_map(|name| {
            crate::identity::web::passkeys::origin_of(&crate::engine::config::hosts::url_of(
                name,
                &config.public_url,
            ))
        })
        .collect();
    origins.sort();
    origins.dedup();
    origins.join(" ")
}

/// A browser change must name one of the hub's own pages' exact origins (`page_origins`) and
/// come from that same origin; fetch metadata cannot override it.
pub(crate) fn from_this_hub(
    headers: &axum::http::HeaderMap,
    config: &crate::engine::config::HubConfig,
) -> bool {
    let origins = page_origins(config);
    headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|origin| origins.iter().any(|own| own == origin))
        && headers
            .get("sec-fetch-site")
            .is_none_or(|v| v == "same-origin")
}

/// Every web page's top bar says whether the browser is signed in: the account and a
/// one-tap Sign out, or Sign in back to this page (`pages::Bar`). On a one-owner hub waiting
/// to be claimed, nobody can sign in, so it offers nothing; a hosted hub's customers sign in
/// whether or not anyone has claimed running it yet (#393 made a hosted hub claimable). The
/// page is drawn with the hub's site (`pages::SITE`).
///
/// It also marks a request from the signed-in operator of a hosted hub (`OperatorVisit`),
/// so the operator's own visits are not counted (`counted.rs`).
pub async fn bar(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let unclaimed = match &state.passkeys {
        Some(_) if state.hub.config.hosting().is_hosted() => false,
        Some(hub) => matches!(hub.claimable().await, Ok(true)),
        None => false,
    };
    let signed_in = match &state.passkeys {
        // An account nobody secured gets a line under the bar on every page.
        Some(hub) if !unclaimed => match hub.who(request.headers()).await {
            Ok(Some(subject)) => {
                if crate::identity::authz::http::on_staff(&state, &subject.id) {
                    request
                        .extensions_mut()
                        .insert(crate::ops::analytics::OperatorVisit);
                }
                Some(subject.provisional_until.is_some())
            }
            _ => None,
        },
        _ if routes::signed_in(&state, request.headers()).await => Some(false),
        _ => None,
    };
    // A workflow's page (`/go/<token>`) is the link alone: no Sign in, no nudge to.
    let workflow = request.uri().path().starts_with("/go/");
    // The app's own pages say who is signed in. The offline page is kept on the phone, so it
    // names nobody.
    let path = request.uri().path();
    let framed = path == "/approvals" || path == "/app" || path.starts_with("/app/");
    let named = path != "/app/offline" && path != "/app/attention";
    let me = if framed && named && signed_in.is_some() {
        match routes::who(&state, request.headers()).await {
            routes::Who::Person(subject) => {
                Some(crate::identity::web::me::identity(&state, &subject).await)
            }
            _ => None,
        }
    } else {
        None
    };
    let bar = if (state.web.is_none() && state.passkeys.is_none()) || unclaimed || workflow {
        pages::Bar::Plain
    } else if let Some(unsecured) = signed_in {
        pages::Bar::SignedIn { unsecured, me }
    } else {
        pages::Bar::SignedOut {
            return_to: safe_return_to(
                request
                    .uri()
                    .path_and_query()
                    .map(|p| p.as_str())
                    .unwrap_or(ROOT),
            )
            .to_string(),
            sign_up: crate::site::web::landing::header::sign_up(&state),
        }
    };
    let site = state.hub.config.site();
    let forms: std::sync::Arc<str> = form_origins(&state.hub.config).into();
    pages::BAR
        .scope(
            bar,
            pages::SITE.scope(site, pages::FORM_TO.scope(forms, next.run(request))),
        )
        .await
}

/// The hub's root: where a sign-in with nowhere else to go returns, and which sends each
/// person on to their own place by role (`routes::root`, `ui_build::landing_for`).
pub const ROOT: &str = "/";

/// A path on this hub to return to after sign-in; anything else becomes [`ROOT`].
pub fn safe_return_to(path: &str) -> &str {
    // Long enough for an OAuth authorization request coming back after sign-in.
    let ok = path.starts_with('/')
        && !path.starts_with("//")
        && path.len() <= 4096
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/-_.~?=&%".contains(&b));
    if ok { path } else { ROOT }
}

pub(crate) fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    cookie_value_up_to(headers, name, 128)
}

/// A cookie's value when it is at most `max` bytes (a sealed sign-in's state is longer
/// than a session id).
pub(crate) fn cookie_value_up_to(headers: &HeaderMap, name: &str, max: usize) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string())
        .filter(|value| !value.is_empty() && value.len() <= max)
}

/// Percent-encode a query value (RFC 3986 unreserved characters pass through).
pub(crate) fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
