//! Who may see and steer the hub's updates: its operator, and staff by their roles' permissions
//! (`service:read` to see, `service:manage` to change); a customer finds nothing, a signed-out
//! browser is asked to sign in, and nothing changes from another site.

use serde_json::json;

use super::{
    deployed_report, files, get, holding, operator, post, post_from, refused, report, world,
};
use crate::deployment::updates::service::now;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_see_the_updates_by_their_roles_and_only_service_manage_changes_them() {
    let world = or_skip!(world(true));
    report(&world.control, &deployed_report(now()));
    let set = json!({ "channel": "release", "tag": null, "paused": true });

    // Billing holds service:read and not service:manage: it sees, and is told why it may not change.
    let (billing_id, billing) = holding(&world, "billing@example.com", "billing").await;
    let (status, answer) = get(&world, Some(&billing)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["available"], true);
    assert_eq!(answer["can_change"], false);
    for (path, body) in [
        ("set", set.clone()),
        ("act", json!({ "act": "update_now" })),
    ] {
        let answer = post(&world, path, &billing, body).await;
        refused(&answer, 403, "not_permitted");
        let message = answer.1["error"]["message"].as_str().unwrap();
        assert!(message.contains("service:manage"), "{message}");
    }
    assert_eq!(files(&world.control), ["status.json"]);

    // Operations holds service:manage: it changes them.
    let (_, operations) = holding(&world, "ops@example.com", "operations").await;
    let (_, answer) = get(&world, Some(&operations)).await;
    assert_eq!(answer["can_change"], true, "{answer}");
    let (status, answer) = post(&world, "set", &operations, set.clone()).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["paused"], true);

    // Support sees them too (service:read) and changes nothing.
    let (_, support) = holding(&world, "support@example.com", "support").await;
    let (status, answer) = get(&world, Some(&support)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["can_change"], false);

    // The role taken away: off the staff, the screen is not there for them.
    assert!(
        world
            .hub
            .accounts
            .authz()
            .revoke(&billing_id, "billing", "server")
            .await
            .unwrap()
    );
    let (status, answer) = get(&world, Some(&billing)).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["error"]["code"], "not_found");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_customer_finds_nothing_a_stranger_is_asked_to_sign_in_and_another_site_changes_nothing()
{
    let world = or_skip!(world(true));
    report(&world.control, &deployed_report(now()));
    let set = json!({ "channel": "release", "tag": null, "paused": true });

    // A customer: the empty answer Cloud Admin gives anyone who does not run the hub.
    let customer = world.hub.first_connect("Claude").await;
    let (status, answer) = get(&world, Some(&customer.cookie)).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["error"]["code"], "not_found");
    let (status, _) = post(&world, "set", &customer.cookie, set.clone()).await;
    assert_eq!(status, 404);

    // Signed out: asked to sign in, and led back to the screen after.
    let (status, answer) = get(&world, None).await;
    assert_eq!(status, 401, "{answer}");
    assert_eq!(answer["error"]["code"], "sign_in_required");
    assert!(
        answer["error"]["next"]
            .as_str()
            .unwrap()
            .ends_with("return_to=%2Fcloud%2Fsettings%2Fupdates"),
        "{answer}"
    );

    // The operator, from another site or with no origin: nothing changes.
    let (_, operator) = operator(&world).await;
    refused(
        &post_from(
            &world,
            "set",
            &operator,
            "https://elsewhere.example",
            set.clone(),
        )
        .await,
        403,
        "not_from_this_hub",
    );
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/updates/act", world.hub.url))
        .header(reqwest::header::COOKIE, &operator)
        .json(&json!({ "act": "update_now" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    let cross = world
        .hub
        .http
        .get(format!("{}/api/v1/updates", world.hub.url))
        .header("sec-fetch-site", "cross-site")
        .header(reqwest::header::COOKIE, &operator)
        .send()
        .await
        .unwrap();
    assert_eq!(cross.status(), 403);
    assert_eq!(files(&world.control), ["status.json"]);

    // From its own page, the operator changes it.
    let (status, answer) = post(&world, "set", &operator, set).await;
    assert_eq!(status, 200, "{answer}");
}
