//! The host a request came to: the hub's own, a tenant's, or nobody's (tenant addresses, C12).

use axum::{
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::model::{normalize, resources_at};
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
}

tokio::task_local! {
    /// The tenant's host the request being served came to, set by [`route`].
    static HERE: TenantHost;
}

/// Whether `session` may be used where the request being served came to ([`session_fits`]).
pub fn session_here(session: &crate::identity::accounts::sessions::Session) -> bool {
    session_fits(
        here().as_ref(),
        &session.account.tenant,
        session.host.as_deref(),
    )
}

/// The tenant's host the request being served came to; `None` on the hub's own addresses, or
/// outside a request.
pub fn here() -> Option<TenantHost> {
    HERE.try_with(Clone::clone).ok()
}

/// Whether a browser session of `tenant` may be used where its request came to (`at`, the
/// hub's own addresses when `None`). A session opened for a tenant's own domain (`bound`, by a
/// hand-off) is good on that domain only; any other only on the hub's own addresses and on its
/// tenant's addresses under the hub's suffixes. On a tenant's host, only that tenant's.
pub fn session_fits(at: Option<&TenantHost>, tenant: &str, bound: Option<&str>) -> bool {
    match at {
        None => bound.is_none(),
        Some(host) => host.tenant == tenant && bound == host.custom.then_some(host.host.as_str()),
    }
}

impl TenantHost {
    /// Where this host's clients start: `<scheme>://<host>`, in the scheme of the hub's own
    /// address.
    pub fn base(&self, public_url: &str) -> String {
        base_url(&self.host, public_url)
    }
}

/// Where `host`'s clients start: `<scheme>://<host>`, in the scheme of the hub's own address.
pub fn base_url(host: &str, public_url: &str) -> String {
    let scheme = if public_url.starts_with("http://") {
        "http"
    } else {
        "https"
    };
    format!("{scheme}://{host}")
}

/// Whether this hub routes by host: a hosted hub with its own accounts that lists suffixes.
pub fn routes_hosts(state: &AppState) -> bool {
    let tenancy = &state.hub.config.tenancy;
    tenancy.multi() && !tenancy.domains.is_empty() && state.passkeys.is_some()
}

/// The MCP transport's own host check (its guard against DNS rebinding): the hub's address,
/// its listen address and loopback. A hub that routes by host checks every host in [`route`]
/// instead, its tenants' included, so the transport's list steps aside.
pub fn mcp_hosts(
    state: &AppState,
    config: rmcp::transport::streamable_http_server::StreamableHttpServerConfig,
) -> rmcp::transport::streamable_http_server::StreamableHttpServerConfig {
    if routes_hosts(state) {
        return config.disable_allowed_hosts();
    }
    let hub = &state.hub.config;
    let public_host = hub
        .public_url
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default()
        .to_string();
    let mut allowed = vec![
        public_host,
        hub.listen.clone(),
        "localhost".into(),
        "127.0.0.1".into(),
    ];
    // The MCP endpoint's own host, when the product has hosts of its own (with the port of
    // the hub's address, as the transport compares them).
    if hub.hosts.is_some() {
        allowed.push(
            hub.mcp_url()
                .split("://")
                .nth(1)
                .unwrap_or_default()
                .to_string(),
        );
    }
    config.with_allowed_hosts(allowed)
}

/// The hosts that are the hub's own: its address, the product's other hosts (`hosts`) and the
/// site's `www.`, the site's product domain (and its `www.`), its listen address, and loopback.
pub fn own(state: &AppState, host: &str) -> bool {
    let config = &state.hub.config;
    if matches!(host, "localhost" | "127.0.0.1" | "::1") {
        return true;
    }
    if crate::config::urls::url_host(&config.public_url).as_deref() == Some(host) {
        return true;
    }
    if let Some(hosts) = &config.hosts
        && (host.strip_prefix("www.").unwrap_or(host) == hosts.site
            || [&hosts.auth, &hosts.mcp, &hosts.api].contains(&&host.to_string()))
    {
        return true;
    }
    let domain = config
        .site()
        .info
        .product
        .domain
        .trim()
        .to_ascii_lowercase();
    if !domain.is_empty() && (host == domain || host.strip_prefix("www.") == Some(domain.as_str()))
    {
        return true;
    }
    normalize(&config.listen).is_some_and(|listen| listen == host)
}

/// The host a request names: its URI's authority (HTTP/2), else its `Host` header.
fn request_host(request: &Request) -> Option<String> {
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
    normalize(&raw)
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
    if request.uri().path() == crate::tenancy::address::model::TLS_ASK_PATH {
        return next.run(request).await;
    }
    let Some(host) = request_host(&request) else {
        return (StatusCode::BAD_REQUEST, "This request names no host.").into_response();
    };
    if own(&state, &host) {
        return next.run(request).await;
    }
    let Some(sign_in) = state.passkeys.as_ref() else {
        return next.run(request).await;
    };
    match store::tenant_of(&sign_in.accounts().store, &host).await {
        Ok(Some(tenant)) => {
            let suffixes = &state.hub.config.tenancy.domains;
            let custom = !suffixes
                .iter()
                .any(|suffix| crate::tenancy::address::model::within(&host, suffix));
            let here = TenantHost {
                host,
                tenant,
                custom,
            };
            request.extensions_mut().insert(here.clone());
            HERE.scope(here, next.run(request)).await
        }
        Ok(None) => (StatusCode::NOT_FOUND, "No hub at this address.").into_response(),
        Err(error) => {
            eprintln!(
                "devagotchi-hub: a host's tenant was not found: {}",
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
            Some(host) => host.base(public_url),
            None => public_url.trim_end_matches('/').to_string(),
        };
        let resource = resource.trim_end_matches('/');
        if !resources_at(&base).iter().any(|at| at == resource) {
            return Err("a token issued for another address");
        }
    }
    Ok(())
}

/// The discovery address a 401 names for the host a request came to.
pub fn metadata_url(public_url: &str, host: Option<&TenantHost>) -> String {
    match host {
        Some(host) => format!(
            "{}/.well-known/oauth-protected-resource/mcp",
            host.base(public_url)
        ),
        None => format!(
            "{}/.well-known/oauth-protected-resource",
            public_url.trim_end_matches('/')
        ),
    }
}
