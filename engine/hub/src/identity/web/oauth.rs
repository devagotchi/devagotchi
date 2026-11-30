//! The hub's own OAuth 2.1 authorization server for AI clients (32b): what Claude,
//! ChatGPT, Codex or any MCP client needs to connect to `<public_url>/mcp` with nothing
//! else deployed. The store side is `identity/accounts/oauth/mod.rs`.
//!
//! - `/.well-known/oauth-authorization-server` (RFC 8414) names the endpoints below; the
//!   protected-resource metadata (RFC 9728, `identity/bearer.rs`) names the hub as its server.
//! - `/oauth/register` (RFC 7591): a client registers its redirect URIs. Public clients
//!   only; PKCE S256 is required of every one.
//! - `/oauth/authorize`: a signed-in person sees which client asks and
//!   where it sends them, and approves or refuses. Not signed in: the sign-in page first,
//!   then back here. The approval is a POST from this page alone (`Origin` and
//!   `Sec-Fetch-Site` checked), so another site cannot approve for them.
//! - `/oauth/token`: a code (with its PKCE verifier) or a refresh token for tokens.
//! - `/oauth/revoke` (RFC 7009): ends a token's whole family.
//!
//! Tokens are for this hub's `/mcp` and nothing else (RFC 8707 `resource`); lifetimes are
//! the config's `auth.tokens`, and a connection ends when the session the person chose does.

use axum::{
    Form, Json,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;

pub(crate) use super::authorize::resource_for;
use super::authorize::{Checked, back_to, check, public_url, refuse_page, this_request};
use super::device::device_wait;
use super::{ai_session, consent};
use crate::config::AiSession;
use crate::identity::accounts::oauth::{DevicePoll, Tokens};
use crate::identity::{model::AuthorizeQuery, service::Scopes};
use crate::web::{encode, pages, routes::see_other};
use crate::{AppState, tenancy::web::hosted};

/// RFC 8628's grant type: a terminal polling for the person's approval (`device.rs`).
pub const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// Metadata and token endpoints answer browser-based clients too (an MCP inspector): none
/// of them reads a cookie, so any origin may call them.
pub fn allow_any_origin(response: &mut Response) {
    let headers = response.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("authorization, content-type, mcp-protocol-version"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS"),
    );
}

/// A CORS preflight for the endpoints above.
pub async fn preflight() -> Response {
    let mut response = StatusCode::NO_CONTENT.into_response();
    allow_any_origin(&mut response);
    response
}

pub(crate) fn oauth_error(status: StatusCode, error: &str, description: &str) -> Response {
    let mut response = (
        status,
        Json(json!({ "error": error, "error_description": description })),
    )
        .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    allow_any_origin(&mut response);
    response
}

fn no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    allow_any_origin(&mut response);
    response
}

fn store_failed(error: &devagotchi_contracts::BridgeError) -> Response {
    eprintln!("devagotchi-hub: account store: {}", error.message);
    oauth_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "temporarily_unavailable",
        "the hub could not reach its store; try again",
    )
}

/// RFC 8414: where the hub's endpoints are and what it supports.
pub async fn metadata(State(state): State<AppState>) -> Response {
    if state.passkeys.is_none() {
        return oauth_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "this hub is not an authorization server",
        );
    }
    let base = public_url(&state);
    no_store(
        Json(json!({
            "issuer": base,
            "authorization_endpoint": format!("{base}/oauth/authorize"),
            "token_endpoint": format!("{base}/oauth/token"),
            "registration_endpoint": format!("{base}/oauth/register"),
            "revocation_endpoint": format!("{base}/oauth/revoke"),
            "device_authorization_endpoint": format!("{base}/oauth/device"),
            "response_types_supported": ["code"],
            "grant_types_supported": ["authorization_code", "refresh_token", DEVICE_GRANT],
            "code_challenge_methods_supported": ["S256"],
            "token_endpoint_auth_methods_supported": ["none"],
            "revocation_endpoint_auth_methods_supported": ["none"],
            "scopes_supported": crate::identity::model::supported(),
            "authorization_response_iss_parameter_supported": true,
        }))
        .into_response(),
    )
}

#[derive(Deserialize)]
pub struct Registration {
    #[serde(default)]
    client_name: Option<String>,
    #[serde(default)]
    redirect_uris: Vec<String>,
    #[serde(default)]
    token_endpoint_auth_method: Option<String>,
}

