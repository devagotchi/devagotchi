//! `observe_health_get`: the service's health over the last hour, day or week, and its objectives
//! over 28 days, from the hub's own measurements, for Cloud Admin › Service › Health: staff with
//! `service:read` through the one gate, then the Service pages' flag.

use axum::{
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use devagotchi_contracts::{Ai, Endpoint, Gate, HttpMethod};

use super::health::service::{Steps, measures, objectives};
use super::model::{Dropped, HealthAnswer, HealthQuery, RANGES};
use crate::AppState;
use crate::authz::model::Permission;
use crate::ops::http::{answer, refuse};
use crate::ops::observe::levels::model::SCREENS;
use crate::ops::observe::model as names;

/// Where health is shown.
const PAGE: &str = "/cloud/service/health";
/// The objectives' window, in seconds.
const WINDOW: i64 = 28 * 86_400;

pub const OBSERVE_HEALTH_GET: Endpoint = Endpoint {
    name: "observe_health_get",
    method: HttpMethod::Get,
    path: "/api/v1/observe/health",
    input: Some("HealthQuery"),
    output: "HealthAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "not_available",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("the service's health is for the people who run it, in Cloud Admin"),
    gate: Some(Gate::flag(SCREENS.key)),
};

fn count(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// [`OBSERVE_HEALTH_GET`].
pub async fn observe_health_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<HealthQuery>, QueryRejection>,
) -> Response {
    if let Err(refusal) = super::super::http::staff(
        &state,
        &headers,
        &OBSERVE_HEALTH_GET,
        Permission::ServiceRead,
    )
    .await
    {
        return refusal;
    }
    let hours = match query {
        Ok(Query(query)) => query.hours.unwrap_or(24),
        Err(_) => 0,
    };
    if !RANGES.contains(&hours) {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "hours is 1, 24 or 168.",
            PAGE,
        );
    }
    let now = crate::store::secs(crate::machines::now_secs());
    let step = match hours {
        1 => 60,
        24 => 900,
        _ => 3600,
    };
    let steps = Steps::before(now, hours, step);
    let store = state.hub.audit.store();
    let view = super::service::range(
        store,
        steps.first,
        steps.end(),
        &names::HEALTH,
        hours <= 24,
        now - 180,
    )
    .await;
    let window = super::service::range(
        store,
        now - WINDOW,
        now + 60,
        &[names::HTTP_SERVER, names::MCP_TOOL],
        false,
        now,
    )
    .await;
    match (view, window) {
        (Ok((rows, processes)), Ok((window, _))) => {
            let mut measured = measures(&rows, steps);
            measured.process.processes = u32::try_from(processes).unwrap_or(u32::MAX);
            answer(HealthAnswer {
                hours,
                step_seconds: u32::try_from(step).unwrap_or(60),
                since: measured.since,
                now: super::model::rfc3339(u64::try_from(now).unwrap_or_default()),
                requests: measured.requests,
                timeline: measured.timeline,
                routes: measured.routes,
                tools: measured.tools,
                objectives: objectives(&window, now - WINDOW, now - 3600),
                database: measured.database,
                outside: measured.outside,
                process: measured.process,
                build: crate::ops::diagnostics::BUILD.into(),
                channel: crate::ops::diagnostics::channel().into(),
                dropped: Dropped {
                    minutes: count(super::service::dropped()),
                    errors: count(crate::ops::observe::errors::service::dropped()),
                    traces: count(crate::ops::observe::traces::service::dropped()),
                },
            })
        }
        (Err(error), _) | (_, Err(error)) => {
            tracing::error!(target: "hub", code = %error.code, "health: {}", error.message);
            crate::web::routes::unavailable()
        }
    }
}
