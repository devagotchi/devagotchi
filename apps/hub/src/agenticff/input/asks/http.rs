//! The asks' typed endpoint (`.ai/engine/patterns/api.md`), listed in input's `ENDPOINTS` and mounted
//! by input's `routes()`:
//!
//! - [`ASKS_LIST`]: everything waiting for the signed-in person, each with its one page.
//!
//! Who is asking comes from the browser's session, never from the request.

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use crate::AppState;
use crate::ui::web::routes::{Who, who};

/// The page that lists every ask (`apps/web/src/routes/(space)/asks/`).
pub const ASKS_PAGE: &str = "/asks";

/// `asks_list`.
pub const ASKS_LIST: Endpoint = Endpoint {
    name: "asks_list",
    method: HttpMethod::Get,
    path: "/api/v1/asks",
    input: None,
    output: "AsksAnswer",
    refusals: &[
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly(
        "what waits for the person is answered by the person, never by an AI for them",
    ),
    gate: None,
};

fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

/// [`ASKS_LIST`].
pub async fn asks_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read what waits for you.",
            ASKS_PAGE,
        );
    }
    match who(&state, &headers).await {
        Who::Person(subject) => {
            let answer = super::of(&state, &subject).await;
            ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
        }
        Who::SignedOut | Who::NotSetUp => refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see what waits for you.",
            &format!("/auth/login?return_to={ASKS_PAGE}"),
        ),
        Who::Unavailable => refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "issuer_unavailable",
            "The hub could not reach its store.",
            "Try again in a moment.",
        ),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(ASKS_LIST.path, get(asks_list))
}
