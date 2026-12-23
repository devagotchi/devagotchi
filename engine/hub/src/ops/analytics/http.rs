//! Insights' typed endpoint (`.ai/patterns/api.md`), listed in ops' `ENDPOINTS` and mounted by
//! ops' `routes()`:
//!
//! - [`OPS_INSIGHTS_GET`]: the operator's analytics report over 7, 30 or 90 days, as Cloud
//!   Admin's Insights draws it. The hub's staff read it; totals only, never one visitor. Behind
//!   the release flag `analytics.dashboards` (`model::DASHBOARDS`): off, `not_available`.

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, Gate, HttpMethod};

use super::report::{self, Counted, RANGES, Report};
use crate::AppState;
use crate::ops::model::{
    InsightsAnswer, InsightsCount, InsightsDay, InsightsFunnel, InsightsQuery, InsightsShare,
};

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
        "not_available",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("the service's numbers are for the people who run it, in Cloud Admin"),
    gate: Some(Gate::flag(super::model::DASHBOARDS.key)),
};

fn count(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

fn counted(rows: &[Counted]) -> Vec<InsightsCount> {
    rows.iter()
        .map(|row| InsightsCount {
            item: row.item.clone(),
            views: count(row.views),
            visitors: count(row.visitors),
        })
        .collect()
}

fn shares(rows: &[(String, i64)]) -> Vec<InsightsShare> {
    rows.iter()
        .map(|(item, n)| InsightsShare {
            item: item.clone(),
            count: count(*n),
        })
        .collect()
}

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

/// The report as Insights reads it.
pub(crate) fn shown(report: &Report, days: i64, retention_days: u32) -> InsightsAnswer {
    let funnel = &report.funnel;
    InsightsAnswer {
        on: true,
        days: count(days),
        retention_days,
        daily: report
            .days
            .iter()
            .map(|(day, views, visitors)| InsightsDay {
                day: date_of(*day),
                views: count(*views),
                visitors: count(*visitors),
            })
            .collect(),
        pages: counted(&report.pages),
        referrers: counted(&report.referrers),
        campaigns: counted(&report.campaigns),
        devices: counted(&report.devices),
        funnel: InsightsFunnel {
            visitors: count(funnel.visitors),
            made: count(funnel.made),
            secured: count(funnel.secured),
            admitted: count(funnel.admitted),
            machine: count(funnel.machine),
            operation: count(funnel.operation),
        },
        clients: shares(&report.clients),
        sign_ins: shares(&report.sign_ins),
        waiting: count(report.waiting),
        active_week: count(report.active_week),
        active_month: count(report.active_month),
    }
}

/// [`OPS_INSIGHTS_GET`].
pub async fn ops_insights_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<InsightsQuery>, QueryRejection>,
) -> Response {
    let me = match crate::authz::http::allowed(
        &state,
        &headers,
        crate::authz::model::Permission::InsightsRead,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    if let Some(refusal) = crate::flags::http::gate(&state, &OPS_INSIGHTS_GET, Some(&me)) {
        return refusal;
    }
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
    let answer = match (&state.hub.analytics, &state.passkeys) {
        (Some(analytics), Some(hub)) => {
            match report::report(hub.accounts().store(), days, crate::machines::now_secs()).await {
                Ok(report) => shown(&report, days, analytics.retention_days()),
                Err(error) => {
                    tracing::error!(target: "hub", "insights: {}", error.message);
                    return crate::web::routes::unavailable();
                }
            }
        }
        // A hub that keeps no measurements: an empty answer that says so.
        _ => InsightsAnswer {
            on: false,
            ..shown(&Report::default(), days, 0)
        },
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(OPS_INSIGHTS_GET.path, get(ops_insights_get))
}

#[cfg(test)]
mod tests {
    use super::{date_of, shown};
    use crate::ops::analytics::report::{Counted, Funnel, Report};

    #[test]
    fn a_day_is_its_utc_date() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(1_797_120_000), "2026-12-13");
        assert_eq!(date_of(951_782_400), "2000-02-29");
    }

    #[test]
    fn the_report_reads_as_insights_never_negative() {
        let report = Report {
            days: vec![(1_797_033_600, 12, 5), (1_797_120_000, -1, 3)],
            pages: vec![Counted {
                item: "/".into(),
                views: 9,
                visitors: 4,
            }],
            funnel: Funnel {
                visitors: 5,
                made: 2,
                secured: 1,
                admitted: 1,
                machine: 1,
                operation: 0,
            },
            clients: vec![("Claude".into(), 2)],
            waiting: 1,
            active_week: 1,
            active_month: 2,
            ..Report::default()
        };
        let shown = shown(&report, 7, 30);
        assert!(shown.on);
        assert_eq!(shown.daily[0].day, "2026-12-12");
        assert_eq!(shown.daily[1].views, 0);
        assert_eq!(shown.pages[0].item, "/");
        assert_eq!(shown.funnel.made, 2);
        assert_eq!(shown.clients[0].count, 2);
        assert_eq!(
            (
                shown.waiting,
                shown.active_week,
                shown.active_month,
                shown.retention_days
            ),
            (1, 1, 2, 30)
        );
    }
}
