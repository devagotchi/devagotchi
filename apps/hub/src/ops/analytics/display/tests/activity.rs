//! Activity's answer held to the display rules, from a report and usage rows made by hand: a
//! page, a device, a day or an AI app of fewer than five reads fewer; the count that would give
//! it away beside its total goes with it; each space's own only for those who may read
//! customers. The roles over HTTP are `endpoint.rs`'s.

use std::collections::BTreeMap;

use crate::ops::analytics::display::model::{Count, InsightsAnswer, Milestone, Withheld};
use crate::ops::analytics::{
    DAY,
    display::service::{UsageIn, activity},
    model::Usage,
    report::{Counted, Funnel, Report},
};

const TODAY: i64 = 1_797_120_000; // 2026-12-13

const FEWER: Count = Count::Withheld(Withheld::Fewer);
const INFERABLE: Count = Count::Withheld(Withheld::Inferable);

fn counted(item: &str, views: i64, visitors: i64) -> Counted {
    Counted {
        item: item.into(),
        views,
        visitors,
    }
}

fn report() -> Report {
    Report {
        days: vec![
            (TODAY - 2 * DAY, 40, 12),
            (TODAY - DAY, 9, 3),
            (TODAY, 30, 10),
        ],
        pages: vec![
            counted("/", 50, 20),
            counted("/docs", 20, 6),
            counted("/pricing", 9, 2),
        ],
        referrers: vec![
            counted("news.example", 8, 6),
            counted("friend.example", 2, 1),
        ],
        campaigns: Vec::new(),
        devices: vec![counted("computer", 70, 22), counted("phone", 9, 3)],
        funnel: Funnel {
            visitors: 25,
            made: 12,
            secured: 9,
            waiting: 3,
            admitted: 8,
            machine: 6,
            operation: 5,
            board: 0,
        },
        made_daily: vec![(TODAY - 2 * DAY, 6), (TODAY - DAY, 1), (TODAY, 5)],
        clients: vec![("claude".into(), 9), ("chatgpt".into(), 3)],
        sign_ins: vec![("passkey".into(), 9)],
        waiting: 2,
        active_week: 5,
        active_month: 7,
    }
}

fn usage(tenant: &str, tool: &str, day: i64, calls: u64) -> Usage {
    Usage {
        day,
        tenant: tenant.into(),
        tool: tool.into(),
        calls,
        errors: 1,
        duration_ms: calls * 10,
        ..Usage::default()
    }
}

fn answer(per_tenant: bool) -> InsightsAnswer {
    let mut rows = Vec::new();
    for tenant in ["t-a", "t-b", "t-c", "t-d", "t-e", "t-f"] {
        rows.push(usage(tenant, "read_file", TODAY, 10));
        rows.push(usage(tenant, "run_command", TODAY - DAY, 4));
    }
    // Two spaces alone use a third tool, on a day of their own.
    rows.push(usage("t-a", "screenshot", TODAY - 2 * DAY, 3));
    rows.push(usage("t-b", "screenshot", TODAY - 2 * DAY, 2));
    // Before the range: not counted.
    rows.push(usage("t-a", "read_file", TODAY - 9 * DAY, 100));
    let plans: BTreeMap<String, String> = [
        ("t-a", "pro"),
        ("t-b", "pro"),
        ("t-c", "free"),
        ("t-d", "free"),
        ("t-e", "free"),
        ("t-f", "free"),
    ]
    .into_iter()
    .map(|(tenant, plan)| (tenant.into(), plan.into()))
    .collect();
    let tenants = per_tenant.then(Vec::new);
    activity(
        true,
        &report(),
        UsageIn {
            metered: true,
            rows: &rows,
            plans: &plans,
            tenants,
        },
        3,
        TODAY,
        90,
    )
}

#[test]
fn the_visits_show_no_group_under_five_and_nothing_that_gives_one_away() {
    let answer = answer(true);
    let visits = &answer.visits;
    assert_eq!((answer.smallest, answer.since.as_str()), (5, "2026-12-11"));
    // A day of 3 visitors is fewer, and the next smallest day (10) goes with it, since the 25
    // visitors are shown: 25 - 12 - 10 would be the 3.
    let days: Vec<(&str, Count)> = visits
        .daily
        .iter()
        .map(|day| (day.day.as_str(), day.visitors))
        .collect();
    assert_eq!(
        days,
        vec![
            ("2026-12-11", Count::Shown(12)),
            ("2026-12-12", FEWER),
            ("2026-12-13", INFERABLE)
        ]
    );
    assert_eq!(visits.daily[1].views, FEWER);
    assert_eq!(
        (visits.visitors, visits.views),
        (Count::Shown(25), Count::Shown(79))
    );
    // Pages: /pricing's 2 visitors fewer, /docs withheld beside it; withheld rows after the shown.
    let pages: Vec<(&str, Count)> = visits
        .pages
        .iter()
        .map(|page| (page.item.as_str(), page.views))
        .collect();
    assert_eq!(
        pages,
        vec![
            ("/", Count::Shown(50)),
            ("/docs", INFERABLE),
            ("/pricing", FEWER)
        ]
    );
    // Devices against the visitors: the phone's 3 would be 25 - 22, so the computer goes too,
    // and with no cell left the visitors stay shown (both withheld add up to 25).
    let devices: Vec<Count> = visits.devices.iter().map(|d| d.visitors).collect();
    assert_eq!(devices, vec![INFERABLE, FEWER]);
    // No total is shown beside the referrers: only the one of a single visitor goes.
    assert_eq!(visits.referrers[0].views, Count::Shown(8));
    assert_eq!(visits.referrers[1].views, FEWER);
}

