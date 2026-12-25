//! `/operator/usage`: what every tenant used (increment 362,
//! `.ai/commercial/archive/comped-plans-and-usage.md`), from the same answer as `tenancy_usage_get`
//! (`tenancy::operator::http::usage_of`).
//!
//! - Staff holding `insights:read` see it, signed in on a hosted hub; anyone else, and any
//!   other hub, gets the empty 404 an unknown path gets.
//! - A range of 7, 30 or 90 days, as plain links. By plan, how it is held and cohort: how many
//!   tenants and what they used together, so comped friends and family show what their plan
//!   costs to give beside those who pay. By tenant: its plan and how it holds it, what it used,
//!   its most used tools and the last day it used any. By tool: calls, and how many tenants use it.
//! - Server-rendered, no script; every word is the site's (`content/messages.json` `usage`).

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use crate::{
    AppState,
    authz::model::Permission,
    site::{Ctx, Site},
    tenancy::operator::{
        http::usage_of,
        model::{USAGE_DAYS, UsageAnswer, UsageTotals},
        service::usage_days,
    },
    tenancy::web::operator::hidden,
    web::pages::{self, escape},
};

#[derive(Deserialize)]
pub struct Range {
    #[serde(default)]
    days: Option<String>,
}

pub async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(range): Query<Range>,
) -> Response {
    let allowed = crate::authz::http::staff(&state, &headers)
        .await
        .is_some_and(|me| crate::authz::http::can(&state, &me.id, Permission::InsightsRead));
    if !allowed {
        return hidden();
    }
    let asked = range.days.as_deref().and_then(|days| days.parse().ok());
    let days = usage_days(asked).unwrap_or(crate::tenancy::operator::model::DEFAULT_USAGE_DAYS);
    let usage = match usage_of(&state, days).await {
        Ok(usage) => usage,
        Err(error) => {
            tracing::error!(target: "hub", "usage: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    let site = pages::site();
    let copy = &site.messages.usage;
    let off = if usage.metered {
        String::new()
    } else {
        format!(
            "<p class=\"note\" id=\"off\">{}</p>",
            Ctx::new(&site).inline(&copy.off)
        )
    };
    let body = format!(
        "<h1>{}</h1><p class=\"meta\">{}</p>{off}{}<div class=\"report\">{}{}{}</div>",
        escape(&copy.title),
        Ctx::new(&site).inline(&copy.intro),
        range_nav(&site, days),
        groups(&site, &usage),
        tenants(&site, &usage),
        tools(&site, &usage),
    );
    pages::html(StatusCode::OK, &copy.title, &body)
}

fn range_nav(site: &Site, days: u32) -> String {
    let copy = &site.messages.usage;
    let links: String = USAGE_DAYS
        .iter()
        .map(|n| {
            let label = escape(
                &Ctx::new(site)
                    .with("n", n.to_string())
                    .plain(&copy.range_days),
            );
            let current = if *n == days {
                " aria-current=\"page\""
            } else {
                ""
            };
            format!("<a href=\"/operator/usage?days={n}\"{current}>{label}</a>")
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<nav class=\"range\" aria-label=\"{}\">{links}</nav>",
        escape(&copy.range)
    )
}

/// A byte count as people read it.
fn bytes(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// A duration in milliseconds as people read it.
fn took(ms: u64) -> String {
    match ms {
        0..1_000 => format!("{ms} ms"),
        1_000..60_000 => format!("{:.1} s", ms as f64 / 1000.0),
        60_000..3_600_000 => format!("{:.1} min", ms as f64 / 60_000.0),
        _ => format!("{:.1} h", ms as f64 / 3_600_000.0),
    }
}

/// The totals' cells: calls, failed, data in, data out, tokens, time.
fn cells(totals: &UsageTotals) -> String {
    format!(
        "<td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td>",
        totals.calls,
        totals.errors,
        bytes(totals.argument_bytes),
        bytes(totals.answer_bytes),
        totals.tokens,
        took(totals.duration_ms),
    )
}

fn heads(site: &Site, names: &[&String]) -> String {
    let c = &site.messages.usage.columns;
    names
        .iter()
        .chain(
            [
                &c.calls,
                &c.errors,
                &c.data_in,
                &c.data_out,
                &c.tokens,
                &c.time,
            ]
            .iter(),
        )
        .map(|name| format!("<th scope=\"col\">{}</th>", escape(name)))
        .collect()
}

/// The site's name for plan `id`, or `none` for no plan.
fn plan_name(site: &Site, id: &str) -> String {
    match site.plan(id) {
        Some(plan) => Ctx::new(site).plain(&plan.name),
        None if id.is_empty() => site.messages.usage.none.clone(),
        None => id.to_string(),
    }
}

fn basis_word(site: &Site, basis: &str) -> String {
    crate::tenancy::access::Basis::parse(basis)
        .map(|basis| site.messages.operator.grant.word(basis).to_string())
        .unwrap_or_else(|| basis.to_string())
}

fn or_none(site: &Site, text: &str) -> String {
    if text.is_empty() {
        site.messages.usage.none.clone()
    } else {
        text.to_string()
    }
}

fn section(id: &str, title: &str, head: String, rows: String, empty: &str) -> String {
    let table = if rows.is_empty() {
        format!("<p class=\"empty\">{}</p>", escape(empty))
    } else {
        format!(
            "<div class=\"wide\"><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>"
        )
    };
    format!(
        "<section id=\"{id}\" aria-labelledby=\"{id}-title\"><h2 id=\"{id}-title\">{}</h2>{table}</section>",
        escape(title)
    )
}

fn groups(site: &Site, usage: &UsageAnswer) -> String {
    let copy = &site.messages.usage;
    let c = &copy.columns;
    let rows: String = usage
        .groups
        .iter()
        .map(|group| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td>{}</tr>",
                escape(&plan_name(site, &group.plan)),
                escape(&basis_word(site, &group.basis)),
                escape(&or_none(site, &group.cohort)),
                group.tenants,
                cells(&group.totals),
            )
        })
        .collect();
    let head = heads(site, &[&c.plan, &c.basis, &c.cohort, &c.tenants]);
    section("groups", &copy.groups_title, head, rows, &copy.empty)
}

fn tenants(site: &Site, usage: &UsageAnswer) -> String {
    let copy = &site.messages.usage;
    let c = &copy.columns;
    let grant = &site.messages.operator.grant;
    let rows: String = usage
        .tenants
        .iter()
        .map(|tenant| {
            let ctx = Ctx::new(site)
                .with("cohort", tenant.cohort.clone())
                .with("ends", tenant.ends.clone().unwrap_or_default());
            let held = match (tenant.basis.as_str(), &tenant.ends, tenant.ended) {
                (_, Some(_), true) => ctx.plain(&grant.comped_ended),
                ("comped", Some(_), false) => ctx.plain(&grant.comped_until),
                ("comped", None, _) => ctx.plain(&grant.comped_open),
                (basis, _, _) => basis_word(site, basis),
            };
            format!(
                "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td>{}<td>{}</td><td>{}</td></tr>",
                escape(&tenant.tenant),
                escape(&plan_name(site, &tenant.plan)),
                escape(&held),
                escape(&or_none(site, &tenant.cohort)),
                cells(&tenant.totals),
                escape(&tenant.top_tools.join(", ")),
                escape(tenant.last_day.as_deref().unwrap_or("")),
            )
        })
        .collect();
    let mut head = heads(site, &[&c.tenant, &c.plan, &c.basis, &c.cohort]);
    for name in [&c.top_tools, &c.last_day] {
        head.push_str(&format!("<th scope=\"col\">{}</th>", escape(name)));
    }
    section("tenants", &copy.tenants_title, head, rows, &copy.empty)
}

fn tools(site: &Site, usage: &UsageAnswer) -> String {
    let copy = &site.messages.usage;
    let c = &copy.columns;
    let rows: String = usage
        .tools
        .iter()
        .map(|tool| {
            format!(
                "<tr><td><code>{}</code></td><td>{}</td>{}</tr>",
                escape(&tool.tool),
                tool.tenants,
                cells(&tool.totals),
            )
        })
        .collect();
    let head = heads(site, &[&c.tool, &c.tenants]);
    section("tools", &copy.tools_title, head, rows, &copy.empty)
}
