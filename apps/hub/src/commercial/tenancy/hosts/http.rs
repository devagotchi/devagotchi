//! The host a request came to: the hub's own, a tenant's, or nobody's (tenant addresses, C12).

use axum::{
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::model::{normalize, resource_at};
use super::store;
use crate::{
    AppState,
    identity::{Subject, service::Scopes},
};

/// A request to a tenant's host: the host and the tenant that holds it, in the request's
/// extensions for every check after this layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantHost {
    pub host: String,
    pub tenant: String,
    /// The tenant's own domain (C15), not an address under one of the hub's suffixes.
    pub custom: bool,
    /// `<scheme>://<host>[:<port>]`, as the request named it, in the scheme of the hub's own
    /// address: what an AI client at this address was given (ADR 0011 point 5).
    pub origin: String,
}

tokio::task_local! {
    /// The tenant's host the request being served came to, set by [`route`].
    static HERE: TenantHost;
}

/// Whether `session` may be used where the request being served came to ([`session_fits`]).
pub fn session_here(session: &crate::identity::accounts::sessions::Session) -> bool {
    let name = crate::identity::accounts::sessions::origin().name;
    session_fits(
        here().as_ref(),
        name.as_deref(),
        &session.account.tenant,
        session.host.as_deref(),
    )
}

/// The tenant's host the request being served came to; `None` on the hub's own addresses, or
/// outside a request.
pub fn here() -> Option<TenantHost> {
    HERE.try_with(Clone::clone).ok()
}

/// Whether a browser session of `tenant`, opened on `bound` (`None`: outside a request), may be
/// used where its request came to: `at`, a tenant's host, or else the hub's own name `name`
/// (ADR 0011). A session is good on the name it was opened on alone; one opened outside a request
/// on any of the hub's own names. A session handed off to a tenant's own domain is good there
/// alone; on a tenant's address under the hub's suffixes, only that tenant's.
pub fn session_fits(
    at: Option<&TenantHost>,
    name: Option<&str>,
    tenant: &str,
    bound: Option<&str>,
) -> bool {
    match at {
        None => bound.is_none() || bound == name,
        Some(host) => {
            host.tenant == tenant
                && (bound == Some(host.host.as_str()) || (!host.custom && bound.is_none()))
        }
    }
}

impl TenantHost {
    /// Where this host's clients start: the address the request came on, its port included
    /// (`<scheme>://<host>[:<port>]`).
    pub fn base(&self) -> String {
        self.origin.clone()
    }
}

/// Where `host`'s clients start, outside a request on it: `<scheme>://<host>[:<port>]`, in the
/// scheme and on the port of the hub's own address (a stack on `https://localhost:8443` answers
/// its tenants on 8443 too).
pub fn base_url(host: &str, public_url: &str) -> String {
    let scheme = if public_url.starts_with("http://") {
        "http"
    } else {
        "https"
    };
    let port = public_url
        .parse::<axum::http::Uri>()
        .ok()
        .and_then(|uri| uri.port_u16())
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    format!("{scheme}://{host}{port}")
}

/// Whether this hub routes by host: a hosted hub with its own accounts that lists suffixes.
pub fn routes_hosts(state: &AppState) -> bool {
    let tenancy = &state.hub.config.tenancy;
    tenancy.multi() && !tenancy.domains.is_empty() && state.passkeys.is_some()
}

/// The MCP transport's own host check (its guard against DNS rebinding) steps aside: the hub
/// checks every `/mcp` request's host itself, against its list of names
/// (`crate::deployment::hosts::paths::http::route`) and its tenants' hosts ([`route`]), which change while it
/// runs (ADR 0011).
pub fn mcp_hosts(
    config: rmcp::transport::streamable_http_server::StreamableHttpServerConfig,
) -> rmcp::transport::streamable_http_server::StreamableHttpServerConfig {
    config.disable_allowed_hosts()
}