#[test]
fn the_milestones_show_no_group_under_five_and_nothing_that_gives_one_away() {
    let answer = answer(true);
    let sign_ups = &answer.sign_ups;
    let steps: BTreeMap<String, Count> = sign_ups
        .steps
        .iter()
        .map(|step| (format!("{:?}", step.step), step.count))
        .collect();
    assert_eq!(steps["Made"], Count::Shown(12));
    assert_eq!(steps["Secured"], Count::Shown(9));
    assert_eq!(steps["Waiting"], FEWER);
    assert_eq!(steps["Operation"], Count::Shown(5));
    assert_eq!(steps["Board"], Count::Shown(0));
    assert_eq!(sign_ups.steps[0].step, Milestone::Made);
    // A day of one sign-up is fewer; the 5 beside it goes too, against the 12 made.
    let days: Vec<Count> = sign_ups.daily.iter().map(|day| day.count).collect();
    assert_eq!(days, vec![Count::Shown(6), FEWER, INFERABLE]);
    // 3 made with ChatGPT would be 12 - 9: Claude's 9 goes with it.
    let clients: Vec<(&str, Count)> = sign_ups
        .clients
        .iter()
        .map(|share| (share.item.as_str(), share.count))
        .collect();
    assert_eq!(clients, vec![("chatgpt", FEWER), ("claude", INFERABLE)]);
    assert_eq!(sign_ups.sign_ins[0].count, Count::Shown(9));
    assert_eq!(
        (
            sign_ups.waiting,
            sign_ups.active_week,
            sign_ups.active_month
        ),
        (FEWER, Count::Shown(5), Count::Shown(7))
    );
}

#[test]
fn the_usage_shows_no_group_of_spaces_under_five() {
    let answer = answer(true);
    let usage = &answer.usage;
    // Six spaces called: 60 + 24 + 5 calls in the range, the call before it not counted.
    assert_eq!(usage.total.tenants, Count::Shown(6));
    assert_eq!(usage.total.calls, Count::Shown(89));
    // The day only two spaces called is fewer; another day of six goes with it (the later of
    // equals), so 89 - 60 - 24 cannot be read as theirs.
    let days: Vec<Count> = usage.daily.iter().map(|day| day.calls.calls).collect();
    assert_eq!(days, vec![FEWER, Count::Shown(24), INFERABLE]);
    assert_eq!(usage.daily[0].calls.ms, FEWER);
    // Pro has two spaces: fewer, and free's 4 spaces beside it are fewer too.
    let plans: Vec<(&str, Count)> = usage
        .plans
        .iter()
        .map(|row| (row.item.as_str(), row.calls.calls))
        .collect();
    assert_eq!(plans, vec![("free", FEWER), ("pro", FEWER)]);
    // A tool two spaces used is fewer; the next smallest tool goes with it.
    let tools: Vec<(&str, Count)> = usage
        .tools
        .iter()
        .map(|row| (row.item.as_str(), row.calls.calls))
        .collect();
    assert_eq!(
        tools,
        vec![
            ("read_file", Count::Shown(60)),
            ("run_command", INFERABLE),
            ("screenshot", FEWER)
        ]
    );
}

#[test]
fn each_space_s_own_figures_go_only_to_those_who_may_read_customers() {
    assert!(answer(true).usage.tenants.is_some());
    assert!(answer(false).usage.tenants.is_none());
}

#[test]
fn a_hub_that_keeps_nothing_answers_zeros_shown_and_says_so() {
    let plans = BTreeMap::new();
    let answer = activity(
        false,
        &Report::default(),
        UsageIn {
            metered: false,
            rows: &[],
            plans: &plans,
            tenants: None,
        },
        7,
        TODAY,
        0,
    );
    assert!(!answer.on);
    assert_eq!(answer.visits.visitors, Count::Shown(0));
    assert_eq!(answer.usage.daily.len(), 7);
    assert_eq!(answer.usage.total.calls, Count::Shown(0));
    assert_eq!(answer.ranges, vec![7, 30, 90]);
}

#[test]
fn a_withheld_count_never_reaches_the_wire_as_a_number() {
    let json = serde_json::to_value(answer(false)).unwrap();
    assert_eq!(json["visits"]["daily"][1]["visitors"], "fewer");
    assert_eq!(json["visits"]["daily"][2]["visitors"], "inferable");
    assert_eq!(json["visits"]["daily"][0]["visitors"], 12);
    assert!(json["usage"]["tenants"].is_null());
}
