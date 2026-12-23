//! The installs' figures, added up from the reports kept (`telemetry_received`): each report is
//! one install on one day, its install the envelope's `hub`.

use std::collections::{BTreeMap, BTreeSet};

use super::model::{
    InstallRow, InstallsAnswer, InstallsDay, InstallsShare, InstallsTool, MOST_ITEMS, MOST_ROWS,
};
use crate::ops::telemetry::model::{OTHER, Report};

fn count(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// `counted`, most first, the tail past [`MOST_ITEMS`] summed as `other`.
fn shares(counted: BTreeMap<String, u64>) -> Vec<InstallsShare> {
    let mut items: Vec<(String, u64)> = counted.into_iter().collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if items.len() > MOST_ITEMS {
        let rest: u64 = items.drain(MOST_ITEMS - 1..).map(|(_, n)| n).sum();
        items.push((OTHER.into(), rest));
    }
    items
        .into_iter()
        .map(|(item, n)| InstallsShare {
            item,
            count: count(n),
        })
        .collect()
}

/// The days from `from` to `today`, `YYYY-MM-DD`, oldest first.
fn days_between(from_secs: u64, today_secs: u64) -> Vec<String> {
    let day = crate::ops::telemetry::DAY;
    (from_secs / day..=today_secs / day)
        .map(|n| crate::ops::telemetry::day_of(n * day))
        .collect()
}

/// What `received` (each a day and a report's body) says of the installs over the `days` up to
/// `now`. A body that does not read as a version 2 report is left out.
pub fn installs(received: &[(String, String)], days: i64, now: u64) -> InstallsAnswer {
    let day = crate::ops::telemetry::DAY;
    let span = u64::try_from(days.max(1)).unwrap_or(30);
    let from = now.saturating_sub((span - 1) * day);
    let since = |back: u64| crate::ops::telemetry::day_of(now.saturating_sub(back * day));
    let (day_ago, week_ago, month_ago) = (since(0), since(6), since(29));
    let range = days_between(from, now);
    let first_day = range.first().cloned().unwrap_or_default();
    let mut reports: Vec<Report> = received
        .iter()
        .filter(|(day, _)| day.as_str() >= first_day.as_str())
        .filter_map(|(_, body)| serde_json::from_str::<Report>(body).ok())
        .filter(|report| report.envelope.hub.is_some())
        .collect();
    // Oldest first, so each install's latest report is the last one seen.
    reports.sort_by(|a, b| a.day.cmp(&b.day));
    let mut latest: BTreeMap<String, (String, u32, &Report)> = BTreeMap::new();
    let mut by_day: BTreeMap<String, Vec<&Report>> = BTreeMap::new();
    let mut active = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    let mut tools: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut errors: BTreeMap<String, u64> = BTreeMap::new();
    let mut new = BTreeSet::new();
    for report in &reports {
        let install = report.envelope.hub.clone().unwrap_or_default();
        let entry = latest
            .entry(install.clone())
            .or_insert_with(|| (report.day.clone(), 0, report));
        entry.1 += 1;
        entry.2 = report;
        if entry.1 == 1 && matches!(report.host.age_days.as_str(), "0-1") {
            new.insert(install.clone());
        }
        by_day.entry(report.day.clone()).or_default().push(report);
        for (at, since) in [&day_ago, &week_ago, &month_ago].into_iter().enumerate() {
            if report.day.as_str() >= since.as_str() {
                active[at].insert(install.clone());
            }
        }
        for calls in &report.calls {
            let entry = tools.entry(calls.tool.clone()).or_default();
            entry.0 += calls.count;
            if crate::ops::observe::model::is_error(&calls.outcome) {
                entry.1 += calls.count;
            }
        }
        for (code, n) in &report.errors {
            *errors.entry(code.clone()).or_default() += n;
        }
    }
    let platform = |report: &Report| format!("{}-{}", report.host.os, report.host.arch);
    let build = |report: &Report| {
        report
            .envelope
            .build
            .clone()
            .unwrap_or_else(|| OTHER.into())
    };
    let channel = |report: &Report| {
        report
            .envelope
            .channel
            .clone()
            .unwrap_or_else(|| OTHER.into())
    };
    let tally = |reports: &mut dyn Iterator<Item = &Report>, key: &dyn Fn(&Report) -> String| {
        let mut counted: BTreeMap<String, u64> = BTreeMap::new();
        for report in reports {
            *counted.entry(key(report)).or_default() += 1;
        }
        shares(counted)
    };
    let daily = range
        .iter()
        .map(|day| {
            let reports = by_day.get(day).cloned().unwrap_or_default();
            InstallsDay {
                day: day.clone(),
                installs: count(reports.len() as u64),
                channels: tally(&mut reports.iter().copied(), &channel),
                platforms: tally(&mut reports.iter().copied(), &platform),
                builds: tally(&mut reports.iter().copied(), &build),
            }
        })
        .collect();
    let mut tools: Vec<InstallsTool> = tools
        .into_iter()
        .map(|(tool, (calls, failed))| InstallsTool {
            tool,
            calls: count(calls),
            failed: count(failed),
        })
        .collect();
    tools.sort_by(|a, b| b.calls.cmp(&a.calls).then_with(|| a.tool.cmp(&b.tool)));
    tools.truncate(MOST_ITEMS * 2);
    let mut rows: Vec<InstallRow> = latest
        .iter()
        .map(|(install, (first, days, report))| InstallRow {
            install: install.chars().take(8).collect(),
            first_day: first.clone(),
            last_day: report.day.clone(),
            reported_days: *days,
            build: build(report),
            channel: channel(report),
            edition: report.edition().to_string(),
            platform: platform(report),
            age_days: report.host.age_days.clone(),
            machines: count(report.machines.values().sum()),
            boards: count(report.boards),
            accounts: count(report.accounts),
            calls: count(report.calls.iter().map(|calls| calls.count).sum()),
            errors: count(report.errors.values().sum()),
        })
        .collect();
    rows.sort_by(|a, b| {
        b.last_day
            .cmp(&a.last_day)
            .then_with(|| a.install.cmp(&b.install))
    });
    rows.truncate(MOST_ROWS);
    let latest_reports = || latest.values().map(|(_, _, report)| *report);
    InstallsAnswer {
        receiving: true,
        days: count(span),
        installs: count(latest.len() as u64),
        active_day: count(active[0].len() as u64),
        active_week: count(active[1].len() as u64),
        active_month: count(active[2].len() as u64),
        new: count(new.len() as u64),
        machines: count(
            latest_reports()
                .map(|r| r.machines.values().sum::<u64>())
                .sum(),
        ),
        boards: count(latest_reports().map(|r| r.boards).sum()),
        daily,
        builds: tally(&mut latest_reports(), &build),
        channels: tally(&mut latest_reports(), &channel),
        platforms: tally(&mut latest_reports(), &platform),
        editions: tally(&mut latest_reports(), &|r: &Report| r.edition().to_string()),
        tools,
        errors: shares(errors),
        rows,
    }
}
