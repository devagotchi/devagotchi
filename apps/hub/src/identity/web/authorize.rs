//! An authorization request (`/oauth/authorize`), checked against its registered client: what
//! the approval page (`oauth::authorize`, `oauth::decide`) and the consent JSON
//! (`identity::http`) both start from. A refusal is a value, so each answers it its own way:
//! the page as a page or a redirect to the client, the JSON as a coded refusal.

use axum::{http::StatusCode, response::Response};

use crate::AppState;
use crate::identity::accounts::oauth::{Client, valid_redirect_uri};
use crate::identity::model::AuthorizeQuery;
use crate::identity::service::Scopes;
use crate::ui::web::{encode, pages, routes::see_other};

/// An authorization request that checks out: its client, what it asked for, and where errors
/// may now go.
pub(crate) struct Checked {
    pub(crate) client: Client,
    pub(crate) redirect_uri: String,
    pub(crate) challenge: String,
    pub(crate) resource: String,
    /// The scopes the client asked for; the person's switches narrow them.
    pub(crate) scopes: Scopes,
    pub(crate) state: Option<String>,
}

/// Why a request does not check out.
pub(crate) enum Refused {
    /// This hub is not an authorization server.
    NotSetUp,
    /// Its store did not answer.
    Unavailable,
    /// The client or its redirect address is unknown, so the error cannot go back to it: a
    /// redirect would hand a stranger the error (RFC 6749 §4.1.2.1).
    Unsendable {
        code: &'static str,
        why: &'static str,
    },
    /// The error goes back to the client: `to` is its redirect address carrying it.
    ToClient {
        code: &'static str,
        description: String,
        to: String,
    },
}

impl Refused {
    /// The refusal as the approval page answers it.
    pub(crate) fn page(self) -> Response {
        match self {
            Refused::NotSetUp => crate::ui::web::routes::not_set_up(),
            Refused::Unavailable => crate::ui::web::routes::unavailable(),
            Refused::Unsendable { why, .. } => refuse_page(why),
            Refused::ToClient { to, .. } => see_other(&to, &[]),
        }
    }
}

/// The authorization server's address (RFC 8414 `issuer`): sign-in's own host when the
/// product has hosts of its own (`hosts.auth`), else the hub's address.
pub(crate) fn issuer(state: &AppState) -> String {
    state.hub.config.auth_url()
}

/// The address the hub's tokens are for: the MCP endpoint's host (`hosts.mcp`), else the
/// hub's address; clients are given its `/mcp`.
pub(crate) fn resource_base(state: &AppState) -> String {
    state.hub.config.mcp_url()
}

/// The resources a token may be for: the hub, or its `/mcp` (what clients are given); on a hub
/// that routes by host, also a tenant's host or its `/mcp` (C12). Which account may have a
/// token for a tenant's host is checked when its tokens are minted
/// (`crate::commercial::tenancy::hosts::store::resource_is_tenants_in`).
pub(crate) async fn resource_for(state: &AppState, asked: Option<&str>) -> Option<String> {
    let base = resource_base(state);
    let mcp = format!("{base}/mcp");
    match asked.map(|r| r.trim_end_matches('/')) {
        None | Some("") => Some(mcp),
        Some(r) if r == mcp || r == base => Some(r.to_string()),
        Some(r) if own_resource(state, &base, r) => Some(r.to_string()),
        Some(r) => tenant_resource(state, &base, r)
            .await
            .then(|| r.to_string()),
    }
}

/// Whether `resource` is at one of the hub's own names (ADR 0011: the AI address answers at
/// `/mcp` on every name, its IP address included), in the scheme of the hub's own address. A
/// token for one is good on that name alone (`crate::commercial::tenancy::hosts::http::admits`).
fn own_resource(state: &AppState, base: &str, resource: &str) -> bool {
    let scheme = if base.starts_with("http://") {
        "http://"
    } else {
        "https://"
    };
    resource.starts_with(scheme)
        && crate::commercial::tenancy::hosts::model::resource_host(resource).is_some_and(|host| {
            crate::deployment::hosts::paths::service::own(
                &state.hub.names.snapshot(),
                &state.hub.config,
                &host,
            )
        })
}

