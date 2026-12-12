//! The host a request came to: the hub's own, a tenant's, or nobody's (tenant addresses, C12).

use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::model::{normalize, resources_at};
use super::store;
use crate::{
    AppState,
    config::HubConfig,
    identity::{Subject, service::Scopes},
};

/// A request to a tenant's host: the host and the tenant that holds it, in the request's
/// extensions for every check after this layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantHost {
    pub host: String,
    pub tenant: String,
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
    config.with_allowed_hosts([
        public_host,
        hub.listen.clone(),
        "localhost".into(),
        "127.0.0.1".into(),
    ])
}

/// The hosts that are the hub's own: its address, the site's product domain (and its `www.`),
/// its listen address, and loopback.
pub fn own(state: &AppState, host: &str) -> bool {
    own_host(&state.hub.config, host)
}

/// [`own`], from the hub's config.
pub fn own_host(config: &HubConfig, host: &str) -> bool {
    if matches!(host, "localhost" | "127.0.0.1" | "::1") {
        return true;
    }
    if crate::config::urls::url_host(&config.public_url).as_deref() == Some(host) {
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

/// The host a browser session is for on a request with `headers`: `None` on the hub's own
/// address (and on any hub that does not route by host), else the tenant's host it came to.
/// A session counts only there (`identity::accounts::handoff`).
pub fn session_host(config: &HubConfig, headers: &HeaderMap) -> Option<String> {
    let tenancy = &config.tenancy;
    if !tenancy.multi() || tenancy.domains.is_empty() {
        return None;
    }
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .and_then(normalize)?;
    (!own_host(config, &host)).then_some(host)
}

/// The paths only the hub's own address serves: signing in, an AI app's authorization,
/// claiming and owning a hub, and the operator. A tenant's host spends a hand-off and signs
/// out on its own, and still serves the authorization server's metadata (it names the hub's
/// own endpoints) for an AI app that looks for it there.
fn central(path: &str) -> bool {
    const CENTRAL: [&str; 8] = [
        "/auth", "/oauth", "/passkey", "/owner", "/claim", "/device", "/operator", "/admin",
    ];
    !matches!(path, "/auth/handoff/return" | "/auth/logout")
        && CENTRAL.iter().any(|central| {
            path == *central || path.strip_prefix(central).is_some_and(|rest| rest.starts_with('/'))
        })
}

/// A request for a central path on a tenant's `host`: a page goes to the hub's own address
/// (signing in, through a hand-off back to `host`); anything else is misdirected (421).
fn to_central(config: &HubConfig, host: &str, request: &Request) -> Response {
    let public_url = config.public_url.trim_end_matches('/');
    if !matches!(*request.method(), Method::GET | Method::HEAD) {
        let said = format!("Sign-in and authorization are at {public_url}.");
        return (StatusCode::MISDIRECTED_REQUEST, said).into_response();
    }
    let uri = request.uri();
    let location = if uri.path() == "/auth/login" {
        let asked = form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes())
            .find(|(key, _)| key == "return_to")
            .map(|(_, value)| value.into_owned());
        let return_to = crate::web::safe_return_to(asked.as_deref().unwrap_or("/app"));
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("host", host)
            .append_pair("return_to", return_to)
            .finish();
        format!("{public_url}/auth/handoff?{query}")
    } else {
        let path = uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
        format!("{public_url}{path}")
    };
    (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response()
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
/// before; a tenant's host is marked on the request ([`TenantHost`]), and its central paths go
/// to the hub's own address ([`to_central`]); any other host is refused, which is also what
/// keeps DNS rebinding out of `/mcp`. Behind a proxy the request keeps its `Host` (the bundled
/// Caddy passes it through).
pub async fn route(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    if !routes_hosts(&state) {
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
        Ok(Some(_)) if central(request.uri().path()) => {
            to_central(&state.hub.config, &host, &request)
        }
        Ok(Some(tenant)) => {
            request.extensions_mut().insert(TenantHost { host, tenant });
            next.run(request).await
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
