//! `updates_set` and `updates_act`: the operator's change merged into the wish, written whole and
//! renamed into place, each on the audit chain; and every refusal, with nothing written.

use serde_json::{Value, json};

use super::{World, deployed_report, files, operator, post, refused, report, wish, world};
use crate::deployment::updates::service::now;

/// The latest events of the hub's home tenant: where operator changes are audited.
async fn chain(world: &World) -> Vec<(String, String, String)> {
    let accounts = &world.hub.accounts;
    let home = accounts.home_tenant().await.unwrap();
    accounts
        .events(&home, 20)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.actor, event.event, event.detail))
        .collect()
}

fn hex_nonce(value: &Value) -> String {
    let nonce = value.as_str().unwrap_or_else(|| panic!("a nonce: {value}"));
    assert_eq!(nonce.len(), 32, "{nonce}");
    assert!(
        nonce.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "{nonce}"
    );
    nonce.to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_channel_and_each_act_are_merged_into_the_wish_and_audited() {
    let world = or_skip!(world(true));
    let (me, cookie) = operator(&world).await;
    report(&world.control, &deployed_report(now()));

    // The channel and the pause: the wish written whole, renamed into place, nothing left beside it.
    let (status, answer) = post(
        &world,
        "set",
        &cookie,
        json!({ "channel": "tag", "tag": "v0.2.0", "paused": true }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["channel"], "tag");
    assert_eq!(answer["tag"], "v0.2.0");
    assert_eq!(answer["paused"], true);
    assert_eq!(answer["can_change"], true);
    assert_eq!(files(&world.control), ["status.json", "wish.json"]);
    let written = wish(&world.control);
    assert_eq!(written["channel"], "tag");
    assert_eq!(written["tag"], "v0.2.0");
    assert_eq!(written["paused"], true);
    assert_eq!(written["by"], me.as_str());
    assert!(written["at"].as_i64().unwrap() >= now() - 5, "{written}");
    for act in ["update_now", "roll_back", "backup_now"] {
        assert_eq!(written[act], Value::Null, "{written}");
    }
    assert!(chain(&world).await.contains(&(
        me.clone(),
        "updates.changed".into(),
        "channel tag v0.2.0, paused".into()
    )));

    // An act: a new nonce, the channel kept; another act keeps the first one's nonce.
    let (status, answer) = post(&world, "act", &cookie, json!({ "act": "update_now" })).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["pending"], json!(["update_now"]));
    let written = wish(&world.control);
    let first = hex_nonce(&written["update_now"]);
    assert_eq!(written["channel"], "tag");
    assert_eq!(written["paused"], true);
    let (status, answer) = post(&world, "act", &cookie, json!({ "act": "backup_now" })).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["pending"], json!(["update_now", "backup_now"]));
    let written = wish(&world.control);
    assert_eq!(written["update_now"], first.as_str());
    let backup = hex_nonce(&written["backup_now"]);
    let events = chain(&world).await;
    assert!(events.contains(&(me.clone(), "updates.update_now".into(), first.clone())));
    assert!(events.contains(&(me.clone(), "updates.backup_now".into(), backup)));

    // Asked again, a new nonce: the updater answers each ask once.
    post(&world, "act", &cookie, json!({ "act": "update_now" })).await;
    let again = hex_nonce(&wish(&world.control)["update_now"]);
    assert_ne!(again, first);

    // Back to a channel without a pin: the tag goes, the asks stay.
    let (status, _) = post(
        &world,
        "set",
        &cookie,
        json!({ "channel": "release", "tag": "v9.9.9", "paused": false }),
    )
    .await;
    assert_eq!(status, 200);
    let written = wish(&world.control);
    assert_eq!(written["channel"], "release");
    assert_eq!(written["tag"], Value::Null);
    assert_eq!(written["update_now"], again.as_str());
    assert_eq!(files(&world.control), ["status.json", "wish.json"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_that_does_not_check_out_is_refused_and_nothing_is_written() {
    let world = or_skip!(world(true));
    let (_, cookie) = operator(&world).await;
    report(&world.control, &deployed_report(now()));
    let set = |body: Value| post(&world, "set", &cookie, body);
    refused(
        &set(json!({ "channel": "nightly", "tag": null, "paused": false })).await,
        400,
        "invalid_channel",
    );
    refused(
        &set(json!({ "channel": "tag", "tag": null, "paused": false })).await,
        400,
        "invalid_tag",
    );
    let too_long = format!("v1{}", "0".repeat(63));
    for tag in ["0.2.0", "va.1", "v1/../x", "v1 2", too_long.as_str()] {
        refused(
            &set(json!({ "channel": "tag", "tag": tag, "paused": false })).await,
            400,
            "invalid_tag",
        );
    }
    refused(
        &set(json!({ "channel": "main", "paused": false, "extra": 1 })).await,
        400,
        "invalid_request",
    );
    refused(&set(json!("main")).await, 400, "invalid_request");
    let act = |body: Value| post(&world, "act", &cookie, body);
    refused(&act(json!({ "act": "reboot" })).await, 400, "unknown_act");
    refused(&act(json!({})).await, 400, "invalid_request");
    assert_eq!(files(&world.control), ["status.json"]);

    // The longest version that checks out: 64 characters.
    let longest = format!("v1{}", "0".repeat(62));
    let (status, _) = set(json!({ "channel": "tag", "tag": longest, "paused": false })).await;
    assert_eq!(status, 200);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_roll_back_needs_an_earlier_version_and_an_act_needs_the_updaters_report() {
    let world = or_skip!(world(true));
    let (_, cookie) = operator(&world).await;

    // Before the updater's first report an act cannot keep the channel it does not know.
    refused(
        &post(&world, "act", &cookie, json!({ "act": "backup_now" })).await,
        409,
        "updates_unavailable",
    );
    refused(
        &post(&world, "act", &cookie, json!({ "act": "roll_back" })).await,
        409,
        "nothing_to_roll_back",
    );

    // The updater names no version before what runs: nothing to return to.
    let now = now();
    let mut status = deployed_report(now);
    status["previous"] = Value::Null;
    report(&world.control, &status);
    refused(
        &post(&world, "act", &cookie, json!({ "act": "roll_back" })).await,
        409,
        "nothing_to_roll_back",
    );
    assert_eq!(files(&world.control), ["status.json"]);

    // An act with no wish yet keeps what the updater follows.
    let (code, answer) = post(&world, "act", &cookie, json!({ "act": "backup_now" })).await;
    assert_eq!(code, 200, "{answer}");
    let written = wish(&world.control);
    assert_eq!(written["channel"], "main");
    assert_eq!(written["paused"], false);
    hex_nonce(&written["backup_now"]);

    // With a version before what runs, the roll back is asked.
    report(&world.control, &deployed_report(now));
    let (code, answer) = post(&world, "act", &cookie, json!({ "act": "roll_back" })).await;
    assert_eq!(code, 200, "{answer}");
    hex_nonce(&wish(&world.control)["roll_back"]);
    assert_eq!(answer["pending"], json!(["roll_back", "backup_now"]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hub_without_a_control_folder_refuses_every_change() {
    let world = or_skip!(world(false));
    let (_, cookie) = operator(&world).await;
    refused(
        &post(
            &world,
            "set",
            &cookie,
            json!({ "channel": "release", "tag": null, "paused": false }),
        )
        .await,
        409,
        "updates_unavailable",
    );
    refused(
        &post(&world, "act", &cookie, json!({ "act": "update_now" })).await,
        409,
        "updates_unavailable",
    );
    assert!(!world.control.exists());
}
