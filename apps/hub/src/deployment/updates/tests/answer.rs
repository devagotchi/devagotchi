//! `updates_get`: what the Updates screen shows, from no folder to a full report, and a report
//! that does not read.

use serde_json::{Value, json};

use super::{deployed_report, get, operator, report, world};
use crate::deployment::updates::service::now;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_a_control_folder_the_screen_says_updates_are_managed_elsewhere() {
    let world = or_skip!(world(false));
    let (_, cookie) = operator(&world).await;
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["available"], false);
    assert_eq!(answer["channel"], "");
    assert_eq!(answer["running"], Value::Null);
    assert_eq!(answer["roll_back_to"], Value::Null);
    assert_eq!(answer["history"], json!([]));
    assert_eq!(answer["pending"], json!([]));
    assert_eq!(answer["updater_stale"], false);
    assert_eq!(answer["can_change"], true);

    // A folder named that is not there is the same: nothing to share.
    world.hub.hub.updates.share(&world.control);
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["available"], false, "{answer}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_empty_folder_is_available_before_the_updaters_first_report() {
    let world = or_skip!(world(true));
    let (_, cookie) = operator(&world).await;
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["available"], true);
    assert_eq!(answer["checked_at"], Value::Null);
    assert_eq!(answer["updater_stale"], false);
    assert_eq!(answer["track"], Value::Null);
    assert_eq!(answer["newest"], Value::Null);
    assert!(answer["server_now"].as_i64().unwrap() > 0);

    // A report that does not read is as if there were none: never a failure.
    std::fs::write(world.control.join("status.json"), "{ not json").unwrap();
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["available"], true);
    assert_eq!(answer["running"], Value::Null);
    std::fs::write(world.control.join("status.json"), "[1, 2]").unwrap();
    let (status, _) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_report_shows_the_channel_what_runs_what_is_newer_and_the_history() {
    let world = or_skip!(world(true));
    let (_, cookie) = operator(&world).await;
    let now = now();
    let mut status = deployed_report(now);
    // An entry of the wrong shape is left out, and the rest stays.
    status["history"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "at": "yesterday", "outcome": "deployed" }));
    report(&world.control, &status);
    let (code, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(code, 200, "{answer}");
    assert_eq!(answer["available"], true);
    assert_eq!(answer["channel"], "main");
    assert_eq!(answer["tag"], Value::Null);
    assert_eq!(answer["paused"], false);
    assert_eq!(answer["track"], "ghcr.io/example/hub:main");
    assert_eq!(answer["checked_at"], now);
    assert_eq!(answer["updater_stale"], false);
    assert_eq!(
        answer["running"],
        json!({ "digest": "sha256:new", "revision": "abc1234", "since": now - 600 })
    );
    assert_eq!(answer["newest"]["digest"], "sha256:newer");
    assert_eq!(
        answer["roll_back_to"],
        json!({ "digest": "sha256:old", "revision": "0a0a0a0", "since": null })
    );
    assert_eq!(
        answer["notes"],
        json!([{ "revision": "def5678", "title": "Faster sign-in" }])
    );
    assert_eq!(answer["history"].as_array().unwrap().len(), 2, "{answer}");
    assert_eq!(answer["history"][1]["digest"], "sha256:old");
    assert_eq!(answer["backups"][0]["db_bytes"], 1_000);
    assert_eq!(answer["pending"], json!([]));

    // The newest is what runs: nothing newer, and no notes.
    status["newest"] = json!({ "digest": "sha256:new", "revision": "abc1234" });
    status["checked_at"] = json!(now - 16 * 60);
    report(&world.control, &status);
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["newest"], Value::Null, "{answer}");
    assert_eq!(answer["notes"], json!([]));
    // Three missed runs: the updater has stopped.
    assert_eq!(answer["updater_stale"], true);

    // Nothing ran before what runs (or only what runs): nothing to roll back to.
    for previous in [Value::Null, json!({ "digest": "sha256:new" })] {
        status["previous"] = previous;
        report(&world.control, &status);
        let (_, answer) = get(&world, Some(&cookie)).await;
        assert_eq!(answer["roll_back_to"], Value::Null, "{answer}");
    }

    // The operator's wish is what the screen shows, over what the updater still follows, and
    // what it asked that the updater has not answered is pending.
    std::fs::write(
        world.control.join("wish.json"),
        json!({
            "channel": "tag", "tag": "v0.2.0", "paused": true,
            "update_now": "n1", "roll_back": null, "backup_now": "n2",
            "by": "dg_someone", "at": now
        })
        .to_string(),
    )
    .unwrap();
    status["done"] = json!({ "update_now": "n1", "roll_back": null, "backup_now": "n0" });
    report(&world.control, &status);
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["channel"], "tag", "{answer}");
    assert_eq!(answer["tag"], "v0.2.0");
    assert_eq!(answer["paused"], true);
    assert_eq!(answer["pending"], json!(["backup_now"]));
}