/// Whether `resource` names a host a tenant holds, in the scheme of the hub's own address.
async fn tenant_resource(state: &AppState, base: &str, resource: &str) -> bool {
    use crate::commercial::tenancy::hosts::{
        http::routes_hosts, model::resource_host, store::tenant_of,
    };
    let scheme = if base.starts_with("http://") {
        "http://"
    } else {
        "https://"
    };
    let (Some(host), Some(sign_in)) = (resource_host(resource), state.passkeys.as_ref()) else {
        return false;
    };
    routes_hosts(state)
        && resource.starts_with(scheme)
        && matches!(
            tenant_of(&sign_in.accounts().store, &host).await,
            Ok(Some(_))
        )
}

/// A page about a request that cannot be sent back to its client.
pub(crate) fn refuse_page(why: &str) -> Response {
    pages::message(
        StatusCode::BAD_REQUEST,
        "This connection request is not valid",
        why,
        None,
    )
}

/// The client's redirect URI with the answer's parameters, and `iss` (RFC 9207).
pub(crate) fn back_to(redirect_uri: &str, params: &[(&str, &str)], issuer: &str) -> String {
    let mut out = redirect_uri.to_string();
    let mut sep = if out.contains('?') { '&' } else { '?' };
    for (key, value) in params.iter().chain([("iss", issuer)].iter()) {
        out.push(sep);
        out.push_str(key);
        out.push('=');
        out.push_str(&encode(value));
        sep = '&';
    }
    out
}

/// Check a request against its registered client.
pub(crate) async fn check(state: &AppState, query: &AuthorizeQuery) -> Result<Checked, Refused> {
    let Some(hub) = state.passkeys.clone() else {
        return Err(Refused::NotSetUp);
    };
    let (Some(client_id), Some(redirect_uri)) = (&query.client_id, &query.redirect_uri) else {
        return Err(Refused::Unsendable {
            code: "client_unknown",
            why: "It names no client or no redirect address.",
        });
    };
    let client = match hub.accounts().client(client_id).await {
        Ok(Some(client)) => client,
        Ok(None) => {
            return Err(Refused::Unsendable {
                code: "client_unknown",
                why: "The app asking is not registered with this hub. Add the hub to it again.",
            });
        }
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            return Err(Refused::Unavailable);
        }
    };
    if !client.redirect_uris.iter().any(|uri| uri == redirect_uri)
        || !valid_redirect_uri(redirect_uri)
    {
        return Err(Refused::Unsendable {
            code: "redirect_unregistered",
            why: "It sends you back to an address the app did not register.",
        });
    }
    let issuer = issuer(state);
    let fail = |code: &'static str, description: String| {
        let mut params = vec![("error", code), ("error_description", description.as_str())];
        if let Some(sent) = query.state.as_deref() {
            params.push(("state", sent));
        }
        let to = back_to(redirect_uri, &params, &issuer);
        Refused::ToClient {
            code,
            description,
            to,
        }
    };
    if query.response_type.as_deref() != Some("code") {
        return Err(fail(
            "unsupported_response_type",
            "response_type is code".into(),
        ));
    }
    let challenge = match (
        &query.code_challenge,
        query.code_challenge_method.as_deref(),
    ) {
        (Some(challenge), Some("S256")) if (43..=128).contains(&challenge.len()) => {
            challenge.clone()
        }
        _ => {
            return Err(fail(
                "invalid_request",
                "PKCE with code_challenge_method S256 is required".into(),
            ));
        }
    };
    let Some(resource) = resource_for(state, query.resource.as_deref()).await else {
        return Err(fail(
            "invalid_target",
            "this hub issues tokens for its own /mcp only".into(),
        ));
    };
    if query.state.as_deref().is_some_and(|s| s.len() > 1024) {
        return Err(fail(
            "invalid_request",
            "state is at most 1024 characters".into(),
        ));
    }
    let scopes = Scopes::asked(query.scope.as_deref());
    Ok(Checked {
        client,
        redirect_uri: redirect_uri.clone(),
        challenge,
        resource,
        scopes,
        state: query.state.clone(),
    })
}

/// The request again, as this hub's own path: where sign-in returns to.
pub(crate) fn this_request(query: &AuthorizeQuery) -> String {
    let mut path = String::from("/oauth/authorize");
    let mut sep = '?';
    for (key, value) in [
        ("response_type", &query.response_type),
        ("client_id", &query.client_id),
        ("redirect_uri", &query.redirect_uri),
        ("code_challenge", &query.code_challenge),
        ("code_challenge_method", &query.code_challenge_method),
        ("state", &query.state),
        ("scope", &query.scope),
        ("resource", &query.resource),
    ] {
        if let Some(value) = value {
            path.push(sep);
            path.push_str(key);
            path.push('=');
            path.push_str(&encode(value));
            sep = '&';
        }
    }
    path
}
