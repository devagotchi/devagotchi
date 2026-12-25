//! The operator's usage (increment 362, `tenancy/operator/service.rs`): the answer sums the
//! usage rows by plan, basis and cohort, by tenant and by tool, over the range asked, counting
//! tenants who used nothing and listing those who used something with no plan on file.

use crate::commercial::tenancy::operator::service::{Held, usage, usage_days};
use crate::ops::analytics::{DAY, model::Usage};

fn held(tenant: &str, plan: &str, basis: &'static str, cohort: &str) -> Held {
    Held {
        tenant: tenant.into(),
        plan: plan.into(),
        basis,
        cohort: cohort.into(),
        ends_at: None,
        ended: false,
    }
}

fn row(day: i64, tenant: &str, tool: &str, calls: u64) -> Usage {
    Usage {
        day,
        tenant: tenant.into(),
        tool: tool.into(),
        calls,
        errors: 0,
        argument_bytes: calls,
        answer_bytes: 100 * calls,
        tokens: 25 * calls,
        duration_ms: calls,
    }
}

#[test]
fn the_answer_sums_by_group_tenant_and_tool_over_the_range() {
    let today = 400 * DAY;
    let tenants = [
        held("sister", "pro", "comped", "friends-and-family"),
        held("cousin", "pro", "comped", "friends-and-family"),
        held("customer", "pro", "paid", ""),
        held("idle", "free", "standard", ""),
    ];
    let rows = [
        row(today, "sister", "run", 10),
        row(today - DAY, "sister", "read_file", 4),
        row(today - 6 * DAY, "cousin", "run", 2),
        row(today - 7 * DAY, "cousin", "run", 50),
        row(today, "customer", "run", 5),
        row(today, "home", "whoami", 1),
    ];
    let answer = usage(&tenants, &rows, 7, today, true);
    assert_eq!(answer.since, "1971-01-30");
    assert_eq!(
        answer.total.calls, 22,
        "the day before the range is left out"
    );
    let groups: Vec<(&str, &str, &str, u32, u64)> = answer
        .groups
        .iter()
        .map(|g| {
            (
                g.plan.as_str(),
                g.basis.as_str(),
                g.cohort.as_str(),
                g.tenants,
                g.totals.calls,
            )
        })
        .collect();
    assert_eq!(
        groups,
        vec![
            ("pro", "comped", "friends-and-family", 2, 16),
            ("pro", "paid", "", 1, 5),
            ("", "standard", "", 1, 1),
            ("free", "standard", "", 1, 0),
        ]
    );
    let first = &answer.tenants[0];
    assert_eq!(
        (
            first.tenant.as_str(),
            first.totals.calls,
            first.top_tools.clone(),
            first.last_day.clone()
        ),
        (
            "sister",
            14,
            vec!["run".to_string(), "read_file".to_string()],
            Some("1971-02-05".into())
        )
    );
    let idle = answer.tenants.iter().find(|t| t.tenant == "idle").unwrap();
    assert_eq!((idle.totals.calls, idle.last_day.clone()), (0, None));
    assert!(
        answer
            .tenants
            .iter()
            .any(|t| t.tenant == "home" && t.plan.is_empty())
    );
    let tools: Vec<(&str, u32, u64)> = answer
        .tools
        .iter()
        .map(|t| (t.tool.as_str(), t.tenants, t.totals.calls))
        .collect();
    assert_eq!(
        tools,
        vec![("run", 3, 17), ("read_file", 1, 4), ("whoami", 1, 1)]
    );
}

#[test]
fn the_range_is_one_offered_or_thirty_days() {
    assert_eq!(usage_days(None).unwrap(), 30);
    for days in [7, 30, 90] {
        assert_eq!(usage_days(Some(days)).unwrap(), days);
    }
    assert_eq!(usage_days(Some(5)).unwrap_err().code, "invalid_request");
}