/// RFC 7591: a public client registers its redirect URIs.
pub async fn register(State(state): State<AppState>, body: axum::body::Bytes) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return oauth_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "no authorization server",
        );
    };
    if body.len() > 16 * 1024 {
        return oauth_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "invalid_client_metadata",
            "registration is at most 16 KiB",
        );
    }
    let Ok(asked) = serde_json::from_slice::<Registration>(&body) else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_client_metadata",
            "the body is a JSON client registration",
        );
    };
    if asked
        .token_endpoint_auth_method
        .as_deref()
        .is_some_and(|method| method != "none")
    {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_client_metadata",
            "this hub registers public clients: token_endpoint_auth_method none, with PKCE",
        );
    }
    match hub
        .accounts()
        .register_client(
            asked.client_name.as_deref().unwrap_or(""),
            &asked.redirect_uris,
        )
        .await
    {
        Ok(client) => no_store(
            (
                StatusCode::CREATED,
                Json(json!({
                    "client_id": client.id,
                    "client_id_issued_at": crate::machines::now_secs(),
                    "client_name": client.name,
                    "redirect_uris": client.redirect_uris,
                    "grant_types": ["authorization_code", "refresh_token"],
                    "response_types": ["code"],
                    "token_endpoint_auth_method": "none",
                })),
            )
                .into_response(),
        ),
        Err(error) if error.code.starts_with("invalid_") => {
            oauth_error(StatusCode::BAD_REQUEST, &error.code, &error.message)
        }
        Err(error) => store_failed(&error),
    }
}

/// The approval page: which app, for which account, sending you back where.
pub async fn authorize(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuthorizeQuery>,
) -> Response {
    let checked = match check(&state, &query).await {
        Ok(checked) => checked,
        Err(refused) => return refused.page(),
    };
    let hub = state.passkeys.clone().expect("checked");
    let sign_in = format!("/auth/login?return_to={}", encode(&this_request(&query)));
    // On a hosted hub with `anonymous_connect`, someone with no session gets the same page:
    // Connect makes their account (`hosted.rs`). Otherwise they sign in or up first.
    let anonymous = state.hub.config.multi_tenant() && state.hub.config.live().anonymous_connect;
    let person = match hub.who(&headers).await {
        Ok(Some(person)) => Some(person),
        Ok(None) if anonymous => None,
        Ok(None) => return see_other(&sign_in, &[]),
        Err(()) => return crate::web::routes::unavailable(),
    };
    // Just signed in (or up) for this request: no Connect page; the code goes now, default session.
    if let Some(person) = &person
        && let Some(spent) = super::sign_in::fresh(&hub, &headers, &this_request(&query))
    {
        let (scopes, session) = (checked.scopes.clone(), AiSession::default());
        return approve(
            &state,
            &hub,
            person,
            &checked,
            &scopes,
            session,
            vec![spent],
        )
        .await;
    }
    let Some(origin) = super::passkeys::origin_of(&checked.redirect_uri) else {
        return refuse_page("Its redirect address has no origin.");
    };
    let hidden = |name: &str, value: &str| {
        format!(
            "<input type=\"hidden\" name=\"{name}\" value=\"{}\">",
            pages::escape(value)
        )
    };
    let who = match &person {
        Some(person) => pages::escape(person.name.as_deref().unwrap_or(&person.id)),
        None => format!(
            "your new {} account",
            pages::escape(state.hub.config.site().name())
        ),
    };
    let body = format!(
        "<h1>Connect {app}?</h1>\
<p><strong>{app}</strong> asks to use this hub as <strong>{who}</strong>: what you leave on below, on the machines \
you reach, for as long as you choose here. Then it stops and asks you to sign in again; you can disconnect it sooner.</p>\
<p class=\"meta\">It sends you back to {origin}.</p>\
<form method=\"post\" action=\"/oauth/authorize\">{fields}{switches}{lengths}\
<p><button class=\"button primary\" name=\"decision\" value=\"approve\">Connect</button> \
<button class=\"button\" name=\"decision\" value=\"deny\">Cancel</button></p></form>{new}",
        app = pages::escape(&checked.client.name),
        new = if person.is_none() {
            hosted::new_account_note(&sign_in)
        } else {
            String::new()
        },
        switches = consent::switches(&pages::escape(&checked.client.name), &checked.scopes),
        lengths = ai_session::choices(&pages::escape(&checked.client.name)),
        origin = pages::escape(&origin),
        fields = [
            hidden("client_id", &checked.client.id),
            hidden("redirect_uri", &checked.redirect_uri),
            hidden("code_challenge", &checked.challenge),
            hidden("resource", &checked.resource),
            hidden("scope", &checked.scopes.claim()),
            hidden("state", checked.state.as_deref().unwrap_or("")),
        ]
        .concat(),
    );
    let mut response = pages::html(StatusCode::OK, "Connect an app", &body);
    // The approval redirects to the app: the form may lead there and nowhere else.
    if let Ok(csp) = HeaderValue::from_str(&format!(
        "default-src 'none'; style-src 'self'; form-action 'self' {origin}; frame-ancestors 'none'; base-uri 'none'"
    )) {
        response
            .headers_mut()
            .insert(header::CONTENT_SECURITY_POLICY, csp);
    }
    // Under the pages' `no-referrer`, a browser sends a form POST with `Origin: null`
    // (Fetch, "append a request `Origin` header"), which `decide` refuses as not from this
    // page: Connect never worked in a real browser. `same-origin` keeps the true origin on
    // this page's own POST and still sends nothing to any other site, the client included.
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    response
}

