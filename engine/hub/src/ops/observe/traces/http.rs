//! `observe_request_get`: one request's trace as a waterfall and its log lines, for Cloud Admin ›
//! Service › A request, for staff with `service:read` through the one gate, then the Service pages'
//! flag. A trace of a customer's request opens only to whoever may open that account's requests
//! (`observe::http::may_open`); to anyone else it is answered as one not kept.

use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use devagotchi_contracts::{Ai, Endpoint, Gate, HttpMethod};

use super::model::{Field, KEPT_FOR, LineView, RequestAnswer, SpanView, Trace};
use crate::AppState;
use crate::authz::model::Permission;
use crate::ops::http::{answer, refuse};
use crate::ops::observe::levels::model::SCREENS;

/// Where a request is shown.
const PAGE: &str = "/cloud/service/request";

pub const OBSERVE_REQUEST_GET: Endpoint = Endpoint {
    name: "observe_request_get",
    method: HttpMethod::Get,
    path: "/api/v1/observe/requests/{id}",
    input: Some("RequestQuery"),
    output: "RequestAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "not_available",
        "invalid_request",
        "request_not_kept",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("a request's trace is for the people who run the service, in Cloud Admin"),
    gate: Some(Gate::flag(SCREENS.key)),
};

fn ms(micros: u64) -> f64 {
    (micros as f64 / 100.0).round() / 10.0
}

fn fields(pairs: Vec<(String, String)>) -> Vec<Field> {
    pairs
        .into_iter()
        .map(|(name, value)| Field { name, value })
        .collect()
}

/// `trace` as the page reads it; its account shown when `shown`.
pub fn answer_of(trace: Trace, shown: bool) -> RequestAnswer {
    RequestAnswer {
        request_id: trace.request_id,
        at: devagotchi_contracts::utc_rfc3339(
            std::time::UNIX_EPOCH + std::time::Duration::from_millis(trace.at_ms),
        ),
        duration_ms: ms(trace.duration_us),
        method: trace.method,
        route: trace.route,
        status: trace.status,
        kept: trace.kept,
        account: trace.account.filter(|_| shown),
        spans: trace
            .spans
            .into_iter()
            .map(|span| SpanView {
                name: span.name,
                kind: span.kind,
                start_ms: ms(span.start_us),
                duration_ms: ms(span.duration_us),
                depth: span.depth,
                fields: fields(span.fields),
                whole: span.whole,
            })
            .collect(),
        lines: trace
            .lines
            .into_iter()
            .map(|line| LineView {
                at_ms: ms(line.at_us),
                level: line.level,
                target: line.target,
                message: line.message,
                fields: fields(line.fields),
            })
            .collect(),
        dropped: trace.dropped,
        kept_hours: u32::try_from(KEPT_FOR / 3600).unwrap_or(72),
    }
}

fn not_kept() -> Response {
    refuse(
        StatusCode::NOT_FOUND,
        "request_not_kept",
        "No request with this id is kept here: it was not kept (most requests are sampled), its 3 days are over, or it is a customer's you may not open.",
        PAGE,
    )
}

/// [`OBSERVE_REQUEST_GET`].
pub async fn observe_request_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    id: Result<Path<String>, PathRejection>,
) -> Response {
    let me = match super::super::http::staff(
        &state,
        &headers,
        &OBSERVE_REQUEST_GET,
        Permission::ServiceRead,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let id = match id {
        Ok(Path(id)) if devagotchi_contracts::valid_request_id(id.trim()) => id.trim().to_string(),
        _ => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "A request id is the x-request-id the hub answered with: letters, digits and dashes.",
                PAGE,
            );
        }
    };
    match super::store::get(state.hub.audit.store(), &id).await {
        Ok(Some(trace)) => {
            if !super::super::http::may_open(&state, &me, trace.account.as_deref()) {
                return not_kept();
            }
            answer(answer_of(trace, true))
        }
        Ok(None) => not_kept(),
        Err(error) => {
            tracing::error!(target: "hub", code = %error.code, "traces: {}", error.message);
            crate::web::routes::unavailable()
        }
    }
}
