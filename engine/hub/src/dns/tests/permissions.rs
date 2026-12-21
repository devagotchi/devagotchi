//! Who may see and set the service's DNS: its operator, and staff by their roles' permissions
//! (`service:read` to see, `service:manage` to set); a customer finds nothing, a signed-out
//! browser is asked to sign in, and nothing changes from another site.

use serde_json::json;

use super::answer::by_hand;
use super::{fix, fix_from, get, holding, operator, refused, world};
use crate::dns::model::DNS_PATH;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_see_the_records_by_their_roles_and_only_service_manage_sets_them() {
    let world = or_skip!(world());
    by_hand(&world);
    let all = json!({ "hosts": [], "replace": [] });

    // Support holds service:read and not service:manage: it sees, and is told why it may not set.
    let (_, support) = holding(&world, "support@example.com", "support").await;
    let (status, answer) = get(&world, Some(&support)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "read");
    assert_eq!(answer["can_change"], false);
    let answer = fix(&world, &support, all.clone()).await;
    refused(&answer, 403, "not_permitted", DNS_PATH);
    let message = answer.1["error"]["message"].as_str().unwrap();
    assert!(message.contains("service:manage"), "{message}");
    assert!(world.cloudflare.writes().is_empty());

    // Operations holds service:manage: it sets them.
    let (_, operations) = holding(&world, "ops@example.com", "operations").await;
    let (_, answer) = get(&world, Some(&operations)).await;
    assert_eq!(answer["can_change"], true, "{answer}");
    let (status, answer) = fix(&world, &operations, all).await;
    assert_eq!(status, 200, "{answer}");
    assert!(!world.cloudflare.writes().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_customer_finds_nothing_a_stranger_is_asked_to_sign_in_and_another_site_sets_nothing() {
    let world = or_skip!(world());
    by_hand(&world);
    let all = json!({ "hosts": [], "replace": [] });

    // A customer: the empty answer Cloud Admin gives anyone who does not run the hub.
    let accounts = &world.hub.accounts;
    let customer = accounts
        .sign_up_password("customer@example.com", "a long enough password")
        .await
        .unwrap();
    let customer = format!(
        "dg_session={}",
        accounts.open_session(&customer.id, None).await.unwrap()
    );
    let (status, answer) = get(&world, Some(&customer)).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["error"]["code"], "not_found");
    let (status, _) = fix(&world, &customer, all.clone()).await;
    assert_eq!(status, 404);

    // Signed out: asked to sign in, and led back to the screen after.
    let (status, answer) = get(&world, None).await;
    assert_eq!(status, 401, "{answer}");
    assert_eq!(answer["error"]["code"], "sign_in_required");
    assert!(
        answer["error"]["next"]
            .as_str()
            .unwrap()
            .ends_with("return_to=%2Fcloud%2Fsettings%2Fdns"),
        "{answer}"
    );

    // The operator, from another site or with no origin: nothing changes.
    let (_, operator) = operator(&world).await;
    refused(
        &fix_from(&world, &operator, "https://elsewhere.example", all.clone()).await,
        403,
        "not_from_this_hub",
        DNS_PATH,
    );
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/dns/fix", world.hub.url))
        .header(reqwest::header::COOKIE, &operator)
        .json(&all)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    let cross = world
        .hub
        .http
        .get(format!("{}/api/v1/dns", world.hub.url))
        .header("sec-fetch-site", "cross-site")
        .header(reqwest::header::COOKIE, &operator)
        .send()
        .await
        .unwrap();
    assert_eq!(cross.status(), 403);
    assert!(world.cloudflare.writes().is_empty(), "nothing was changed");

    // From the panel's own page, the operator sets them.
    let (status, answer) = fix(&world, &operator, all).await;
    assert_eq!(status, 200, "{answer}");
}
