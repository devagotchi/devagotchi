//! The welcome sent again from a customer's page (`tenancy_welcome_send`): a customer staff added
//! who has not chosen a password gets a fresh link, handed over on a hub without mail, and only the
//! newest link works; once they chose their password, and for a customer who signed up themselves,
//! it is refused in words; staff without `customers:manage` are refused.

use serde_json::json;

use super::page::grace;
use super::{call, code, customer, holding, hub, page, steps};
use crate::commercial::tenancy::web::tests::operator::operator_cookie;

/// The welcome link's token, after `/join#`.
fn token_in(link: &str) -> String {
    let at = link.find("/join#").expect("the welcome link") + "/join#".len();
    link[at..].to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_customer_added_directly_gets_a_fresh_welcome_and_only_the_newest_link_works() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, made) = call(&hub, "/api/v1/tenancy/customers", Some(grace()), &owner).await;
    let tenant = made["tenant"].as_str().unwrap();
    let first = token_in(made["link"].as_str().unwrap());

    let again = json!({ "tenant": tenant, "days": 30 });
    let (status, sent) = call(&hub, "/api/v1/tenancy/welcome", Some(again), &owner).await;
    assert_eq!(status, 200, "{sent}");
    let link = sent["link"].as_str().unwrap();
    assert_ne!(token_in(link), first, "a fresh link");
    assert_eq!(sent["mailed"], false, "handed over: this hub sends no mail");
    assert_eq!(sent["email"], "grace@example.com");
    assert!(
        sent["message"]["body"].as_str().unwrap().contains(link),
        "{sent}"
    );
    let thirty = sent["expires_at"].as_u64().unwrap() - crate::engine::system::now_secs();
    assert!(
        (30 * 86_400 - 60..=30 * 86_400).contains(&thirty),
        "{thirty}"
    );
    let shown = page(&hub, tenant, &owner).await;
    assert_eq!(shown["welcome_until"], sent["expires_at"]);
    assert_eq!(steps(&hub, tenant, "tenant.welcome_sent").await.len(), 1);

    // The old link no longer works; the new one does, once.
    let old = json!({ "token": first });
    let refused = call(&hub, "/api/v1/identity/join", Some(old), "").await;
    assert_eq!(code(&refused), (400, "invalid_link"));
    let token = token_in(link);
    let (status, check) = call(
        &hub,
        "/api/v1/identity/join",
        Some(json!({ "token": token })),
        "",
    )
    .await;
    assert_eq!(status, 200, "{check}");
    let password = json!({ "token": token, "password": "the harbour lights at dawn" });
    let (status, _) = call(&hub, "/api/v1/identity/join/password", Some(password), "").await;
    assert_eq!(status, 200);
    let shown = page(&hub, tenant, &owner).await;
    assert_eq!(
        (&shown["password"], &shown["welcome_until"]),
        (&json!(true), &json!(null))
    );

    // Once she chose her password, a welcome is not needed.
    let again = json!({ "tenant": tenant, "days": 7 });
    let refused = call(&hub, "/api/v1/tenancy/welcome", Some(again), &owner).await;
    assert_eq!(code(&refused), (409, "welcome_not_needed"), "{}", refused.1);
    assert_eq!(steps(&hub, tenant, "tenant.welcome_sent").await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_welcome_again_is_only_for_a_customer_added_directly_and_staff_who_manage_customers() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    // Someone who signed up themselves signs in as they signed up.
    let (_, signed_up, _) = customer(&hub, "lin@example.com").await;
    let again = json!({ "tenant": signed_up, "days": 7 });
    let refused = call(&hub, "/api/v1/tenancy/welcome", Some(again), &owner).await;
    assert_eq!(code(&refused), (409, "not_added_directly"), "{}", refused.1);
    // A link lives one of the form's days; a space is a customer's.
    let (_, made) = call(&hub, "/api/v1/tenancy/customers", Some(grace()), &owner).await;
    let tenant = made["tenant"].as_str().unwrap();
    let odd = call(
        &hub,
        "/api/v1/tenancy/welcome",
        Some(json!({ "tenant": tenant, "days": 3 })),
        &owner,
    );
    assert_eq!(code(&odd.await), (400, "invalid_invite"));
    let home = hub.accounts.home_tenant().await.unwrap();
    let nobody = call(
        &hub,
        "/api/v1/tenancy/welcome",
        Some(json!({ "tenant": home, "days": 7 })),
        &owner,
    );
    assert_eq!(code(&nobody.await), (404, "unknown_tenant"));
    // Suspended, nobody is welcomed in.
    let (status, _) = call(
        &hub,
        "/api/v1/tenancy/suspend",
        Some(json!({ "tenant": tenant })),
        &owner,
    )
    .await;
    assert_eq!(status, 200);
    let off = call(
        &hub,
        "/api/v1/tenancy/welcome",
        Some(json!({ "tenant": tenant, "days": 7 })),
        &owner,
    );
    assert_eq!(code(&off.await), (409, "account_disabled"));
    // Support reads customers and welcomes none.
    let (_, _, support) = holding(&hub, "support@example.com", "support").await;
    let refused = call(
        &hub,
        "/api/v1/tenancy/welcome",
        Some(json!({ "tenant": tenant, "days": 7 })),
        &support,
    );
    let refused = refused.await;
    assert_eq!(code(&refused), (403, "not_permitted"));
    assert!(steps(&hub, tenant, "tenant.welcome_sent").await.is_empty());
}
