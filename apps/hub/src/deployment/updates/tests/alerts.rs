//! The alerts the updater's report raises: a rollback, a failed update, a failed backup, each in
//! `/healthz`'s `operator_alerts` while it is the newest, and pushed once to the people who run
//! the hub; a restart does not push it again.

use std::sync::Arc;

use serde_json::{Value, json};

use super::{World, deployed_report, holding, operator, report, world};
use crate::deployment::updates::alerts::service::check;
use crate::deployment::updates::service::{Updates, now};

/// What the alert checks pushed, through `hub`'s updates.
fn pushed(updates: &Updates) -> Vec<(Vec<String>, Value)> {
    updates.pushed.lock().unwrap().clone()
}

async fn health_alerts(world: &World) -> Vec<Value> {
    let response = world.hub.get("/healthz", None).await;
    let body: Value = response.json().await.unwrap();
    body["operator_alerts"].as_array().unwrap().clone()
}

fn codes(alerts: &[Value]) -> Vec<&str> {
    alerts
        .iter()
        .filter_map(|alert| alert["code"].as_str())
        .filter(|code| code.starts_with("updates."))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rollback_is_raised_once_to_the_people_who_run_the_hub_and_not_again_after_a_restart() {
    let world = or_skip!(world(true));
    let (owner, _) = operator(&world).await;
    let (operations, _) = holding(&world, "ops@example.com", "operations").await;
    let (_billing, _) = holding(&world, "billing@example.com", "billing").await;
    let hub = &world.hub.hub;
    let accounts = Some(world.hub.accounts.as_ref());
    let state_dir = world.hub.dir.path();

    // A healthy report: nothing standing, nothing pushed.
    let now = now();
    let mut status = deployed_report(now - 120);
    report(&world.control, &status);
    check(hub, accounts, state_dir).await;
    assert!(pushed(&hub.updates).is_empty());
    assert!(codes(&health_alerts(&world).await).is_empty());

    // The updater rolled back: in /healthz, and pushed once to the owner and to whoever holds
    // service:manage, never to billing.
    status["history"].as_array_mut().unwrap().insert(
        0,
        json!({ "at": now - 60, "outcome": "rolled_back", "digest": "sha256:bad",
                "reason": "The new version did not answer healthy in 120 seconds." }),
    );
    status["last"] = json!({ "at": now - 60, "outcome": "rolled_back", "digest": "sha256:bad" });
    report(&world.control, &status);
    check(hub, accounts, state_dir).await;
    let sent = pushed(&hub.updates);
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (people, payload) = &sent[0];
    let mut expected = vec![owner.clone(), operations.clone()];
    expected.sort();
    assert_eq!(people, &expected);
    assert_eq!(payload["title"], "An update was rolled back");
    assert_eq!(
        payload["body"],
        "The new version did not answer healthy in 120 seconds."
    );
    assert_eq!(payload["url"], "/cloud/settings/updates");
    let alerts = health_alerts(&world).await;
    assert_eq!(codes(&alerts), ["updates.rolled_back"], "{alerts:?}");
    let alert = alerts
        .iter()
        .find(|alert| alert["code"] == "updates.rolled_back")
        .unwrap();
    assert_eq!(alert["next"], "/cloud/settings/updates");
    assert_eq!(alert["at"], now - 60);

    // The next minute's check: still standing, not pushed again.
    check(hub, accounts, state_dir).await;
    assert_eq!(pushed(&hub.updates).len(), 1);

    // A restart: a hub with no memory of it but its state directory pushes nothing.
    let mut restarted = hub.clone();
    restarted.updates = Arc::new(Updates::default());
    restarted.updates.share(&world.control);
    check(&restarted, accounts, state_dir).await;
    assert!(pushed(&restarted.updates).is_empty());
    assert_eq!(
        codes(&restarted.updates.standing()),
        ["updates.rolled_back"]
    );

    // A backup that failed is its own alert, pushed once.
    status["backups"].as_array_mut().unwrap().insert(
        0,
        json!({ "at": now - 30, "ok": false, "reason": "The disk is full." }),
    );
    report(&world.control, &status);
    check(&restarted, accounts, state_dir).await;
    let sent = pushed(&restarted.updates);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].1["title"], "A backup failed");
    assert_eq!(sent[0].1["body"], "The disk is full.");
    assert_eq!(
        codes(&restarted.updates.standing()),
        ["updates.rolled_back", "updates.backup_failed"]
    );

    // A good deploy and a good backup after them: nothing stands any more, nothing is pushed.
    status["history"].as_array_mut().unwrap().insert(
        0,
        json!({ "at": now - 10, "outcome": "deployed", "digest": "sha256:fixed" }),
    );
    status["last"] = json!({ "at": now, "outcome": "unchanged", "digest": "sha256:fixed" });
    status["backups"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({ "at": now - 5, "ok": true }));
    report(&world.control, &status);
    check(&restarted, accounts, state_dir).await;
    assert!(restarted.updates.standing().is_empty());
    assert_eq!(pushed(&restarted.updates).len(), 1);

    // A failed update after that is new: raised, with words when the updater gave none.
    status["history"].as_array_mut().unwrap().insert(
        0,
        json!({ "at": now + 1, "outcome": "failed", "digest": "sha256:broken" }),
    );
    report(&world.control, &status);
    check(&restarted, accounts, state_dir).await;
    let sent = pushed(&restarted.updates);
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(sent[1].1["title"], "An update failed");
    assert!(!sent[1].1["body"].as_str().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_report_that_does_not_read_or_no_folder_raises_nothing() {
    let world = or_skip!(world(true));
    operator(&world).await;
    let hub = &world.hub.hub;
    let accounts = Some(world.hub.accounts.as_ref());
    std::fs::write(world.control.join("status.json"), "not json").unwrap();
    check(hub, accounts, world.hub.dir.path()).await;
    assert!(pushed(&hub.updates).is_empty());
    assert!(hub.updates.standing().is_empty());

    let elsewhere = or_skip!(super::world(false));
    check(&elsewhere.hub.hub, None, elsewhere.hub.dir.path()).await;
    assert!(elsewhere.hub.hub.updates.standing().is_empty());
}
