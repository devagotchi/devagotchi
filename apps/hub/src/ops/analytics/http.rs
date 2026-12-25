//! Insights' typed endpoint (`.ai/patterns/api.md`), listed in ops' `ENDPOINTS` and mounted by
//! ops' `routes()`:
//!
//! - [`OPS_INSIGHTS_GET`]: the service's measurements over 7, 30 or 90 days, as Cloud Admin ›
//!   Activity draws them: visits, sign-up milestones and what the spaces used, held to the
//!   display rules (`display`, ADR 0027 point 5): totals only, never a group under five, never
//!   one visitor; each space's own figures only for staff who may read customers
//!   (`customers:read`). Staff with `insights:read` read it.

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use std::collections::BTreeMap;

use super::display::model::{InsightsQuery, InsightsTenant};
use super::display::service::{UsageIn, activity};
use super::report::{self, RANGES, Report};
use crate::AppState;

/// The range when none is asked for.
const DEFAULT_DAYS: i64 = 30;

/// `ops_insights_get`.
pub const OPS_INSIGHTS_GET: Endpoint = Endpoint {
    name: "ops_insights_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/insights",
    input: Some("InsightsQuery"),
    output: "InsightsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("the service's numbers are for the people who run it, in Cloud Admin"),
    gate: None,
};

/// `YYYY-MM-DD` of the day starting at `day` (Unix seconds).
pub(crate) fn date_of(day: i64) -> String {
    let days = day.div_euclid(86_400);
    // Civil from days (Howard Hinnant's algorithm), so no date crate is needed here.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// [`OPS_INSIGHTS_GET`].
pub async fn ops_insights_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<InsightsQuery>, QueryRejection>,
) -> Response {
    let me = match crate::identity::authz::http::allowed(
        &state,
        &headers,
        crate::identity::authz::model::Permission::InsightsRead,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Ok(Query(query)) = query else {
        return super::super::http::refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "days is 7, 30 or 90.",
            "/cloud/insights/overview",
        );
    };
    let days = query.days.unwrap_or(DEFAULT_DAYS);
    if !RANGES.contains(&days) {
        return super::super::http::refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "days is 7, 30 or 90.",
            "/cloud/insights/overview",
        );
    }
    let per_tenant = crate::identity::authz::http::can(
        &state,
        &me.id,
        crate::identity::authz::model::Permission::CustomersRead,
    );
    let now = crate::engine::system::now_secs();
    let today = super::day_of(now);
    let Some(hub) = &state.passkeys else {
        // A hub with no accounts keeps no measurements: an empty answer that says so.
        let plans = BTreeMap::new();
        let usage = UsageIn {
            metered: false,
            rows: &[],
            plans: &plans,
            tenants: None,
        };
        let answer = activity(false, &Report::default(), usage, days, today, 0);
        return ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response();
    };
    let report = match &state.hub.analytics {
        Some(_) => match report::report_with(hub.accounts().store(), days, now, usize::MAX).await {
            Ok(report) => report,
            Err(error) => {
                tracing::error!(target: "hub", "insights: {}", error.message);
                return crate::ui::web::routes::unavailable();
            }
        },
        None => Report::default(),
    };
    let (used, rows) = match crate::commercial::tenancy::operator::http::usage_with_rows(
        &state,
        u32::try_from(days).unwrap_or(30),
    )
    .await
    {
        Ok(found) => found,
        Err(error) => {
            tracing::error!(target: "hub", "insights: usage: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    let plans: BTreeMap<String, String> = used
        .tenants
        .iter()
        .map(|tenant| (tenant.tenant.clone(), tenant.plan.clone()))
        .collect();
    let tenants = per_tenant.then(|| {
        used.tenants
            .iter()
            .map(|tenant| InsightsTenant {
                tenant: tenant.tenant.clone(),
                plan: tenant.plan.clone(),
                calls: tenant.totals.calls,
                failures: tenant.totals.errors,
                ms: tenant.totals.duration_ms,
                top_tools: tenant.top_tools.clone(),
                last_day: tenant.last_day.clone(),
            })
            .collect()
    });
    let usage = UsageIn {
        metered: used.metered,
        rows: &rows,
        plans: &plans,
        tenants,
    };
    let retention = state
        .hub
        .analytics
        .as_ref()
        .map_or(0, |analytics| analytics.retention_days());
    let answer = activity(
        state.hub.analytics.is_some(),
        &report,
        usage,
        days,
        today,
        retention,
    );
    ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(OPS_INSIGHTS_GET.path, get(ops_insights_get))
}

#[cfg(test)]
mod tests {
    use super::date_of;

    #[test]
    fn a_day_is_its_utc_date() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(1_797_120_000), "2026-12-13");
        assert_eq!(date_of(951_782_400), "2000-02-29");
    }
}
