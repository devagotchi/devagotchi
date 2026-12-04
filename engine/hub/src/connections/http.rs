//! Connections' typed endpoints (`.ai/patterns/api.md`), each declared in [`ENDPOINTS`],
//! served by its handler here and mounted from its declaration.
//!
//! - [`CONNECTIONS_CALL`]: an app's server code (a Lovable server function or Edge Function,
//!   any backend) calls one of its account's connections through the hub, with an API key
//!   that names that connection (`KeyLimits::connection`). The same call as `connection_call`
//!   (`Connections::call`), the same answer with the key taken out, one audit line.
//!
//! The call takes an API key and nothing else: a browser's session is never a credential
//! here, and the hub answers no CORS preflight, so a page on another site cannot call it
//! (connections gateway X3: server to server).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use devagotchi_contracts::{BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{ADD_PATH, CALL_PATH, CallIn, KEYS_PATH};
use crate::AppState;

/// `connections_call`: one call through a connection, by an app's server code with an API key
/// that names the connection.
pub const CONNECTIONS_CALL: Endpoint = Endpoint {
    name: "connections_call",
    method: HttpMethod::Post,
    path: CALL_PATH,
    input: Some("CallIn"),
    output: "CallAnswer",
    refusals: &[
        "not_offered",
        "key_required",
        "key_limited",
        "invalid_request",
        "not_found",
        "invalid",
        "connection_key",
        "service_unreachable",
        "issuer_unavailable",
    ],
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[CONNECTIONS_CALL];

/// A refusal as a client reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store.",
        "Try again in a moment.",
    )
}

/// The bearer token of `Authorization: Bearer <token>`, if the request carries one.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| token.trim())
        .filter(|token| !token.is_empty())
}

/// A call refused after the key was checked, with its status and what to do next.
fn call_refused(error: &BridgeError) -> Response {
    let (status, next) = match error.code.as_str() {
        "key_limited" => (
            StatusCode::FORBIDDEN,
            format!("Make a key that names this connection on {KEYS_PATH}, and call with it."),
        ),
        "not_found" => (
            StatusCode::NOT_FOUND,
            format!("Check the connection's name on {ADD_PATH}, or add it there."),
        ),
        "invalid" => (
            StatusCode::BAD_REQUEST,
            "Send a method, a path on the service and a JSON body, as the service's API says."
                .to_string(),
        ),
        "connection_key" => (
            StatusCode::CONFLICT,
            format!("Add the connection again on {ADD_PATH} with a working key."),
        ),
        "service_unreachable" => (
            StatusCode::BAD_GATEWAY,
            "Try again in a moment; the service did not answer the hub.".to_string(),
        ),
        _ => {
            eprintln!("devagotchi-hub: connections: {}", error.message);
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, &next)
}

/// [`CONNECTIONS_CALL`].
pub async fn connections_call(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<CallIn>, JsonRejection>,
) -> Response {
    let Some(connections) = state.hub.connections.clone() else {
        return refuse(
            StatusCode::NOT_FOUND,
            "not_offered",
            "This hub keeps no accounts, so it holds no connections.",
            "Call the hub that holds your account's connections.",
        );
    };
    // The key is the one credential: a session cookie, from any site, never is.
    let Some(token) = bearer(&headers) else {
        return refuse(
            StatusCode::UNAUTHORIZED,
            "key_required",
            "Call with an API key in the header Authorization: Bearer <key>, from your app's server code.",
            KEYS_PATH,
        );
    };
    let (subject, limits) = match connections.accounts().verify_key(token).await {
        Ok(Some(found)) => found,
        Ok(None) => {
            return refuse(
                StatusCode::UNAUTHORIZED,
                "key_required",
                "This API key is unknown, revoked or past its time.",
                KEYS_PATH,
            );
        }
        Err(error) => {
            eprintln!("devagotchi-hub: connections: an API key: {}", error.message);
            return unavailable();
        }
    };
    let input = match input {
        Ok(Json(input)) => input,
        Err(rejection) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &format!(
                    "{} The call is `{{connection, method, path, query, body}}`.",
                    rejection.body_text()
                ),
                "Send the call as JSON, as connection_call takes it.",
            );
        }
    };
    let result = match (limits.connection(&input.connection), &subject.tenant) {
        (Some(why), _) => Err(BridgeError::new("key_limited", why)),
        (None, None) => Err(BridgeError::new(
            "not_offered",
            "connections belong to an account",
        )),
        (None, Some(tenant)) => connections.call(tenant, &input).await,
    };
    // One audit line, as `connection_call` writes it, with the key that called leading the
    // target: the connection is the place; the method, path and the service's status follow.
    let method = input.method.to_ascii_uppercase();
    let what = match &result {
        Ok(called) => format!("{}: {method} {} {}", limits.id, input.path, called.status),
        Err(_) => format!("{}: {method} {}", limits.id, input.path),
    };
    match state
        .hub
        .recorded(
            &subject,
            CONNECTIONS_CALL.name,
            &input.connection,
            &what,
            result,
        )
        .await
    {
        Ok(rmcp::Json(called)) => answer(called),
        Err(rmcp::Json(error)) if error.code == "not_offered" => refuse(
            StatusCode::NOT_FOUND,
            "not_offered",
            &error.message,
            "Call the hub that holds your account's connections.",
        ),
        Err(rmcp::Json(error)) => call_refused(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(CONNECTIONS_CALL.path, post(connections_call))
}
