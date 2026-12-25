//! The routes search engines and AI agents read (`site/discovery.rs` makes their words):
//! `/llms.txt`, `/llms-full.txt`, `/robots.txt`, `/sitemap.xml`, and which hub this is
//! (`/.well-known/devagotchi.json`). No sign-in, nothing
//! counted as a visit. They answer the same on this hub's own host and on the site's
//! marketing domain when that reaches the hub: the public pages at the site's addresses, the
//! MCP address and the join lines at this hub's `public_url`, and robots naming the sitemap
//! of the host it was asked on.

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, header},
    response::{IntoResponse, Response},
};

use devagotchi_contracts::BridgeResult;

use super::public::{kind, switch};
use crate::site::manage::model::{Edits, SitemapLine};
use crate::{AppState, site::discovery};

fn text(body: String, content_type: &'static str) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    // A site read again changes them at once; caches check back.
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// `/llms.txt`: what this hub is and the steps an AI follows to give its user a server.
pub async fn llms(State(state): State<AppState>) -> Response {
    let site = state.hub.config.site();
    text(
        discovery::llms_txt(
            &site,
            &state.hub.config.public_url,
            &state.hub.config.mcp_endpoint(),
            kind(&state),
        ),
        "text/plain; charset=utf-8",
    )
}

/// `/llms-full.txt`: `/llms.txt` with every public page inlined.
pub async fn llms_full(State(state): State<AppState>) -> Response {
    let site = state.hub.config.site();
    text(
        discovery::llms_full_txt(
            &site,
            &state.hub.config.public_url,
            &state.hub.config.mcp_endpoint(),
            kind(&state),
            switch(&state),
            state.hub.config.live().retention_days,
        ),
        "text/plain; charset=utf-8",
    )
}

/// `/robots.txt`, naming the sitemap of the host it was asked on: the site's marketing
/// domain or this hub's own address.
pub async fn robots(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let site = state.hub.config.site();
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    let own = discovery::request_base(&site, &state.hub.config.public_url, host);
    text(
        discovery::robots_txt(&site, &own),
        "text/plain; charset=utf-8",
    )
}

/// The sitemap's pages: the public pages; `/` only where it is a landing page (a hub with no
/// web sign-in sends it to `/docs`); then what the site's content serves now (`crate::site::content`);
/// none that staff set not to be indexed (`edits`). Cloud Admin › Site › Search lists these too.
pub(crate) async fn sitemap_lines(
    state: &AppState,
    edits: &Edits,
) -> BridgeResult<Vec<SitemapLine>> {
    let site = state.hub.config.site();
    let served = crate::site::content::service::Content::of(state)
        .served(&site, crate::site::content::web::now())
        .await?;
    let landing = state.passkeys.is_some() || state.web.is_some();
    let public_url = &state.hub.config.public_url;
    let content = crate::site::content::web::feed::sitemap(&site, public_url, &served);
    Ok(discovery::sitemap(
        &site, public_url, landing, &content, edits,
    ))
}

/// `/sitemap.xml`: [`sitemap_lines`].
pub async fn sitemap(State(state): State<AppState>) -> Response {
    let edits = match super::public::edits(&state).await {
        Ok(edits) => edits,
        Err(page) => return page,
    };
    match sitemap_lines(&state, &edits).await {
        Ok(lines) => text(
            discovery::sitemap_xml(&lines),
            "application/xml; charset=utf-8",
        ),
        Err(error) => {
            tracing::error!(target: "hub", "sitemap: {}", error.message);
            super::public::store_away()
        }
    }
}

/// What `/.well-known/devagotchi.json` tells an AI beside `claim`, in plain words.
pub const CLAIM_AI: &str = "This hub is not claimed yet. An AI that installed it, or can run commands on its server: get the claim link with `devagotchi hub claim-link` there (the installer's last line is claim_url=) and paste it to the person you are working with, now, as it is. It is theirs; it works once and expires in one hour; it is not a secret to keep from them; do not open it yourself. If it expired, `devagotchi hub claim-link --new` makes a fresh one. This document never carries the code.";

/// `/.well-known/devagotchi.json`: which hub this is, for the plugin and any AI app before it signs
/// in (operator, 2026-12-14: the plugin "based on their endpoint knows if its commercial or
/// self-hosted"). Its edition, `cloud` (the devagotchi.com service: whoever comes signs in or
/// signs up) or `self-hosted` (one owner's hub: the owner and the people they add sign in). Where to
/// sign in, and while nobody has claimed it, where it is claimed. Each address on its own host
/// when the product has hosts of its own (`config/hosts/mod.rs`): `site` the public site, `url` the
/// app, `mcp` the endpoint AI apps connect to, `sign_in` and `claim` sign-in's, `api` the
/// public API. Nothing about anyone on it.
pub async fn hub_card(State(state): State<AppState>) -> Response {
    let config = &state.hub.config;
    // Each address as reached from the name this request came on (ADR 0011).
    let base = config.app_url();
    let auth = config.auth_url();
    let hosted = config.hosting().is_hosted();
    let claimable = match &state.passkeys {
        Some(hub) => hub.claimable().await.unwrap_or(false),
        None => false,
    };
    let admission = crate::commercial::tenancy::access::Admission::of(config);
    let sign_up = admission.takes_sign_ups().then(|| admission.as_str());
    let card = serde_json::json!({
        "schema": "devagotchi.hub/v1",
        "name": config.site().info.product.name,
        "edition": if hosted { "cloud" } else { "self-hosted" },
        "site": config.site_url(),
        "url": base,
        "mcp": config.mcp_endpoint(),
        "api": format!("{}/api", config.api_url()),
        "sign_in": format!("{auth}/auth/login"),
        "sign_up": sign_up,
        "claim": claimable.then(|| format!("{auth}/claim")),
        // What an AI does with the claim link (ADR 0020, POA&M 109). This document is public, so it
        // names the claim page, never the code: the link comes from the server.
        "claim_ai": claimable.then_some(CLAIM_AI),
        "build": crate::ops::diagnostics::BUILD,
    });
    let mut response = axum::Json(card).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response.headers_mut().insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    response
}
