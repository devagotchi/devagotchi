//! `/operator/analytics`: what a hosted hub counted for its operator (`crate::ops::analytics`),
//! and `/operator/analytics.csv`, the daily totals behind it (increment 67).
//!
//! - Staff holding `insights:read` see it, signed in on a hosted hub; anyone else, and any
//!   other hub, gets the empty 404 an unknown path gets.
//! - A range of 7, 30 or 90 days, as plain links. Traffic: visitors and page views per
//!   day as an inline SVG chart (each day's numbers in its tooltip) with the same numbers
//!   in a table, the top pages, referrers and campaigns, and the device split. The funnel:
//!   visitors, then the accounts made in the range and how far they got, with the rate
//!   from each step to the next. Accounts: by AI app and by sign-in, who waits now, and
//!   who ran a command in the last 7 and 30 days.
//! - Server-rendered, no script, nothing from anywhere else; colours and fonts are the
//!   site's tokens through `hub.css`, in light and dark. Every word is the site's
//!   (`content/messages.json` `analytics`).

use axum::{
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use crate::{
    AppState,
    machines::now_secs,
    ops::analytics::{
        funnel::FAMILIES,
        report::{self, Counted, Funnel, RANGES, Report, iso_day},
        visit::DEVICES,
    },
    site::{Ctx, Site},
};
use crate::{
    authz::model::Permission,
    tenancy::web::operator::hidden,
    web::pages::{self, escape},
};

/// Staff holding `insights:read` see the measurements; anyone else gets an unknown path's 404.
async fn may_read_insights(state: &AppState, headers: &HeaderMap) -> bool {
    crate::authz::http::staff(state, headers)
        .await
        .is_some_and(|me| crate::authz::http::can(state, &me.id, Permission::InsightsRead))
}

mod accounts;
mod chart;
mod funnel;
mod traffic;

use accounts::accounts;
use funnel::funnel;
use traffic::traffic;

/// The range shown when none (or another) is asked for.
const DEFAULT_DAYS: i64 = 30;

#[derive(Deserialize)]
pub struct Range {
    #[serde(default)]
    days: Option<String>,
}

/// The range asked for: one of [`RANGES`], else [`DEFAULT_DAYS`].
fn days(range: &Range) -> i64 {
    range
        .days
        .as_deref()
        .and_then(|days| days.parse().ok())
        .filter(|days| RANGES.contains(days))
        .unwrap_or(DEFAULT_DAYS)
}

pub async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(range): Query<Range>,
) -> Response {
    if !may_read_insights(&state, &headers).await {
        return hidden();
    }
    let Some(hub) = &state.passkeys else {
        return hidden();
    };
    let site = pages::site();
    let copy = &site.messages.analytics;
    let ctx = || Ctx::new(&site);
    let Some(analytics) = &state.hub.analytics else {
        return pages::html(
            StatusCode::OK,
            &copy.title,
            &format!(
                "<h1>{}</h1><p class=\"note\" id=\"off\">{}</p>",
                escape(&copy.title),
                ctx().inline(&copy.off)
            ),
        );
    };
    let head = format!(
        "<h1>{}</h1><p class=\"meta\">{}</p>",
        escape(&copy.title),
        ctx().inline(&copy.intro)
    );
    let days = days(&range);
    let report = match report::report(hub.accounts().store(), days, now_secs()).await {
        Ok(report) => report,
        Err(error) => {
            tracing::error!(target: "hub", "analytics: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    let mut kept = ctx()
        .with("days", analytics.retention_days().to_string())
        .inline(&copy.kept);
    if analytics.dropped() > 0 {
        kept.push(' ');
        kept.push_str(
            &ctx()
                .with("n", analytics.dropped().to_string())
                .inline(&copy.dropped),
        );
    }
    let body = format!(
        "{head}{}<p class=\"meta\">{kept}</p><div class=\"report\">{}{}{}</div>",
        range_nav(&site, days),
        traffic(&site, &report, days),
        funnel(&site, &report.funnel, days),
        accounts(&site, &report),
    );
    pages::html(StatusCode::OK, &copy.title, &body)
}

/// `GET /operator/analytics.csv?days=N`: the daily totals of the range, as a file.
pub async fn csv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(range): Query<Range>,
) -> Response {
    if !may_read_insights(&state, &headers).await {
        return hidden();
    }
    let Some(hub) = &state.passkeys else {
        return hidden();
    };
    let days = days(&range);
    let now = now_secs();
    let text = match report::csv(hub.accounts().store(), days, now).await {
        Ok(text) => text,
        Err(error) => {
            tracing::error!(target: "hub", "analytics: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    let name = format!(
        "attachment; filename=\"analytics-{}-to-{}.csv\"",
        iso_day(report::start_of(days, now)),
        iso_day(report::start_of(1, now))
    );
    let mut response = (StatusCode::OK, text).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    if let Ok(value) = HeaderValue::from_str(&name) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// The range links and the export.
fn range_nav(site: &Site, days: i64) -> String {
    let copy = &site.messages.analytics;
    let links: String = RANGES
        .iter()
        .map(|n| {
            let label = escape(
                &Ctx::new(site)
                    .with("n", n.to_string())
                    .plain(&copy.range_days),
            );
            if *n == days {
                format!(
                    "<a href=\"/operator/analytics?days={n}\" aria-current=\"page\">{label}</a>"
                )
            } else {
                format!("<a href=\"/operator/analytics?days={n}\">{label}</a>")
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<nav class=\"range\" aria-label=\"{range}\"><span>{range}</span> {links}</nav>\
<p><a class=\"button\" id=\"export\" href=\"/operator/analytics.csv?days={days}\" download>{}</a></p>",
        escape(&copy.export),
        range = escape(&copy.range),
    )
}

/// A table with `head` (column names) and `rows` (cells, escaped already).
fn table(head: &[&str], rows: &[Vec<String>]) -> String {
    let head: String = head
        .iter()
        .map(|name| format!("<th scope=\"col\">{}</th>", escape(name)))
        .collect();
    let rows: String = rows
        .iter()
        .map(|cells| {
            let cells: String = cells
                .iter()
                .enumerate()
                .map(|(i, cell)| {
                    if i == 0 {
                        format!("<th scope=\"row\">{cell}</th>")
                    } else {
                        format!("<td class=\"n\">{cell}</td>")
                    }
                })
                .collect();
            format!("<tr>{cells}</tr>")
        })
        .collect();
    format!("<table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table>")
}

/// A titled part: its heading, then `content`, or the empty note when there is none.
fn part(id: &str, title: &str, content: Option<String>, none: &str) -> String {
    format!(
        "<section id=\"{id}\" aria-labelledby=\"{id}-title\"><h3 id=\"{id}-title\">{}</h3>{}</section>",
        escape(title),
        content.unwrap_or_else(|| format!("<p class=\"empty\">{}</p>", escape(none)))
    )
}

fn counted(list: &[Counted], label: impl Fn(&str) -> String) -> Vec<Vec<String>> {
    list.iter()
        .map(|row| {
            vec![
                label(&row.item),
                row.views.to_string(),
                row.visitors.to_string(),
            ]
        })
        .collect()
}

fn share(part: i64, whole: i64) -> String {
    if whole <= 0 {
        return "0%".into();
    }
    format!("{:.1}%", part as f64 * 100.0 / whole as f64)
}

#[cfg(test)]
mod tests {
    use super::chart::{bar, scale};
    use super::*;

    #[test]
    fn the_scale_is_round_and_a_bar_stays_in_its_box() {
        assert_eq!(scale(0), (1, 4));
        assert_eq!(scale(3), (1, 3));
        assert_eq!(scale(7), (2, 8));
        assert_eq!(scale(37), (10, 40));
        assert_eq!(scale(1234), (500, 1500));
        assert_eq!(
            bar(10.0, 6.0, 50.0, 100.0),
            "M10.0 100.0V52.0Q10.0 50.0 12.0 50.0H14.0Q16.0 50.0 16.0 52.0V100.0Z"
        );
        assert_eq!(
            days(&Range {
                days: Some("90".into())
            }),
            90
        );
        for asked in [None, Some("14".into()), Some("x".into())] {
            assert_eq!(days(&Range { days: asked }), DEFAULT_DAYS);
        }
    }
}
