//! Input's typed endpoints (`.ai/engine/patterns/api.md`), each declared in [`ENDPOINTS`], served by
//! its handler here and mounted from its declaration. For the page where a person answers an
//! AI's request (`apps/web/src/routes/(space)/input/`, at `model::PAGE_PATH`):
//!
//! - [`INPUT_GET`]: the request, without any secret: what answering does and each question.
//! - [`INPUT_SUBMIT`]: the answers. A secret goes straight to the action's sealed store; the
//!   action's one audit line is written under its own name (`connection_add`), never this
//!   endpoint's, and no answer is in it, in an event or in a log.
//!
//! Who is asking comes from the browser's session, never from the request (G8), from this hub's
//! own pages only; an answer must also carry this hub's origin. A request is read and answered
//! only by the account it was made for (the MCP spec's rule against phishing: a link sent to
//! someone else asks them nothing).

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{InputAnswered, InputSubmit, PAGE_PATH};
use super::service::{self, Inputs};
use crate::AppState;
use crate::engine::system::now_secs;
use crate::identity::{Subject, accounts::Accounts};
use crate::ui::web::{
    encode,
    routes::{Who, who},
};

/// `input_get`: a request for input, as its person reads it.
pub const INPUT_GET: Endpoint = Endpoint {
    name: "input_get",
    method: HttpMethod::Get,
    path: "/api/v1/input/{id}",
    input: Some("InputQuery"),
    output: "InputRequest",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "input_not_yours",
        "input_expired",
        "input_answered",
        "turned_off",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly(
        "a secret: the page where the person answers what an AI asked, signed in as the account it asked for; the AI hands over its link and never reads it",
    ),
    gate: None,
};

/// `input_submit`: the person's answers, a secret straight to the sealed store.
pub const INPUT_SUBMIT: Endpoint = Endpoint {
    name: "input_submit",
    method: HttpMethod::Post,
    path: "/api/v1/input/submit",
    input: Some("InputSubmit"),
    output: "InputAnswered",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "input_not_yours",
        "input_expired",
        "input_answered",
        "input_missing",
        "unknown_service",
        "invalid_name",
        "invalid_key",
        "key_refused",
        "check_failed",
        "service_unreachable",
        "turned_off",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly(
        "a secret: only the person answers, signed in as the account the request was made for; a secret typed here goes to the sealed store, never to an AI",
    ),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[INPUT_GET, INPUT_SUBMIT, super::asks::http::ASKS_LIST];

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

/// The page of request `id`, from this hub's root: where signing in returns to.
fn page_of(id: &str) -> String {
    if service::valid_id(id) {
        format!("{PAGE_PATH}?request={id}")
    } else {
        PAGE_PATH.to_string()
    }
}

/// A refusal of `id`'s page, with what to do next. An action's own refusal keeps its words,
/// which never hold the secret (`connections::service` takes the key out of them).
fn refused(error: &BridgeError, id: &str) -> Response {
    let (status, next) = match error.code.as_str() {
        "input_not_yours" => (
            StatusCode::FORBIDDEN,
            "Type nothing on this page. If your AI gave you this link, sign in as the account it uses and open the link again.",
        ),
        "input_expired" => (
            StatusCode::GONE,
            "Ask your AI to ask again: it gets a new link.",
        ),
        "input_answered" => (
            StatusCode::CONFLICT,
            "Nothing more to do here: your AI sees the answer when it asks.",
        ),
        "input_missing" | "invalid_request" | "unknown_service" | "invalid_name" => (
            StatusCode::BAD_REQUEST,
            "Answer every question, then send again; nothing was kept.",
        ),
        "invalid_key" | "key_refused" => (
            StatusCode::BAD_REQUEST,
            "Check the key and send it again; nothing was kept.",
        ),
        "check_failed" | "service_unreachable" => (
            StatusCode::BAD_GATEWAY,
            "Try again in a moment; nothing was kept.",
        ),
        "turned_off" => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Nothing was kept. The people who run this hub can turn it on again.",
        ),
        "not_found" => (
            StatusCode::NOT_FOUND,
            "Ask the hub's operator where your account is kept.",
        ),
        _ => {
            // A store failure: its code and message, never an answer.
            tracing::error!(target: "hub",
                "input {}: {}: {}",
                page_of(id),
                error.code,
                error.message
            );
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, next)
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store.",
        "Try again in a moment.",
    )
}

