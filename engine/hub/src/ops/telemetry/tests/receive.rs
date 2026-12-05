//! The receiving hub keeps a report that checks out and refuses anything else. On the test
//! Postgres.

use serde_json::{Value, json};

use super::super::report::{make, this_hub};
use super::super::*;
use super::{made, tools};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_receiving_hub_keeps_a_report_that_checks_out_and_refuses_anything_else() {
    use crate::tenancy::tests::tenants::hosted_with;
    let hub = devagotchi_store::or_skip!(hosted_with(None, |_, _| {
        json!({ "telemetry": { "receive": true } })
    }));
    let post = |body: String| {
        hub.http
            .post(format!("{}/api/v1/telemetry/reports", hub.url))
            .header("content-type", "application/json")
            .body(body)
            .send()
    };
    let today = day_of(crate::machines::now_secs());
    let report = make(
        "cd".repeat(16),
        &today,
        this_hub(false, 0, 3 * DAY),
        &made(),
        &tools(),
    );
    let body = serde_json::to_string(&report).unwrap();
    assert_eq!(post(body.clone()).await.unwrap().status(), 204);
    assert_eq!(
        post(body.clone()).await.unwrap().status(),
        204,
        "a repeat replaces"
    );
    let mut extra: Value = serde_json::from_str(&body).unwrap();
    extra["hostname"] = json!("laptop-of-sam");
    let mut outside = report.clone();
    outside.machines.insert("laptop-of-sam".into(), 1);
    let mut old = report.clone();
    old.day = "2020-01-01".into();
    for refused in [
        extra.to_string(),
        serde_json::to_string(&outside).unwrap(),
        serde_json::to_string(&old).unwrap(),
        "not json".into(),
    ] {
        assert_eq!(post(refused).await.unwrap().status(), 400);
    }
    let received = store::received(hub.hub.audit.store(), "2000-01-01")
        .await
        .unwrap();
    assert_eq!(received.len(), 1);
    assert!(
        !received[0].1.contains("127.0.0.1"),
        "never the sender's address"
    );
    let totals = receiver::totals(&received);
    assert_eq!(totals.reports, 1);
    assert_eq!(totals.clients.get("claude"), Some(&7));

    // A hub that does not receive answers as for an unknown path.
    let other = devagotchi_store::or_skip!(hosted_with(None, |_, _| json!({})));
    let answer = other
        .http
        .post(format!("{}/api/v1/telemetry/reports", other.url))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 404);
}
