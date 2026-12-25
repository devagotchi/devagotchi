//! The bearer check every `/mcp` and API call passes: an API key or a token the verifier
//! accepts, else a `401` that points at the RFC 9728 protected-resource metadata this module
//! also serves. Refusals and identity-provider outages are logged for the operator, never the
//! token.

use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::identity::{auth::AuthError, model, service::Scopes};
use crate::{AppState, site};

/// Request-local verification services installed by authenticated middleware. This holds
/// no bearer and is never serialized or persisted on an MCP session.
#[derive(Clone)]
pub(crate) struct BearerVerifier {
    pub accounts: Option<std::sync::Arc<crate::identity::accounts::Accounts>>,
    verifier: std::sync::Arc<crate::identity::auth::Verifier>,
}
impl BearerVerifier {
    fn new(state: &AppState) -> Self {
        Self {
            accounts: state.passkeys.as_ref().map(|hub| hub.accounts().clone()),
            verifier: state.verifier.clone(),
        }
    }
    pub(crate) async fn verify(
        &self,
        token: &str,
    ) -> Result<
        (
            crate::identity::Subject,
            Option<crate::identity::accounts::api_keys::KeyLimits>,
        ),
        AuthError,
    > {
        let (subject, limits, _) = self.verify_scoped(token).await?;
        Ok((subject, limits))
    }

    /// The same check, with what the token may do: an API key and any credential the
    /// switches do not narrow hold every scope (`identity/service.rs`).
    pub(crate) async fn verify_scoped(
        &self,
        token: &str,
    ) -> Result<
        (
            crate::identity::Subject,
            Option<crate::identity::accounts::api_keys::KeyLimits>,
            Scopes,
        ),
        AuthError,
    > {
        if token.starts_with("dgk_") {
            let found = match &self.accounts {
                Some(accounts) => accounts.verify_key(token).await.map_err(|error| {
                    log_unavailable(&error.message);
                    AuthError::Unavailable("the hub's store did not answer".into())
                })?,
                None => None,
            };
            return found
                .map(|(subject, limits)| (subject, Some(limits), Scopes::all()))
                .ok_or(AuthError::Invalid("unknown, revoked or expired API key"));
        }
        self.verifier
            .verify_scoped(token)
            .await
            .map(|(subject, scopes)| (subject, None, scopes))
    }
}

/// The same live credential check for ordinary requests and long-lived readers.
/// Callers keep credentials private and must reapply the returned key limits.
pub(crate) async fn verify_token(
    state: &AppState,
    token: &str,
) -> Result<
    (
        crate::identity::Subject,
        Option<crate::identity::accounts::api_keys::KeyLimits>,
    ),
    AuthError,
> {
    BearerVerifier::new(state).verify(token).await
}

pub(crate) async fn require_bearer(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    // The address the request came on (ADR 0011: the AI address answers on every name and is
    // never sent to another): what its tokens are for and where its metadata is; a tenant's host
    // keeps the scheme.
    let public_url = crate::deployment::hosts::paths::service::url_here(
        &state.hub.config,
        crate::deployment::hosts::Part::Mcp,
    );
    // The host the request came to: a tenant's, when the hub routes by host (C12).
    let host = request
        .extensions()
        .get::<crate::commercial::tenancy::hosts::TenantHost>()
        .cloned();
    let (metadata_url, scope) = {
        let scope = match state.hub.config.auth.nomen() {
            _ if state.hub.config.has_accounts() => {
                format!(", scope=\"{}\"", model::supported().join(" "))
            }
            Some(nomen) => format!(
                ", scope=\"{}\"",
                crate::identity::auth::sign_in_scopes(nomen.audiences)
            ),
            None => String::new(),
        };
        (
            crate::commercial::tenancy::hosts::http::metadata_url(&public_url, host.as_ref()),
            scope,
        )
    };
    let metadata = format!("Bearer resource_metadata=\"{metadata_url}\"{scope}");
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value
                .strip_prefix("Bearer ")
                .or_else(|| value.strip_prefix("bearer "))
        })
        .map(str::trim)
        .map(str::to_string);
    let Some(token) = token else {
        return challenge(StatusCode::UNAUTHORIZED, &metadata, None);
    };
    match BearerVerifier::new(&state).verify_scoped(&token).await {
        Ok((subject, limits, scopes)) => {
            if let Err(why) = crate::commercial::tenancy::hosts::http::admits(
                &public_url,
                host.as_ref(),
                &subject,
                &scopes,
            ) {
                log_refusal(why);
                return challenge(StatusCode::UNAUTHORIZED, &metadata, Some("invalid_token"));
            }
            request.extensions_mut().insert(BearerVerifier::new(&state));
            request.extensions_mut().insert(subject);
            // What the token may do: `tools/list` and every call are held to it (`mcp`).
            request.extensions_mut().insert(scopes);
            if let Some(limits) = limits {
                request.extensions_mut().insert(limits);
            }
            next.run(request).await
        }
        Err(AuthError::Invalid(why)) => {
            log_refusal(why);
            challenge(StatusCode::UNAUTHORIZED, &metadata, Some("invalid_token"))
        }
        Err(AuthError::Unavailable(why)) => {
            log_unavailable(&why);
            // Clients retry on their own; say when, and why, so an outage reads as one.
            (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::RETRY_AFTER, "5")],
                if token.starts_with("dgk_") {
                    "the hub's store did not answer".to_string()
                } else {
                    format!("identity provider unavailable: {why}")
                },
            )
                .into_response()
        }
    }
}

