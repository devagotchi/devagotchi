//! The display rules (ADR 0027 point 5, accepted with five as the smallest group): an aggregate
//! never shows a group of fewer than five. Such a count reads "fewer than 5"
//! ([`Withheld::Fewer`]); and where a total that is shown would let what is withheld be worked
//! out by subtraction, a second count is withheld beside it ([`Withheld::Inferable`]), the
//! counter-suppression of CMS's cell-size rule (which uses 11). Sweeney's k-anonymity is the
//! model: each released count indistinguishable "from at least k-1 individuals".
//!
//! Pure, and decided before an answer leaves the engine, so a number withheld is never sent and
//! no screen decides it (ADR 0024 point 4). Zero counts nobody, so it is shown.
//!
//! A cell is a value and the group it is about: the people (visitors, summed day by day, since a
//! visitor's id is made anew each day) or the spaces (accounts, tenants) behind it. A cell's
//! group decides for every value it carries (a page's views go with its visitors).
//!
//! Then [`activity`]: the measurements the hub keeps, as Cloud Admin › Activity is answered.

use std::collections::{BTreeMap, BTreeSet};

use super::model::{
    Count, InsightsAnswer, InsightsCalls, InsightsCount, InsightsDay, InsightsMade, InsightsShare,
    InsightsSignUps, InsightsStep, InsightsTenant, InsightsUsage, InsightsUsageDay,
    InsightsUsageRow, InsightsVisits, Milestone, Withheld,
};
use crate::ops::analytics::{
    DAY,
    model::Usage,
    report::{Counted, RANGES, Report},
};

/// The smallest group shown.
pub const SMALLEST: u64 = 5;

/// Whether a group of `group` is too small to show: one to four.
pub fn small(group: u64) -> bool {
    (1..SMALLEST).contains(&group)
}

/// `value`, shown or withheld as `held` says.
pub fn count(value: u64, held: Option<Withheld>) -> Count {
    match held {
        Some(why) => Count::Withheld(why),
        None => Count::Shown(value),
    }
}

/// A figure on its own, counting `group`: fewer than five is withheld.
pub fn alone(group: u64) -> Option<Withheld> {
    small(group).then_some(Withheld::Fewer)
}

/// What is withheld of a list: each cell's, and the total's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub cells: Vec<Option<Withheld>>,
    pub total: Option<Withheld>,
}

/// The cells of a list, by the group each counts, against the total they add up to (`total`,
/// its group; none: no total is shown beside the list).
///
/// Each cell of a group under five is fewer than five. While a total is shown and what is
/// withheld could be worked out from it (a single cell withheld, or withheld cells whose groups
/// add up to fewer than five), the smallest cell still shown is withheld beside them; when no
/// cell is left to withhold, the total is. A total of a group under five is itself fewer than
/// five, and then nothing can be worked out from it.
pub fn list(groups: &[u64], total: Option<u64>) -> Held {
    let mut cells: Vec<Option<Withheld>> = groups.iter().map(|&group| alone(group)).collect();
    let mut held_total = total.and_then(alone);
    if total.is_some() && held_total.is_none() {
        loop {
            let withheld: Vec<u64> = groups
                .iter()
                .zip(&cells)
                .filter(|(_, held)| held.is_some())
                .map(|(group, _)| *group)
                .collect();
            if withheld.is_empty() {
                break;
            }
            let sum: u64 = withheld.iter().sum();
            if withheld.len() >= 2 && !small(sum) {
                break;
            }
            // The smallest cell still shown that counts someone; the last of equals, so the
            // list's first (largest) rows stay.
            let next = groups
                .iter()
                .enumerate()
                .filter(|(at, group)| cells[*at].is_none() && **group > 0)
                .min_by(|(a_at, a), (b_at, b)| a.cmp(b).then(b_at.cmp(a_at)))
                .map(|(at, _)| at);
            match next {
                Some(at) => cells[at] = Some(Withheld::Inferable),
                None => {
                    held_total = Some(Withheld::Inferable);
                    break;
                }
            }
        }
    }
    Held {
        cells,
        total: held_total,
    }
}

/// The stricter of two reasons a total is withheld, as several lists against one total decide.
pub fn either(a: Option<Withheld>, b: Option<Withheld>) -> Option<Withheld> {
    match (a, b) {
        (Some(Withheld::Fewer), _) | (_, Some(Withheld::Fewer)) => Some(Withheld::Fewer),
        (Some(why), _) | (_, Some(why)) => Some(why),
        (None, None) => None,
    }
}

/// The most rows a list of pages, referrers or campaigns shows, and of tools.
const TOP: usize = 10;
const TOOLS: usize = 20;

