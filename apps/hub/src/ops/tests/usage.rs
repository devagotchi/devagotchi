//! Usage metering (increment 362, `ops/analytics/model.rs`): calls are added to each day's
//! row for their tenant and tool, across batches, and a call with no tenant is not kept. On the
//! test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it). What the operator reads of it is
//! `tenancy::operator`'s (`tenancy/operator/tests/usage.rs`).
use devagotchi_contracts::CallCost;

use crate::ops::analytics::{self, model::Usage};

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
    let url = or_skip!(crate::engine::store::testing::empty_postgres());
    let store = crate::engine::store::open(&url).await.unwrap();
    let counting = analytics::Analytics::start(
        store.clone(),
        crate::engine::config::AnalyticsConfig::default(),
        "https://hub.example.org",
    );
    counting.usage("t-1", "run", false, &cost(400));
    counting.usage("t-1", "run", true, &cost(100));
    counting.usage("t-2", "whoami", false, &cost(40));
    counting.flush().await;
    counting.usage("t-1", "run", false, &cost(400));
    counting.usage("", "run", false, &cost(400));
    counting.flush().await;
    let rows = crate::engine::store::transaction!(&store, |connection| {
        Ok::<_, crate::engine::store::Failed>(analytics::store::since_in(connection, 0).await?)
    })
    .unwrap();
    let today = analytics::day_of(crate::engine::system::now_secs());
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
