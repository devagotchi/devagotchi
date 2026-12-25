//! Dev stats and the export, on the typed API (`.ai/patterns/api.md`), for `/ops/calls`:
//!
//! - [`OPS_DEV_STATS_GET`]: whether the person has dev stats on, and the hub's build and channel.
//! - [`OPS_DEV_STATS_SET`]: switch it on for 24 hours, or off.
//! - [`OPS_DIAGNOSTICS_EXPORT`]: one redacted bundle of the person's calls, the hub's log lines
//!   of them and the browser's own buffer; kept 7 days for `diagnostics_get`.
//!
//! Who is asking comes from the browser's session (`ops::http::person`), never the request.

use std::time::SystemTime;

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use base64::Engine;
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::{Asked, BUILD, DEV_STATS_FOR, channel};
use crate::AppState;
use crate::ops::http::{REFUSALS, answer, person, refuse};
use crate::ops::model::{CALLS_PATH, DevStats, DevStatsSet, DiagnosticsExport, DiagnosticsMade};

/// `ops_dev_stats_get`.
pub const OPS_DEV_STATS_GET: Endpoint = Endpoint {
    name: "ops_dev_stats_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/dev-stats",
    input: None,
    output: "DevStats",
    refusals: REFUSALS,
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may read whether dev stats are on; no tool does yet",
    ),
    gate: None,
};

/// `ops_dev_stats_set`.
pub const OPS_DEV_STATS_SET: Endpoint = Endpoint {
    name: "ops_dev_stats_set",
    method: HttpMethod::Post,
    path: "/api/v1/ops/dev-stats",
    input: Some("DevStatsSet"),
    output: "DevStats",
    refusals: REFUSALS,
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may switch dev stats on to trace a problem; no tool does yet",
    ),
    gate: None,
};

/// `ops_diagnostics_export`.
pub const OPS_DIAGNOSTICS_EXPORT: Endpoint = Endpoint {
    name: "ops_diagnostics_export",
    method: HttpMethod::Post,
    path: "/api/v1/ops/diagnostics",
    input: Some("DiagnosticsExport"),
    output: "DiagnosticsMade",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "issuer_unavailable",
        "export_failed",
    ],
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may make a bundle for `diagnostics_get`, without the browser's buffer; no tool does yet",
    ),
    gate: None,
};

/// The person's dev stats, and the hub's build, as `now` finds them.
pub fn dev_stats(state: &AppState, subject: &str, now: SystemTime) -> DevStats {
    let until = state.hub.audit.diagnostics.dev_stats_until(subject, now);
    DevStats {
        on: until.is_some(),
        by_staff: until.as_ref().is_some_and(|(_, by)| by != subject),
        until: until.map(|(until, _)| devagotchi_contracts::utc_rfc3339(until)),
        hours: u32::try_from(DEV_STATS_FOR.as_secs() / 3600).unwrap_or(24),
        build: BUILD.into(),
        channel: channel().into(),
    }
}

/// [`OPS_DEV_STATS_GET`].
pub async fn ops_dev_stats_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match person(&state, &headers).await {
        Ok(subject) => answer(dev_stats(&state, &subject.id, SystemTime::now())),
        Err(refusal) => refusal,
    }
}

/// [`OPS_DEV_STATS_SET`].
pub async fn ops_dev_stats_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DevStatsSet>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Ok(Json(set)) = input else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send {\"on\": true} or {\"on\": false}.",
            CALLS_PATH,
        );
    };
    let now = SystemTime::now();
    let at = crate::engine::system::now_secs();
    let seconds = set.on.then_some(DEV_STATS_FOR.as_secs());
    let levels = &state.hub.audit.diagnostics.levels;
    match levels
        .set(
            &subject.id,
            2,
            Some(&subject.id),
            subject.tenant.as_deref(),
            seconds,
            at,
        )
        .await
    {
        Ok(_) | Err(crate::ops::observe::levels::service::Refused::NotOn) => {}
        Err(crate::ops::observe::levels::service::Refused::TooLong(_)) => {}
        Err(crate::ops::observe::levels::service::Refused::Store(error)) => {
            tracing::error!(target: "hub", code = %error.code, "dev stats: {}", error.message);
            return refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not switch dev stats just now; try again.",
                CALLS_PATH,
            );
        }
    }
    tracing::info!(target: "hub", on = set.on, "dev stats switched");
    answer(dev_stats(&state, &subject.id, now))
}

/// [`OPS_DIAGNOSTICS_EXPORT`].
pub async fn ops_diagnostics_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DiagnosticsExport>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Ok(Json(asked)) = input else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send {\"hours\": 24, \"client\": [], \"user_agent\": \"...\"}; every field may be left out.",
            CALLS_PATH,
        );
    };
    let hours = u64::from(asked.hours.unwrap_or(24));
    if !(1..=168).contains(&hours) {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "hours is 1 to 168.",
            CALLS_PATH,
        );
    }
    let calls = state.hub.audit.details_of(&subject.id);
    let made = state.hub.audit.diagnostics.make(
        &subject.id,
        &calls,
        Asked {
            hours,
            client: asked.client,
            user_agent: asked.user_agent,
            operator: state.hub.config.is_owner(&subject.id),
        },
        SystemTime::now(),
    );
    match made {
        Ok(kept) => {
            tracing::info!(target: "hub", bundle = kept.id.as_str(), bytes = kept.bytes.len() as u64, redacted = kept.redacted, "diagnostics exported");
            answer(DiagnosticsMade {
                id: kept.id,
                name: kept.name,
                bytes: kept.bytes.len() as u64,
                redacted: kept.redacted,
                dropped_lines: kept.dropped_lines,
                zip_base64: base64::engine::general_purpose::STANDARD.encode(kept.bytes.as_slice()),
            })
        }
        Err(why) => refuse(
            StatusCode::INTERNAL_SERVER_ERROR,
            "export_failed",
            &format!("The bundle could not be made: {why}"),
            "Try again; if it fails again, run `devagotchi diag export` on the hub's host.",
        ),
    }
}
