//! `observe_errors_get`: errors and refusals by code and domain over a range, newest first, or one
//! request id's, for Cloud Admin › Service › Errors: staff with `service:read` through the one gate,
//! then the Service pages' flag. A row's request id and account show only where the reader may open
//! that account's requests (`observe::http::may_open`).

use axum::{
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use devagotchi_contracts::{Ai, Endpoint, Gate, HttpMethod};

use super::model::{ErrorsQuery, RANGES};
use crate::AppState;
use crate::authz::model::Permission;
use crate::ops::http::{answer, refuse};
use crate::ops::observe::levels::model::SCREENS;

/// Where errors are shown.
const PAGE: &str = "/cloud/service/errors";

pub const OBSERVE_ERRORS_GET: Endpoint = Endpoint {
    name: "observe_errors_get",
    method: HttpMethod::Get,
    path: "/api/v1/observe/errors",
    input: Some("ErrorsQuery"),
    output: "ErrorsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "not_available",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("the service's errors are for the people who run it, in Cloud Admin"),
    gate: Some(Gate::flag(SCREENS.key)),
};

/// [`OBSERVE_ERRORS_GET`].
pub async fn observe_errors_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<ErrorsQuery>, QueryRejection>,
) -> Response {
    let me = match super::super::http::staff(
        &state,
        &headers,
        &OBSERVE_ERRORS_GET,
        Permission::ServiceRead,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Ok(Query(query)) = query else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "hours is 1, 24 or 168; request is a request id.",
            PAGE,
        );
    };
    let hours = query.hours.unwrap_or(24);
    let request = query
        .request
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty());
    if !RANGES.contains(&hours)
        || request.is_some_and(|id| !devagotchi_contracts::valid_request_id(id))
    {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "hours is 1, 24 or 168; request is a request id (letters, digits and dashes).",
            PAGE,
        );
    }
    let step_ms = match hours {
        1 => 60_000,
        24 => 900_000,
        _ => 3_600_000,
    };
    let now_ms = crate::machines::now_secs() * 1000;
    let opens = |account: Option<&str>| super::super::http::may_open(&state, &me, account);
    match super::service::answer(
        state.hub.audit.store(),
        hours,
        step_ms,
        now_ms,
        request,
        opens,
    )
    .await
    {
        Ok(errors) => answer(errors),
        Err(error) => {
            tracing::error!(target: "hub", code = %error.code, "errors: {}", error.message);
            crate::web::routes::unavailable()
        }
    }
}
