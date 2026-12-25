//! Feedback's typed endpoint (`.ai/engine/patterns/api.md`), declared in [`ENDPOINTS`], served by its
//! handler here and mounted from its declaration:
//!
//! - [`FEEDBACK_GET`]: the draft for the signed-in person, which the feedback page shows. It is
//!   also the MCP tool `give_feedback` (`super::mcp`): the person's page and their AI's tool are
//!   one action. It reads; it sends nothing anywhere.
//!
//! Who is asking comes from the browser's session, never from the request (G8), from this hub's
//! own pages only.

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, AiFacet, Effect, Endpoint, HttpMethod};
use serde_json::json;

use super::model::PAGE_PATH;
use crate::AppState;
use crate::ui::web::{
    encode,
    routes::{Who, who},
};

/// `feedback_get`: the draft the feedback page shows, and the tool `give_feedback` answers.
pub const FEEDBACK_GET: Endpoint = Endpoint {
    name: "feedback_get",
    method: HttpMethod::Get,
    path: "/api/v1/feedback",
    input: None,
    output: "FeedbackDraft",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
        "unavailable",
    ],
    ai: Ai::Tool(AiFacet {
        tool: "give_feedback",
        scope: None,
        effect: Effect::Read,
        anchor: "feedback.page.open",
    }),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`): the
/// feedback page's, and Cloud Admin › Requests' (`super::requests::http`).
pub const ENDPOINTS: &[Endpoint] = &[
    FEEDBACK_GET,
    super::requests::http::FEEDBACK_REQUESTS_LIST,
    super::requests::http::FEEDBACK_REQUEST_ANSWER,
    super::requests::http::FEEDBACK_REQUEST_CLOSE,
];

fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

/// [`FEEDBACK_GET`].
pub async fn feedback_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read your feedback draft.",
            PAGE_PATH,
        );
    }
    let subject = match who(&state, &headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => {
            return refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in to send feedback.",
                &format!("/auth/login?return_to={}", encode(PAGE_PATH)),
            );
        }
        Who::NotSetUp => {
            return refuse(
                StatusCode::NOT_FOUND,
                "not_found",
                "This hub has no browser sign-in, so it has no feedback page.",
                "Ask your AI for give_feedback: it gives the same draft.",
            );
        }
        Who::Unavailable => {
            return refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not check your sign-in just now.",
                "Try again in a moment.",
            );
        }
    };
    let hub = &state.hub;
    match super::service::draft(
        &hub.config,
        hub.audit.store(),
        hub.links.devices(),
        &subject.id,
        std::time::SystemTime::now(),
    )
    .await
    {
        Ok(draft) => ([(header::CACHE_CONTROL, "no-store")], Json(draft)).into_response(),
        Err(error) => {
            tracing::error!(target: "hub", "feedback draft: {}", error.message);
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "The hub could not read what it keeps just now.",
                "Try again in a moment.",
            )
        }
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(FEEDBACK_GET.path, get(feedback_get))
        .merge(super::requests::http::routes())
}
