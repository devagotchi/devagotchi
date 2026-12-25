//! The operator's usage, decided (increment 362): which range is asked for, and what every
//! tenant used in it, by plan, basis and cohort, by tenant and by tool. Pure: the handler
//! (`http.rs`) hands it the tenants let in, the usage rows (`ops::analytics::store`) and the
//! day, and it reads nothing else.

use std::collections::BTreeMap;

use devagotchi_contracts::BridgeError;

use super::model::{
    DEFAULT_USAGE_DAYS, TenantUsage, ToolUsage, USAGE_DAYS, UsageAnswer, UsageGroup, UsageTotals,
};
use crate::ops::analytics::{DAY, model::Usage, report::iso_day};

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A tenant let in, and its plan as it holds it now (`tenancy::access`): an ended comped plan
/// is the default plan, held as standard, with `ended` set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub tenant: String,
    pub plan: String,
    pub basis: &'static str,
    pub cohort: String,
    pub ends_at: Option<u64>,
    pub ended: bool,
}

/// The range asked for, in days: one of [`USAGE_DAYS`], or [`DEFAULT_USAGE_DAYS`].
pub fn usage_days(days: Option<u32>) -> Result<u32, BridgeError> {
    match days {
        None => Ok(DEFAULT_USAGE_DAYS),
        Some(days) if USAGE_DAYS.contains(&days) => Ok(days),
        Some(days) => Err(BridgeError::new(
            "invalid_request",
            format!(
                "days is one of {}, not {days}",
                USAGE_DAYS.map(|d| d.to_string()).join(", ")
            ),
        )),
    }
}

fn sum(totals: &mut UsageTotals, more: &UsageTotals) {
    totals.calls += more.calls;
    totals.errors += more.errors;
    totals.argument_bytes += more.argument_bytes;
    totals.answer_bytes += more.answer_bytes;
    totals.tokens += more.tokens;
    totals.duration_ms += more.duration_ms;
}

fn add(totals: &mut UsageTotals, row: &Usage) {
    totals.calls += row.calls;
    totals.errors += row.errors;
    totals.argument_bytes += row.argument_bytes;
    totals.answer_bytes += row.answer_bytes;
    totals.tokens += row.tokens;
    totals.duration_ms += row.duration_ms;
}

/// What the tenants `held` used in the `days` that end with `today` (Unix seconds at its
/// midnight), from the usage `rows`. A tenant that used something and is not in `held` (the
/// home tenant, or one let in since) is listed with no plan.
pub fn usage(held: &[Held], rows: &[Usage], days: u32, today: i64, metered: bool) -> UsageAnswer {
    let since = today - i64::from(days.max(1) - 1) * DAY;
    let rows: Vec<&Usage> = rows
        .iter()
        .filter(|row| row.day >= since && row.day <= today)
        .collect();
    let mut tenants: BTreeMap<&str, (UsageTotals, BTreeMap<&str, u64>, i64)> = BTreeMap::new();
    let mut tools: BTreeMap<&str, (UsageTotals, std::collections::BTreeSet<&str>)> =
        BTreeMap::new();
    let mut total = UsageTotals::default();
    for row in &rows {
        add(&mut total, row);
        let tenant = tenants.entry(row.tenant.as_str()).or_default();
        add(&mut tenant.0, row);
        *tenant.1.entry(row.tool.as_str()).or_default() += row.calls;
        tenant.2 = tenant.2.max(row.day);
        let tool = tools.entry(row.tool.as_str()).or_default();
        add(&mut tool.0, row);
        tool.1.insert(row.tenant.as_str());
    }
    let unheld: Vec<Held> = tenants
        .keys()
        .filter(|tenant| !held.iter().any(|h| h.tenant == **tenant))
        .map(|tenant| Held {
            tenant: tenant.to_string(),
            plan: String::new(),
            basis: "standard",
            cohort: String::new(),
            ends_at: None,
            ended: false,
        })
        .collect();
    let mut groups: BTreeMap<(&str, &str, &str), UsageGroup> = BTreeMap::new();
    let mut listed = Vec::new();
    for h in held.iter().chain(&unheld) {
        let used = tenants.get(h.tenant.as_str());
        let totals = used.map(|used| used.0.clone()).unwrap_or_default();
        let group = groups
            .entry((h.plan.as_str(), h.basis, h.cohort.as_str()))
            .or_insert_with(|| UsageGroup {
                plan: h.plan.clone(),
                basis: h.basis.to_string(),
                cohort: h.cohort.clone(),
                tenants: 0,
                totals: UsageTotals::default(),
            });
        group.tenants += 1;
        sum(&mut group.totals, &totals);
        let mut top: Vec<(&str, u64)> = used
            .map(|used| used.1.iter().map(|(tool, calls)| (*tool, *calls)).collect())
            .unwrap_or_default();
        top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        listed.push(TenantUsage {
            tenant: h.tenant.clone(),
            plan: h.plan.clone(),
            basis: h.basis.to_string(),
            cohort: h.cohort.clone(),
            ends: h
                .ends_at
                .map(|ends| iso_day(crate::engine::store::secs(ends))),
            ended: h.ended,
            totals,
            top_tools: top
                .into_iter()
                .take(3)
                .map(|(tool, _)| tool.to_string())
                .collect(),
            last_day: used.map(|used| iso_day(used.2)),
        });
    }
    listed.sort_by(|a, b| {
        b.totals
            .calls
            .cmp(&a.totals.calls)
            .then(a.tenant.cmp(&b.tenant))
    });
    let mut groups: Vec<UsageGroup> = groups.into_values().collect();
    groups.sort_by(|a, b| {
        b.totals.calls.cmp(&a.totals.calls).then(
            (a.plan.as_str(), a.basis.as_str(), a.cohort.as_str()).cmp(&(
                b.plan.as_str(),
                b.basis.as_str(),
                b.cohort.as_str(),
            )),
        )
    });
    let mut tools: Vec<ToolUsage> = tools
        .into_iter()
        .map(|(tool, (totals, tenants))| ToolUsage {
            tool: tool.to_string(),
            tenants: count(tenants.len()),
            totals,
        })
        .collect();
    tools.sort_by(|a, b| {
        b.totals
            .calls
            .cmp(&a.totals.calls)
            .then(a.tool.cmp(&b.tool))
    });
    UsageAnswer {
        days,
        ranges: USAGE_DAYS.to_vec(),
        since: iso_day(since),
        metered,
        total,
        groups,
        tenants: listed,
        tools,
    }
}