/// The person this browser is signed in to, with the store their requests are in and their
/// tenant, asked from this hub's own pages only; an answer (`changing`) must also carry this
/// hub's origin. `id` is the request the page is for, where signing in returns to.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
    id: &str,
) -> Result<(Arc<Accounts>, Subject, String), Box<Response>> {
    let not_from_this_hub = || {
        Box::new(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own page reads or answers a request.",
            &page_of(id),
        ))
    };
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return Err(not_from_this_hub());
    }
    if changing && !crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Err(not_from_this_hub());
    }
    let not_here = || {
        Box::new(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub keeps no accounts of its own, so it asks nobody here.",
            "Ask the hub's operator where your account is kept.",
        ))
    };
    let Some(sign_in) = &state.passkeys else {
        return Err(not_here());
    };
    match who(state, headers).await {
        Who::Person(subject) => match subject.tenant.clone() {
            Some(tenant) => Ok((sign_in.accounts().clone(), subject, tenant)),
            None => Err(not_here()),
        },
        Who::SignedOut => Err(Box::new(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to answer your AI's request.",
            &format!("/auth/login?return_to={}", encode(&page_of(id))),
        ))),
        Who::NotSetUp => Err(not_here()),
        Who::Unavailable => Err(Box::new(unavailable())),
    }
}

/// [`INPUT_GET`]. A read: no audit line.
pub async fn input_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (accounts, subject, tenant) = match person(&state, &headers, false, &id).await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    let request = match Inputs::new(&accounts)
        .open(&subject, &tenant, &id, now_secs())
        .await
    {
        Ok(request) => request,
        Err(error) => return refused(&error, &id),
    };
    match service::kept(&state.hub, &subject, &tenant, &request).await {
        Ok(kept) => answer(service::view(&request, &kept)),
        Err(error) => refused(&error, &id),
    }
}

/// [`INPUT_SUBMIT`]. The action's line in the audit, under the action's name, with the place
/// and target its button and its tool write; the request then answered for its AI.
pub async fn input_submit(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InputSubmit>, JsonRejection>,
) -> Response {
    let (accounts, subject, tenant) = match person(&state, &headers, true, "").await {
        Ok(found) => found,
        Err(refusal) => return *refusal,
    };
    // Never the parser's words: they could quote what was typed.
    let Ok(Json(input)) = input else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "The hub did not understand that answer. The answer is `{id, answers}`.",
            "Reload the page and answer again; nothing was kept.",
        );
    };
    let inputs = Inputs::new(&accounts);
    let request = match inputs.open(&subject, &tenant, &input.id, now_secs()).await {
        Ok(request) => request,
        Err(error) => return refused(&error, &input.id),
    };
    let kept = match service::kept(&state.hub, &subject, &tenant, &request).await {
        Ok(kept) => kept,
        Err(error) => return refused(&error, &input.id),
    };
    if let Err(error) = service::checked(&request, &input.answers, &kept) {
        return refused(&error, &input.id);
    }
    let (place, target) = service::line(&request);
    let finished = service::finish(&state.hub, &subject, &tenant, &request, &input.answers).await;
    let done = match state
        .hub
        .recorded(&subject, &request.action, &place, &target, finished)
        .await
    {
        Ok(rmcp::Json(done)) => done,
        Err(rmcp::Json(error)) => return refused(&error, &input.id),
    };
    // The action is done: a second answer racing this one did the same, so either way the
    // request is answered.
    match inputs.answer(&tenant, &request, &subject.id, &done).await {
        Ok(()) => {}
        Err(error) if error.code == "input_answered" => {}
        Err(error) => return refused(&error, &input.id),
    }
    answer(InputAnswered {
        id: request.id,
        recorded: done.recorded,
        secrets: done.secrets,
    })
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(INPUT_GET.path, get(input_get))
        .route(INPUT_SUBMIT.path, post(input_submit))
        .merge(super::asks::http::routes())
}
