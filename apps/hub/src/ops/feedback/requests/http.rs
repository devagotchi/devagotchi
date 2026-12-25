//! The requests' typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Requests: read
//! with `requests:read`, answered and closed with `requests:answer` (`crate::identity::authz`), from this
//! hub's own pages. They are part of the feedback domain's API (`super::super::http::ENDPOINTS`).
//!
//! - [`FEEDBACK_REQUESTS_LIST`]: every request kept, newest first, and whether the hub mails.
//! - [`FEEDBACK_REQUEST_ANSWER`]: staff's answer, emailed to the visitor when they ask for it.
//! - [`FEEDBACK_REQUEST_CLOSE`]: a request closed without an answer.
//!
//! Who asks comes from the session (G8): the owner, or staff whose roles hold the permission;
//! anyone else gets `not_found`. The gate answers before the body is read.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{ADMIN_PATH, RequestAnswer, RequestClose, RequestsAnswer, RequestsChanged};
use super::service::{Requests, notifies};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{allowed, can, refuse};
use crate::identity::authz::model::Permission;

/// Why no AI calls them: a request carries a visitor's name, email and words, read and answered by
/// a person on the staff.
const PEOPLE: Ai = Ai::PersonOnly(
    "a visitor's request carries their name, email and words: a person on the staff reads and answers it",
);

const READS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "request_damaged",
    "issuer_unavailable",
];

const CHANGES: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_reply",
    "too_long",
    "request_not_found",
    "already_settled",
    "no_mail",
    "mail_failed",
    "request_damaged",
    "issuer_unavailable",
];

const fn endpoint(
    name: &'static str,
    method: HttpMethod,
    path: &'static str,
    input: Option<&'static str>,
    output: &'static str,
    refusals: &'static [&'static str],
) -> Endpoint {
    Endpoint {
        name,
        method,
        path,
        input,
        output,
        refusals,
        ai: PEOPLE,
        gate: None,
    }
}

/// `feedback_requests_list`: what Cloud Admin › Requests shows.
pub const FEEDBACK_REQUESTS_LIST: Endpoint = endpoint(
    "feedback_requests_list",
    HttpMethod::Get,
    "/api/v1/feedback/requests",
    None,
    "RequestsAnswer",
    READS,
);
/// `feedback_request_answer`: staff's answer to one request.
pub const FEEDBACK_REQUEST_ANSWER: Endpoint = endpoint(
    "feedback_request_answer",
    HttpMethod::Post,
    "/api/v1/feedback/requests/answer",
    Some("RequestAnswer"),
    "RequestsChanged",
    CHANGES,
);
/// `feedback_request_close`: one request closed without an answer.
pub const FEEDBACK_REQUEST_CLOSE: Endpoint = endpoint(
    "feedback_request_close",
    HttpMethod::Post,
    "/api/v1/feedback/requests/close",
    Some("RequestClose"),
    "RequestsChanged",
    CHANGES,
);

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(FEEDBACK_REQUESTS_LIST.path, get(list))
        .route(FEEDBACK_REQUEST_ANSWER.path, post(answer))
        .route(FEEDBACK_REQUEST_CLOSE.path, post(close))
}

fn ok(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// A refusal of the service's, at the status it means; the store failing as 503.
fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_reply" | "too_long" | "invalid_request" => StatusCode::BAD_REQUEST,
        "request_not_found" => StatusCode::NOT_FOUND,
        "already_settled" | "no_mail" => StatusCode::CONFLICT,
        "mail_failed" => StatusCode::BAD_GATEWAY,
        "request_damaged" => StatusCode::INTERNAL_SERVER_ERROR,
        _ => {
            tracing::error!(target: "hub", code = %error.code, "requests: {}", error.message);
            return refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not reach its store just now. Nothing was changed; try again in a minute.",
                ADMIN_PATH,
            );
        }
    };
    refuse(status, &error.code, &error.message, ADMIN_PATH)
}