/// An identity-provider outage, for the operator: the verifier logs when it starts and
/// ends; per request, at most one line every 30 s with how many were left out.
pub(crate) fn log_unavailable(why: &str) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static LAST: AtomicU64 = AtomicU64::new(0);
    static SUPPRESSED: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let last = LAST.load(Ordering::Relaxed);
    if now >= last + 30
        && LAST
            .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    {
        let suppressed = SUPPRESSED.swap(0, Ordering::Relaxed);
        if suppressed > 0 {
            tracing::warn!(
                target: "hub", "issuer unavailable: {why} ({suppressed} more since the last line)"
            );
        } else {
            tracing::warn!(target: "hub", "issuer unavailable: {why}");
        }
    } else {
        SUPPRESSED.fetch_add(1, Ordering::Relaxed);
    }
}

/// Why a token was refused, for the operator: a wrong audience or client in the config
/// looks to the caller exactly like a bad token. At most one line a second, never the token.
pub(crate) fn log_refusal(why: &str) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static LAST: AtomicU64 = AtomicU64::new(0);
    static SUPPRESSED: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let last = LAST.load(Ordering::Relaxed);
    if now > last
        && LAST
            .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    {
        let quiet = SUPPRESSED.swap(0, Ordering::Relaxed);
        let more = if quiet > 0 {
            format!(" ({quiet} more refused since the last line)")
        } else {
            String::new()
        };
        tracing::warn!(target: "hub", "refused a bearer token: {why}{more}");
    } else {
        SUPPRESSED.fetch_add(1, Ordering::Relaxed);
    }
}

fn challenge(status: StatusCode, metadata: &str, error: Option<&str>) -> Response {
    let value = match error {
        Some(error) => format!("{metadata}, error=\"{error}\""),
        None => metadata.to_string(),
    };
    let mut response = (status, "authentication required").into_response();
    if let Ok(header_value) = HeaderValue::from_str(&value) {
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, header_value);
    }
    response
}

/// The address a request reached: a tenant's host (C12), else the name it came on (ADR 0011).
fn reached(
    state: &AppState,
    host: Option<&crate::commercial::tenancy::hosts::TenantHost>,
) -> String {
    match host {
        Some(host) => host.base(),
        None => crate::deployment::hosts::paths::service::url_here(
            &state.hub.config,
            crate::deployment::hosts::Part::Mcp,
        ),
    }
}

pub(crate) async fn protected_resource(
    State(state): State<AppState>,
    host: Option<axum::Extension<crate::commercial::tenancy::hosts::TenantHost>>,
) -> Response {
    let resource = reached(&state, host.as_deref());
    resource_metadata(&state, resource)
}

/// RFC 9728 §3.1: the metadata at `/.well-known/oauth-protected-resource/mcp` is for the
/// resource `<address>/mcp`, the URL an MCP client was given: the hub's own, or the tenant's
/// host the request reached.
pub(crate) async fn protected_resource_mcp(
    State(state): State<AppState>,
    host: Option<axum::Extension<crate::commercial::tenancy::hosts::TenantHost>>,
) -> Response {
    let resource = format!("{}/mcp", reached(&state, host.as_deref()));
    resource_metadata(&state, resource)
}

fn resource_metadata(state: &AppState, resource: String) -> Response {
    // The hub as its own authorization server: its issuer is sign-in's own name once proven, else
    // the name this request came on (ADR 0011), never a configured default.
    let issuer = match state.verifier.issuer() {
        Some(_) if state.hub.config.has_accounts() => {
            crate::identity::web::authorize::issuer(state)
        }
        Some(issuer) => issuer.to_string(),
        None => {
            return (StatusCode::NOT_FOUND, "no authorization server in dev mode").into_response();
        }
    };
    let mut body = serde_json::json!({
        "resource": resource,
        "authorization_servers": [issuer],
        "bearer_methods_supported": ["header"],
    });
    resource_documents(
        &mut body,
        &state.hub.config.site(),
        &state.hub.config.site_url(),
    );
    if state.hub.config.has_accounts() {
        // The hub is its own authorization server (32b).
        body["scopes_supported"] = serde_json::json!(model::supported());
    } else if let Some(nomen) = state.hub.config.auth.nomen() {
        // MCP clients ask for exactly these (RFC 9728 `scopes_supported`), so the account's
        // org reaches the hub with every call.
        body["scopes_supported"] = crate::identity::auth::sign_in_scopes(nomen.audiences)
            .split(' ')
            .collect::<Vec<_>>()
            .into();
    }
    let mut response = axum::Json(body).into_response();
    crate::identity::web::oauth::allow_any_origin(&mut response);
    response
}

/// RFC 9728's human-readable fields: the product's name, and where its docs, privacy
/// policy and terms are on the site (`site_url`: its own host, or the hub's address).
pub(crate) fn resource_documents(
    body: &mut serde_json::Value,
    site: &site::Site,
    public_url: &str,
) {
    let hub = public_url.trim_end_matches('/');
    body["resource_name"] = site.name().into();
    body["resource_documentation"] = format!("{hub}/docs").into();
    body["resource_policy_uri"] = format!("{hub}/privacy").into();
    body["resource_tos_uri"] = format!("{hub}/terms").into();
}