/// The hosts that are the hub's own (ADR 0011): every name on its list, any IP address it is
/// reached at, loopback, its public URL's host and its listen address
/// (`crate::deployment::hosts::paths::service::own`), and the site's product domain (and its `www.`).
pub fn own(state: &AppState, host: &str) -> bool {
    let config = &state.hub.config;
    if crate::deployment::hosts::paths::service::own(&state.hub.names.snapshot(), config, host) {
        return true;
    }
    let domain = config
        .site()
        .info
        .product
        .domain
        .trim()
        .to_ascii_lowercase();
    !domain.is_empty() && (host == domain || host.strip_prefix("www.") == Some(domain.as_str()))
}

/// The host a request names, and its authority as named (with its port): its URI's authority
/// (HTTP/2), else its `Host` header.
fn request_host(request: &Request) -> Option<(String, String)> {
    let raw = request
        .uri()
        .authority()
        .map(|authority| authority.as_str().to_string())
        .or_else(|| {
            request
                .headers()
                .get(header::HOST)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })?;
    let host = normalize(&raw)?;
    Some((host, raw.trim().trim_end_matches('.').to_ascii_lowercase()))
}

/// Every request passes here on a hub that routes by host. The hub's own hosts go on as
/// before; a tenant's host is marked on the request ([`TenantHost`]); any other host is
/// refused, which is also what keeps DNS rebinding out of `/mcp`. Behind a proxy the request
/// keeps its `Host` (the bundled Caddy passes it through).
pub async fn route(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    if !routes_hosts(&state) {
        return next.run(request).await;
    }
    // The edge asks whether it may get a certificate for a name, on whatever host it calls the
    // hub by; the answer says nothing a name's DNS does not (`tenancy::address`).
    if request.uri().path() == crate::commercial::tenancy::address::model::TLS_ASK_PATH {
        return next.run(request).await;
    }
    let Some((host, authority)) = request_host(&request) else {
        return (StatusCode::BAD_REQUEST, "This request names no host.").into_response();
    };
    if own(&state, &host) {
        return next.run(request).await;
    }
    let Some(sign_in) = state.passkeys.as_ref() else {
        return next.run(request).await;
    };
    // A suspended space's host answers as a host nobody holds.
    match store::live_tenant_of(&sign_in.accounts().store, &host).await {
        Ok(Some(tenant)) => {
            let suffixes = &state.hub.config.tenancy.domains;
            let custom = !suffixes
                .iter()
                .any(|suffix| crate::commercial::tenancy::address::model::within(&host, suffix));
            let origin = crate::deployment::hosts::paths::service::origin_of(
                &authority,
                &state.hub.config.public_url,
            );
            let here = TenantHost {
                host,
                tenant,
                custom,
                origin,
            };
            request.extensions_mut().insert(here.clone());
            HERE.scope(here, next.run(request)).await
        }
        Ok(None) => (StatusCode::NOT_FOUND, "No hub at this address.").into_response(),
        Err(error) => {
            tracing::warn!(
                target: "hub", "a host's tenant was not found: {}",
                error.message
            );
            (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::RETRY_AFTER, "5")],
                "The hub's store did not answer.",
            )
                .into_response()
        }
    }
}

/// Whether `subject`, holding `scopes`, may use its credential on the host its request came
/// to: `host`, or the hub's own address when `None`. A tenant's host takes only that tenant's
/// credentials, and a token issued for an address is good at that address only.
pub fn admits(
    public_url: &str,
    host: Option<&TenantHost>,
    subject: &Subject,
    scopes: &Scopes,
) -> Result<(), &'static str> {
    if let Some(host) = host
        && subject.tenant.as_deref() != Some(host.tenant.as_str())
    {
        return Err("a credential of another account's hub");
    }
    if let Some(resource) = scopes.resource() {
        let base = match host {
            Some(host) => host.base(),
            None => public_url.trim_end_matches('/').to_string(),
        };
        let resource = resource.trim_end_matches('/');
        if !resource_at(&base, resource) {
            return Err("a token issued for another address");
        }
    }
    Ok(())
}

/// The discovery address a 401 names for the host a request came to.
pub fn metadata_url(public_url: &str, host: Option<&TenantHost>) -> String {
    match host {
        Some(host) => format!("{}/.well-known/oauth-protected-resource/mcp", host.base()),
        None => format!(
            "{}/.well-known/oauth-protected-resource",
            public_url.trim_end_matches('/')
        ),
    }
}