fn unavailable() -> Response {
    refused(&BridgeError::new("account_store", "no store of accounts"))
}

/// Every request as `me` reads it, and what they and the hub may do.
async fn read(state: &AppState, me: &Subject) -> Result<RequestsAnswer, BridgeError> {
    let requests =
        Requests::of(state).ok_or_else(|| BridgeError::new("account_store", "no accounts"))?;
    let mail = state.passkeys.as_ref().map(|hub| hub.mail().as_ref());
    Ok(RequestsAnswer {
        requests: requests.list().await?,
        can_answer: can(state, &me.id, Permission::RequestsAnswer),
        mail: mail.is_some_and(|mail| mail.available()),
        notifies: notifies(&state.hub.config, mail),
    })
}

/// [`FEEDBACK_REQUESTS_LIST`].
async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match allowed(&state, &headers, Permission::RequestsRead).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    match read(&state, &me).await {
        Ok(answer) => ok(answer),
        Err(error) => refused(&error),
    }
}

/// The staff member behind a change, from this hub's own page, or the refusal; then their body.
async fn changing<T>(
    state: &AppState,
    headers: &HeaderMap,
    body: Result<Json<T>, JsonRejection>,
) -> Result<(Subject, T), Response> {
    if !crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Answer requests on this hub's own Cloud Admin; nothing was changed.",
            ADMIN_PATH,
        ));
    }
    let me = allowed(state, headers, Permission::RequestsAnswer).await?;
    match body {
        Ok(Json(input)) => Ok((me, input)),
        Err(rejection) => Err(refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            &format!(
                "Send the request's id and what changes, as JSON; nothing was changed. ({})",
                rejection.body_text()
            ),
            ADMIN_PATH,
        )),
    }
}

/// What a change did, and every request as it now stands.
async fn changed(state: &AppState, me: &Subject, done: Result<String, BridgeError>) -> Response {
    let recorded = match done {
        Ok(recorded) => recorded,
        Err(error) => return refused(&error),
    };
    match read(state, me).await {
        Ok(answer) => ok(RequestsChanged { recorded, answer }),
        Err(error) => refused(&error),
    }
}

/// [`FEEDBACK_REQUEST_ANSWER`]: with `mail`, the answer is emailed to the visitor first, and is kept
/// only once it went; the hub must send mail.
async fn answer(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<RequestAnswer>, JsonRejection>,
) -> Response {
    let (me, input) = match changing(&state, &headers, body).await {
        Ok(change) => change,
        Err(refusal) => return refusal,
    };
    let (Some(requests), Some(hub)) = (Requests::of(&state), state.passkeys.clone()) else {
        return unavailable();
    };
    if input.mail && !hub.mail().available() {
        return refused(&BridgeError::new(
            "no_mail",
            "This hub sends no mail yet, so the answer cannot go by email: set up email in Settings › Email, or write to them yourself and note the answer here.",
        ));
    }
    let (config, by) = (state.hub.config.clone(), me.id.clone());
    // Sent and kept together even if the browser goes away.
    let done = tokio::spawn(async move {
        let mail = input.mail.then(|| hub.mail().as_ref());
        let now = crate::engine::system::now_secs();
        requests
            .answer(&config, mail, &by, &input.id, &input.reply, now)
            .await
    })
    .await
    .unwrap_or_else(|_| Err(BridgeError::new("account_store", "the answer stopped")));
    changed(&state, &me, done).await
}

/// [`FEEDBACK_REQUEST_CLOSE`].
async fn close(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<RequestClose>, JsonRejection>,
) -> Response {
    let (me, input) = match changing(&state, &headers, body).await {
        Ok(change) => change,
        Err(refusal) => return refusal,
    };
    let Some(requests) = Requests::of(&state) else {
        return unavailable();
    };
    let done = requests
        .close(&me.id, &input.id, crate::engine::system::now_secs())
        .await;
    changed(&state, &me, done).await
}
