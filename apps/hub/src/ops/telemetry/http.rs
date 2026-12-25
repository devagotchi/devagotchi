//! `POST /api/v1/telemetry/reports` on a hub that receives (`telemetry.receive`, the project's
//! own): a report that checks out (`model::Report::check`) is kept by its id, a repeat
//! replacing it. Anything else is refused whole. The sender's address is never read into a
//! row: it is held in this process's memory for at most an hour, only to limit how many
//! reports one address may send ([`PER_ADDRESS_PER_HOUR`]). Any other hub answers 404, as for
//! an unknown path.
//!
//! [`OPS_TELEMETRY_INSTALL_RESET`]: the owner's reset of this install's random id, for staff
//! holding `settings:manage`, on the hub's audit chain.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, OnceLock};

use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{Extensions, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};

use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::{DAY, model::Report, store};
use crate::AppState;

/// `ops_telemetry_install_reset`: a new random install id for every report made from now on.
pub const OPS_TELEMETRY_INSTALL_RESET: Endpoint = Endpoint {
    name: "ops_telemetry_install_reset",
    method: HttpMethod::Post,
    path: "/api/v1/ops/telemetry/install/reset",
    input: None,
    output: "InstallId",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("the install's id is its owner's to replace, on the telemetry page"),
    gate: None,
};

pub async fn ops_telemetry_install_reset(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let subject = match crate::identity::authz::http::allowed(
        &state,
        &headers,
        crate::identity::authz::model::Permission::SettingsManage,
    )
    .await
    {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let now = crate::engine::system::now_secs();
    match super::service::reset_install(&state.hub.audit, &subject.id, "api", now).await {
        Ok(id) => crate::ops::http::answer(super::model::InstallId { id }),
        Err(error) => {
            tracing::error!(target: "hub", code = %error.code, "telemetry: the install id was not replaced: {}", error.message);
            crate::ui::web::routes::unavailable()
        }
    }
}

/// The largest report taken.
pub const MOST_BYTES: usize = 64 * 1024;
/// Reports one address may send in an hour: a hub sends one a day, and a few retries.
pub const PER_ADDRESS_PER_HOUR: u32 = 30;

/// Reports sent this hour, by address: in memory only, forgotten when the hour turns.
fn sent_this_hour() -> &'static Mutex<(u64, HashMap<IpAddr, u32>)> {
    static SENT: OnceLock<Mutex<(u64, HashMap<IpAddr, u32>)>> = OnceLock::new();
    SENT.get_or_init(Default::default)
}

/// Whether `address` may send another report in the hour `now` is in.
fn may_send(address: IpAddr, now: u64) -> bool {
    let hour = now / 3600;
    let mut sent = sent_this_hour()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if sent.0 != hour {
        *sent = (hour, HashMap::new());
    }
    let count = sent.1.entry(address).or_default();
    *count += 1;
    *count <= PER_ADDRESS_PER_HOUR
}

fn refused(status: StatusCode, why: &str) -> Response {
    (status, Json(serde_json::json!({ "error": why }))).into_response()
}

pub(crate) async fn take(
    State(state): State<AppState>,
    extensions: Extensions,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !state.hub.config.telemetry.receive {
        return StatusCode::NOT_FOUND.into_response();
    }
    let now = crate::engine::system::now_secs();
    let address =
        crate::commercial::tenancy::web::hosted::client_address(&state, &extensions, &headers);
    if !may_send(address, now) {
        return refused(
            StatusCode::TOO_MANY_REQUESTS,
            "too many reports from here this hour",
        );
    }
    if body.len() > MOST_BYTES {
        return refused(StatusCode::PAYLOAD_TOO_LARGE, "a report is at most 64 KiB");
    }
    let report: Report = match super::model::parse(&body) {
        Ok(report) => report,
        Err(why) => return refused(StatusCode::BAD_REQUEST, &why),
    };
    // A day more than a week off today is not one a hub sends.
    let today = super::day_of(now);
    let week_ago = super::day_of(now.saturating_sub(8 * DAY));
    if report.day.as_str() > today.as_str() || report.day.as_str() < week_ago.as_str() {
        return refused(StatusCode::BAD_REQUEST, "day is outside the last week");
    }
    let kept = serde_json::to_string(&report).unwrap_or_default();
    let taken = store::Taken {
        id: &report.envelope.id,
        day: &report.day,
        install: report.envelope.hub.as_deref().unwrap_or_default(),
        body: &kept,
    };
    match store::receive(state.hub.audit.store(), &taken, now).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => {
            tracing::error!(target: "hub",
                "telemetry: a report not kept: {}",
                error.message
            );
            refused(StatusCode::SERVICE_UNAVAILABLE, "try again later")
        }
    }
}

/// The totals of the reports received from `days` ago: reports (one per hub and day), and
/// sums by edition, build, platform, client, plugin and tool.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Totals {
    pub reports: u64,
    pub by_day: std::collections::BTreeMap<String, u64>,
    pub editions: std::collections::BTreeMap<String, u64>,
    pub builds: std::collections::BTreeMap<String, u64>,
    pub hub_platforms: std::collections::BTreeMap<String, u64>,
    pub machines: std::collections::BTreeMap<String, u64>,
    pub clients: std::collections::BTreeMap<String, u64>,
    pub plugins: std::collections::BTreeMap<String, u64>,
    pub tools: std::collections::BTreeMap<String, (u64, u64)>,
}

/// Add up the reports kept (each a day and its body).
pub fn totals(received: &[(String, String)]) -> Totals {
    let mut totals = Totals::default();
    for (day, body) in received {
        let Ok(report) = serde_json::from_str::<Report>(body) else {
            continue;
        };
        totals.reports += 1;
        *totals.by_day.entry(day.clone()).or_default() += 1;
        *totals
            .editions
            .entry(report.edition().to_string())
            .or_default() += 1;
        *totals
            .builds
            .entry(report.envelope.build.clone().unwrap_or_default())
            .or_default() += 1;
        *totals
            .hub_platforms
            .entry(format!("{}-{}", report.host.os, report.host.arch))
            .or_default() += 1;
        for (map, from) in [
            (&mut totals.machines, report.machines),
            (&mut totals.clients, report.clients),
            (&mut totals.plugins, report.plugins),
        ] {
            for (key, count) in from {
                *map.entry(key).or_default() += count;
            }
        }
        for calls in report.calls {
            let entry = totals.tools.entry(calls.tool).or_default();
            entry.0 += calls.count;
            if calls.outcome != "ok" {
                entry.1 += calls.count;
            }
        }
    }
    totals
}