#[derive(Deserialize)]
pub struct Decision {
    client_id: String,
    redirect_uri: String,
    code_challenge: String,
    resource: String,
    scope: String,
    #[serde(default)]
    state: String,
    decision: String,
    session_hours: Option<String>, // `ai_session::FIELD`: refused unless one offered
    /// The switches the person left on (`consent::chosen`), and any other field.
    #[serde(flatten)]
    pub(crate) switches: std::collections::BTreeMap<String, String>,
}

/// The person's answer, from the approval page only. On a hosted hub, Connect from someone
/// with no session makes their account first and signs this browser in to it.
pub async fn decide(
    State(state): State<AppState>,
    headers: HeaderMap,
    extensions: axum::http::Extensions,
    Form(form): Form<Decision>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::web::routes::not_set_up();
    };
    if !hub.from_own_page(&headers) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub's page",
            "Approve a connection on this hub's own page.",
            None,
        );
    }
    let query = AuthorizeQuery {
        response_type: Some("code".into()),
        client_id: Some(form.client_id),
        redirect_uri: Some(form.redirect_uri),
        code_challenge: Some(form.code_challenge),
        code_challenge_method: Some("S256".into()),
        state: (!form.state.is_empty()).then_some(form.state),
        scope: Some(form.scope),
        resource: Some(form.resource),
    };
    let checked = match check(&state, &query).await {
        Ok(checked) => checked,
        Err(refused) => return refused.page(),
    };
    let approve = form.decision == "approve";
    let session = form.session_hours.as_deref().and_then(AiSession::parse);
    let scopes = consent::chosen(&checked.scopes, &form.switches);
    if approve && (session.is_none() || scopes.is_none()) {
        return consent::refused(session.is_none(), &this_request(&query));
    }
    let multi = state.hub.config.multi_tenant();
    let mut cookies = Vec::new();
    let anonymous = multi && state.hub.config.live().anonymous_connect;
    let person = match hub.who(&headers).await {
        Ok(Some(person)) => Some(person),
        // Cancel needs no account.
        Ok(None) if anonymous && !approve => None,
        Ok(None) if anonymous => {
            let address = hosted::client_address(&state, &extensions, &headers);
            match hosted::start(&hub, address, &checked.client.name).await {
                Ok((person, cookie)) => {
                    cookies.push(cookie);
                    Some(person)
                }
                Err(page) => return page,
            }
        }
        Ok(None) => {
            let back = this_request(&query);
            return see_other(&format!("/auth/login?return_to={}", encode(&back)), &[]);
        }
        Err(()) => return crate::web::routes::unavailable(),
    };
    match (approve, session, scopes, &person) {
        (true, Some(session), Some(scopes), Some(person)) => {
            self::approve(&state, &hub, person, &checked, &scopes, session, cookies).await
        }
        _ => {
            let mut params = vec![("error", "access_denied")];
            if let Some(sent) = checked.state.as_deref() {
                params.push(("state", sent));
            }
            see_other(
                &back_to(&checked.redirect_uri, &params, &public_url(&state)),
                &cookies,
            )
        }
    }
}