fn n(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

/// `YYYY-MM-DD` of the day starting at `day`.
fn date(day: i64) -> String {
    crate::ops::analytics::http::date_of(day)
}

/// The rows of a list held to `held`: those shown first, in the order given (the most first),
/// then those withheld, by name, so their place says nothing of their size; at most `most`.
fn ordered<T>(
    rows: Vec<(String, T)>,
    held: &Held,
    most: usize,
) -> Vec<(String, T, Option<Withheld>)> {
    let (mut shown, mut withheld): (Vec<_>, Vec<_>) = rows
        .into_iter()
        .zip(held.cells.iter().copied())
        .map(|((item, row), why)| (item, row, why))
        .partition(|(_, _, why)| why.is_none());
    withheld.sort_by(|a, b| a.0.cmp(&b.0));
    shown.append(&mut withheld);
    shown.truncate(most);
    shown
}

/// A counted list (pages, devices) held to `held`, as Activity shows it.
fn counted(rows: &[Counted], held: &Held, most: usize) -> Vec<InsightsCount> {
    let rows = rows
        .iter()
        .map(|row| (row.item.clone(), (n(row.views), n(row.visitors))))
        .collect();
    ordered(rows, held, most)
        .into_iter()
        .map(|(item, (views, visitors), why)| InsightsCount {
            item,
            views: count(views, why),
            visitors: count(visitors, why),
        })
        .collect()
}

fn groups(rows: &[Counted]) -> Vec<u64> {
    rows.iter().map(|row| n(row.visitors)).collect()
}

/// The visits over the range, held to the rules: each day, device and page against the
/// visitors shown (a visitor is counted once a day, so visitors are summed day by day).
fn visits(report: &Report) -> InsightsVisits {
    let visitors: u64 = report.days.iter().map(|day| n(day.2)).sum();
    let views: u64 = report.days.iter().map(|day| n(day.1)).sum();
    let daily = list(
        &report.days.iter().map(|day| n(day.2)).collect::<Vec<_>>(),
        Some(visitors),
    );
    let pages = list(&groups(&report.pages), Some(visitors));
    let devices = list(&groups(&report.devices), Some(visitors));
    let total = either(daily.total, either(pages.total, devices.total));
    InsightsVisits {
        visitors: count(visitors, total),
        views: count(views, total),
        daily: report
            .days
            .iter()
            .zip(&daily.cells)
            .map(|((day, views, visitors), why)| InsightsDay {
                day: date(*day),
                views: count(n(*views), *why),
                visitors: count(n(*visitors), *why),
            })
            .collect(),
        pages: counted(&report.pages, &pages, TOP),
        referrers: counted(
            &report.referrers,
            &list(&groups(&report.referrers), None),
            TOP,
        ),
        campaigns: counted(
            &report.campaigns,
            &list(&groups(&report.campaigns), None),
            TOP,
        ),
        devices: counted(&report.devices, &devices, usize::MAX),
    }
}

/// Shares of a total (accounts made by AI app, secured by sign-in), held against it.
fn shares(rows: &[(String, i64)], total: u64) -> (Vec<InsightsShare>, Option<Withheld>) {
    let held = list(
        &rows.iter().map(|(_, count)| n(*count)).collect::<Vec<_>>(),
        Some(total),
    );
    let rows = rows
        .iter()
        .map(|(item, value)| (item.clone(), n(*value)))
        .collect();
    let shown = ordered(rows, &held, usize::MAX)
        .into_iter()
        .map(|(item, value, why)| InsightsShare {
            item,
            count: count(value, why),
        })
        .collect();
    (shown, held.total)
}

/// Who joined over the range and how far they got, held to the rules: each milestone a group of
/// its own; the accounts made each day, and by AI app, against the accounts made; the accounts
/// secured, by sign-in, against those secured.
fn sign_ups(report: &Report) -> InsightsSignUps {
    let funnel = &report.funnel;
    let made = n(funnel.made);
    let secured = n(funnel.secured);
    let daily = list(
        &report
            .made_daily
            .iter()
            .map(|(_, made)| n(*made))
            .collect::<Vec<_>>(),
        Some(made),
    );
    let (clients, by_client) = shares(&report.clients, made);
    let (sign_ins, by_sign_in) = shares(&report.sign_ins, secured);
    let made_held = either(daily.total, by_client);
    let steps = [
        (Milestone::Made, made, made_held),
        (Milestone::Secured, secured, by_sign_in),
        (Milestone::Waiting, n(funnel.waiting), None),
        (Milestone::Admitted, n(funnel.admitted), None),
        (Milestone::Machine, n(funnel.machine), None),
        (Milestone::Operation, n(funnel.operation), None),
        (Milestone::Board, n(funnel.board), None),
    ]
    .into_iter()
    .map(|(step, value, held)| InsightsStep {
        step,
        count: count(value, either(alone(value), held)),
    })
    .collect();
    let figure = |value: i64| count(n(value), alone(n(value)));
    InsightsSignUps {
        steps,
        daily: report
            .made_daily
            .iter()
            .zip(&daily.cells)
            .map(|((day, made), why)| InsightsMade {
                day: date(*day),
                count: count(n(*made), *why),
            })
            .collect(),
        clients,
        sign_ins,
        waiting: figure(report.waiting),
        active_week: figure(report.active_week),
        active_month: figure(report.active_month),
    }
}

/// Some calls summed, and the spaces that made them.
#[derive(Default)]
struct Sum<'a> {
    tenants: BTreeSet<&'a str>,
    calls: u64,
    failures: u64,
    ms: u64,
}

