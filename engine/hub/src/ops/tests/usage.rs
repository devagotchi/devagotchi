//! Usage (increment 362, `ops/analytics/model.rs`, `ops/service.rs`): calls are added to each
//! day's row for their tenant and tool, across batches; and the answer sums them by plan,
//! basis and cohort, by tenant and by tool, over the range asked, counting tenants who used
//! nothing and listing those who used something with no plan on file. The writer's test is on
//! the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use devagotchi_contracts::CallCost;

use crate::ops::analytics::{self, DAY, model::Usage};
use crate::ops::service::{Held, usage, usage_days};

fn cost(answer: u64) -> CallCost {
    CallCost {
        answer_bytes: answer,
        argument_bytes: 10,
        duration_ms: 5,
        text_tokens: answer / 4,
        visual_tokens: 0,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn calls_are_added_to_each_days_row_across_batches() {
    let url = or_skip!(crate::store::testing::empty_postgres());
    let store = crate::store::open(&url).await.unwrap();
    let counting = analytics::Analytics::start(
        store.clone(),
        crate::config::AnalyticsConfig::default(),
        "https://hub.example.org",
    );
    counting.usage("t-1", "run", false, &cost(400));
    counting.usage("t-1", "run", true, &cost(100));
    counting.usage("t-2", "whoami", false, &cost(40));
    counting.flush().await;
    counting.usage("t-1", "run", false, &cost(400));
    counting.usage("", "run", false, &cost(400));
    counting.flush().await;
    let rows = crate::store::transaction!(&store, |connection| {
        Ok::<_, crate::store::Failed>(analytics::store::since_in(connection, 0).await?)
    })
    .unwrap();
    let today = analytics::day_of(crate::machines::now_secs());
    assert_eq!(
        rows,
        vec![
            Usage {
                day: today,
                tenant: "t-1".into(),
                tool: "run".into(),
                calls: 3,
                errors: 1,
                argument_bytes: 30,
                answer_bytes: 900,
                tokens: 225,
                duration_ms: 15,
            },
            Usage {
                day: today,
                tenant: "t-2".into(),
                tool: "whoami".into(),
                calls: 1,
                errors: 0,
                argument_bytes: 10,
                answer_bytes: 40,
                tokens: 10,
                duration_ms: 5,
            },
        ],
        "summed per tenant, tool and day; a call with no tenant is not kept"
    );
}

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
