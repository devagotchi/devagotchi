//! Events's typed endpoints (`.ai/patterns/api.md`): each declared once as an `Endpoint`,
//! listed in `ENDPOINTS`, and mounted from its declaration by `routes()`.
//!
//! - [`EVENTS_LIST`]: the signed-in person's events after a cursor (ADR 0008). Who is asking
//!   comes from the browser's session, never from the request.

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::model::EventsListQuery;
use super::service::{Events, LIMIT_DEFAULT, events_list as answered};
use crate::AppState;
use crate::web::routes::{Who, who};

/// `events_list`: the signed-in account's activity.
pub const EVENTS_LIST: Endpoint = Endpoint {
    name: "events_list",
    method: HttpMethod::Get,
    path: "/api/v1/activity",
    input: Some("EventsListQuery"),
    output: "EventsListAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: Ai::Later("sessions-and-events.md E4: the plugin reads the stream through events_since"),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[EVENTS_LIST];

fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

/// [`EVENTS_LIST`].
pub async fn events_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<EventsListQuery>, QueryRejection>,
) -> Response {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read your events.",
            "/home",
        );
    }
    let Ok(Query(query)) = query else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "after is a number, limit 1 to 200.",
            "/home",
        );
    };
    let Some(hub) = &state.passkeys else {
        return refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no accounts of its own.",
            "/",
        );
    };
    let subject = match who(&state, &headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut | Who::NotSetUp => {
            return refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in to see what happened.",
                "/auth/login?return_to=/home",
            );
        }
        Who::Unavailable => return crate::web::routes::unavailable(),
    };
    let Some(tenant) = subject.tenant.as_deref() else {
        return refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This account has no stream.",
            "/home",
        );
    };
    let after = query.after.unwrap_or(0);
    let events = Events::new(hub.accounts().store.clone());
    match events
        .since(
            tenant,
            &subject.id,
            after,
            query.limit.unwrap_or(LIMIT_DEFAULT),
        )
        .await
    {
        Ok(read) => (
            [(header::CACHE_CONTROL, "no-store")],
            Json(answered(read, after)),
        )
            .into_response(),
        Err(error) => {
            tracing::error!(target: "hub", "events: {}", error.message);
            crate::web::routes::unavailable()
        }
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(EVENTS_LIST.path, get(events_list))
}