impl<'a> Sum<'a> {
    fn add(&mut self, row: &'a Usage) {
        self.tenants.insert(row.tenant.as_str());
        self.calls += row.calls;
        self.failures += row.errors;
        self.ms += row.duration_ms;
    }

    fn group(&self) -> u64 {
        self.tenants.len() as u64
    }

    fn shown(&self, why: Option<Withheld>) -> InsightsCalls {
        InsightsCalls {
            tenants: count(self.group(), why),
            calls: count(self.calls, why),
            failures: count(self.failures, why),
            ms: count(self.ms, why),
        }
    }
}

/// What the spaces used, as the usage rows say it (`analytics_usage`).
pub struct UsageIn<'a> {
    /// Whether this hub counts usage at all.
    pub metered: bool,
    /// Every row of the range.
    pub rows: &'a [Usage],
    /// Each space's plan (none: no plan on file).
    pub plans: &'a BTreeMap<String, String>,
    /// Each space's own, already gathered, when the person may read customers.
    pub tenants: Option<Vec<InsightsTenant>>,
}

/// A list of sums by `key`, held against the total's spaces, the most calls first.
fn by<'a>(
    rows: &'a [&'a Usage],
    key: impl Fn(&'a Usage) -> String,
    total: u64,
    most: usize,
) -> (Vec<InsightsUsageRow>, Option<Withheld>) {
    let mut sums: BTreeMap<String, Sum<'a>> = BTreeMap::new();
    for row in rows {
        sums.entry(key(row)).or_default().add(row);
    }
    let mut sums: Vec<(String, Sum<'a>)> = sums.into_iter().collect();
    sums.sort_by(|a, b| b.1.calls.cmp(&a.1.calls).then(a.0.cmp(&b.0)));
    let held = list(
        &sums.iter().map(|(_, sum)| sum.group()).collect::<Vec<_>>(),
        Some(total),
    );
    let shown = ordered(sums, &held, most)
        .into_iter()
        .map(|(item, sum, why)| InsightsUsageRow {
            item,
            calls: sum.shown(why),
        })
        .collect();
    (shown, held.total)
}

/// What the spaces used from `since` through `today`, held to the rules: each day, plan and
/// tool a group of the spaces that called in it, against all the spaces that called.
fn usage(input: UsageIn<'_>, since: i64, today: i64) -> InsightsUsage {
    let rows: Vec<&Usage> = input
        .rows
        .iter()
        .filter(|row| row.day >= since && row.day <= today)
        .collect();
    let mut total = Sum::default();
    let mut days: BTreeMap<i64, Sum<'_>> = BTreeMap::new();
    let mut day = since;
    while day <= today {
        days.insert(day, Sum::default());
        day += DAY;
    }
    for row in &rows {
        total.add(row);
        if let Some(sum) = days.get_mut(&row.day) {
            sum.add(row);
        }
    }
    let daily = list(
        &days.values().map(Sum::group).collect::<Vec<_>>(),
        Some(total.group()),
    );
    let plan = |row: &Usage| input.plans.get(&row.tenant).cloned().unwrap_or_default();
    let (plans, by_plan) = by(&rows, plan, total.group(), usize::MAX);
    let (tools, by_tool) = by(&rows, |row| row.tool.clone(), total.group(), TOOLS);
    let held = either(
        alone(total.group()),
        either(daily.total, either(by_plan, by_tool)),
    );
    InsightsUsage {
        metered: input.metered,
        total: total.shown(held),
        daily: days
            .iter()
            .zip(&daily.cells)
            .map(|((day, sum), why)| InsightsUsageDay {
                day: date(*day),
                calls: sum.shown(*why),
            })
            .collect(),
        plans,
        tools,
        tenants: input.tenants,
    }
}

/// Cloud Admin › Activity's answer over the `days` that end on `today` (Unix seconds at its
/// midnight): the visits and milestones of `report`, the calls of `usage`, each held to the
/// display rules. `on`: whether the hub keeps measurements at all.
pub fn activity(
    on: bool,
    report: &Report,
    usage_in: UsageIn<'_>,
    days: i64,
    today: i64,
    retention_days: u32,
) -> InsightsAnswer {
    let since = today - (days.max(1) - 1) * DAY;
    InsightsAnswer {
        on,
        days: u32::try_from(days).unwrap_or(0),
        ranges: RANGES
            .iter()
            .map(|range| u32::try_from(*range).unwrap_or(0))
            .collect(),
        since: date(since),
        retention_days,
        smallest: SMALLEST as u32,
        visits: visits(report),
        sign_ups: sign_ups(report),
        usage: usage(usage_in, since, today),
    }
}