/// Approved for `person`, with `scopes` (what the person left on), for `session`: the code,
/// back to the app's redirect URI with `state`.
async fn approve(
    state: &AppState,
    hub: &crate::identity::web::passkeys::HubSignIn,
    person: &crate::identity::Subject,
    checked: &Checked,
    scopes: &Scopes,
    session: AiSession,
    cookies: Vec<String>,
) -> Response {
    let code = match hub
        .accounts()
        .issue_code(
            &checked.client.id,
            &person.id,
            &checked.redirect_uri,
            &checked.challenge,
            &checked.resource,
            &scopes.claim(),
            session,
        )
        .await
    {
        Ok(code) => code,
        Err(error) if error.code == "client_limit" => {
            return pages::message(
                StatusCode::FORBIDDEN,
                "Secure your account to connect more apps",
                &error.message,
                Some(("/account#secure", "Secure my account")),
            );
        }
        Err(error) if error.code == "plan_limit" => {
            return pages::message(
                StatusCode::FORBIDDEN,
                &pages::site().messages.access.limit_title,
                &error.message,
                Some(("/account", "Your account")),
            );
        }
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    if let Some(tenant) = &person.tenant {
        let connected = ai_session::connected(&checked.client.name, session);
        let _ = hub
            .accounts()
            .record(tenant, &person.id, "client.connected", &connected)
            .await;
    }
    let mut params = vec![("code", code.as_str())];
    if let Some(sent) = checked.state.as_deref() {
        params.push(("state", sent));
    }
    see_other(
        &back_to(&checked.redirect_uri, &params, &public_url(state)),
        &cookies,
    )
}

#[derive(Deserialize)]
pub struct TokenRequest {
    grant_type: String,
    code: Option<String>,
    redirect_uri: Option<String>,
    client_id: Option<String>,
    code_verifier: Option<String>,
    refresh_token: Option<String>,
    resource: Option<String>,
    device_code: Option<String>,
}

fn tokens_json(tokens: Tokens) -> Response {
    no_store(
        Json(json!({
            "access_token": tokens.access,
            "token_type": "Bearer",
            "expires_in": tokens.expires_in,
            "refresh_token": tokens.refresh,
            "scope": tokens.scope,
        }))
        .into_response(),
    )
}

/// A code or a refresh token for tokens (RFC 6749 §4.1.3, §6).
pub async fn token(State(state): State<AppState>, Form(asked): Form<TokenRequest>) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return oauth_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "no authorization server",
        );
    };
    let Some(client) = asked.client_id.as_deref() else {
        return oauth_error(
            StatusCode::UNAUTHORIZED,
            "invalid_client",
            "client_id is required",
        );
    };
    let resource = asked.resource.as_deref();
    if resource.is_some() && resource_for(&state, resource).is_none() {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_target",
            "this hub issues tokens for its own /mcp only",
        );
    }
    let resource = resource.map(|r| r.trim_end_matches('/'));
    let done = match asked.grant_type.as_str() {
        "authorization_code" => {
            let (Some(code), Some(redirect_uri), Some(verifier)) =
                (&asked.code, &asked.redirect_uri, &asked.code_verifier)
            else {
                return oauth_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_request",
                    "code, redirect_uri and code_verifier are required",
                );
            };
            hub.accounts()
                .exchange_code(code, client, redirect_uri, verifier, resource)
                .await
        }
        "refresh_token" => {
            let Some(refresh) = &asked.refresh_token else {
                return oauth_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_request",
                    "refresh_token is required",
                );
            };
            hub.accounts().refresh(refresh, client, resource).await
        }
        DEVICE_GRANT => {
            let Some(device_code) = &asked.device_code else {
                return oauth_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_request",
                    "device_code is required",
                );
            };
            match hub.accounts().poll_device(device_code, client).await {
                Ok(DevicePoll::Tokens(tokens)) => Ok(tokens),
                Ok(DevicePoll::Waiting(why)) => {
                    return oauth_error(StatusCode::BAD_REQUEST, why, device_wait(why));
                }
                Err(error) => Err(error),
            }
        }
        _ => {
            return oauth_error(
                StatusCode::BAD_REQUEST,
                "unsupported_grant_type",
                "authorization_code, refresh_token or device_code",
            );
        }
    };
    match done {
        Ok(tokens) => tokens_json(tokens),
        Err(error) if error.code == "invalid_grant" || error.code == "account_disabled" => {
            oauth_error(StatusCode::BAD_REQUEST, "invalid_grant", &error.message)
        }
        Err(error) => store_failed(&error),
    }
}

#[derive(Deserialize)]
pub struct Revocation {
    token: String,
}

/// RFC 7009: end a token's family. Unknown tokens answer the same.
pub async fn revoke(State(state): State<AppState>, Form(asked): Form<Revocation>) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return oauth_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "no authorization server",
        );
    };
    match hub.accounts().revoke_token(&asked.token).await {
        Ok(()) => no_store(StatusCode::OK.into_response()),
        Err(error) => store_failed(&error),
    }
}
