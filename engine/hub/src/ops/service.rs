//! Ops' decisions for the token devtools page (token economy TOK6): which window is asked
//! for, and what the kept calls of one person cost in it, summed by tool and by session. And
//! for the operator's usage (increment 362): what every tenant used over a range of days, by
//! plan, basis and cohort, by tenant and by tool. Pure: the handlers (`http.rs`) hand it what
//! was kept and the time, and it reads nothing else.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use devagotchi_contracts::BridgeError;

use super::analytics::{DAY, model::Usage, report::iso_day};
use super::audit::details::Detail;
use super::model::{
    CallDetail, CallSummary, Cost, DEFAULT_USAGE_DAYS, DEFAULT_WINDOW, HopTime, RECENT,
    SessionTokens, TenantUsage, TokensAnswer, ToolTokens, ToolUsage, USAGE_DAYS, UsageAnswer,
    UsageGroup, UsageTotals, WINDOWS,
};

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The window asked for, in hours: one of [`WINDOWS`], or [`DEFAULT_WINDOW`] when none is.
pub fn window(hours: Option<u32>) -> Result<u32, BridgeError> {
    match hours {
        None => Ok(DEFAULT_WINDOW),
        Some(hours) if WINDOWS.contains(&hours) => Ok(hours),
        Some(hours) => Err(BridgeError::new(
            "invalid_request",
            format!(
                "hours is one of {}, not {hours}",
                WINDOWS.map(|w| w.to_string()).join(", ")
            ),
        )),
    }
}

/// What `calls` (one person's kept calls, by their line, oldest first) cost in the `hours`
/// before `now`. `kept`: how many calls' detail this hub keeps in all.
pub fn tokens(calls: &[(u64, Detail)], hours: u32, now: SystemTime, kept: usize) -> TokensAnswer {
    let since = devagotchi_contracts::utc_rfc3339(
        now.checked_sub(Duration::from_secs(u64::from(hours) * 3600))
            .unwrap_or(SystemTime::UNIX_EPOCH),
    );
    // Every line is written as `utc_rfc3339` writes it, so the text orders as the time does.
    let within: Vec<&(u64, Detail)> = calls
        .iter()
        .filter(|(_, detail)| detail.at >= since)
        .collect();
    let mut total = Cost::default();
    let mut failed = 0;
    let mut tools: BTreeMap<&str, ToolTokens> = BTreeMap::new();
    let mut sessions: BTreeMap<Option<&str>, SessionTokens> = BTreeMap::new();
    for (_, detail) in &within {
        let cost = detail.cost.map(Cost::from).unwrap_or_default();
        total.add(&cost);
        failed += u32::from(detail.failed);
        let tool = tools
            .entry(detail.tool.as_str())
            .or_insert_with(|| ToolTokens {
                tool: detail.tool.clone(),
                calls: 0,
                failed: 0,
                cost: Cost::default(),
            });
        tool.calls += 1;
        tool.failed += u32::from(detail.failed);
        tool.cost.add(&cost);
        let session = sessions
            .entry(detail.session.as_deref())
            .or_insert_with(|| SessionTokens {
                session: detail.session.clone(),
                client: detail.client.clone(),
                calls: 0,
                first_at: detail.at.clone(),
                last_at: detail.at.clone(),
                cost: Cost::default(),
            });
        session.calls += 1;
        session.cost.add(&cost);
        if detail.at < session.first_at {
            session.first_at = detail.at.clone();
        }
        if detail.at > session.last_at {
            session.last_at = detail.at.clone();
        }
        if session.client.is_none() {
            session.client = detail.client.clone();
        }
    }
    let mut tools: Vec<ToolTokens> = tools.into_values().collect();
    tools.sort_by(|a, b| {
        b.cost
            .tokens()
            .cmp(&a.cost.tokens())
            .then(b.calls.cmp(&a.calls))
            .then(a.tool.cmp(&b.tool))
    });
    let mut sessions: Vec<SessionTokens> = sessions.into_values().collect();
    sessions.sort_by(|a, b| b.last_at.cmp(&a.last_at));
    let recent = within
        .iter()
        .rev()
        .take(RECENT)
        .map(|(seq, detail)| CallSummary {
            seq: *seq,
            at: detail.at.clone(),
            tool: detail.tool.clone(),
            session: detail.session.clone(),
            failed: detail.failed,
            cost: detail.cost.map(Cost::from).unwrap_or_default(),
            request_id: detail.request_id.clone(),
            hops: detail.hops.iter().cloned().map(HopTime::from).collect(),
        })
        .collect();
    TokensAnswer {
        hours,
        windows: WINDOWS.to_vec(),
        since,
        calls: count(within.len()),
        failed,
        total,
        tools,
        sessions,
        recent,
        kept: count(kept),
    }
}

/// One kept call, as its detail shows it.
pub fn call_detail(seq: u64, detail: Detail) -> CallDetail {
    CallDetail {
        seq,
        at: detail.at,
        tool: detail.tool,
        session: detail.session,
        client: detail.client,
        failed: detail.failed,
        arguments: detail.arguments,
        output: detail.output,
        cost: detail.cost.map(Cost::from).unwrap_or_default(),
        request_id: detail.request_id,
        hops: detail.hops.into_iter().map(HopTime::from).collect(),
    }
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
            ends: h.ends_at.map(|ends| iso_day(crate::store::secs(ends))),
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
