//! The one-time offer to make the same login on the suite's other products (ADR 0006, 0020): never
//! offered without an issuer, offered once the account is complete, its answer recorded, nothing
//! sent, and never offered again.

use serde_json::json;

use super::{code, get, person, post};
use crate::commercial::tenancy::tests::tenants::hosted_with;
use crate::identity::onboarding::model::IssuerView;
use crate::identity::onboarding::propagation::service;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_issuer_no_offer_and_an_answer_is_refused() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let made = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "eighteen_or_older") }),
        None,
    )
    .await;
    assert_eq!(made.status, 200, "{}", made.body);
    let offer = get(&hub, "/api/v1/identity/propagation", Some(&made.cookies)).await;
    assert_eq!(offer.status, 200, "{}", offer.body);
    assert_eq!(offer.body["offered"], false);
    assert!(offer.body["issuer"].is_null());
    let answer = post(
        &hub,
        "/api/v1/identity/propagation",
        json!({ "answer": "yes" }),
        Some(&made.cookies),
    )
    .await;
    assert_eq!((answer.status, code(&answer)), (409, "not_offered"));
    let signed_out = get(&hub, "/api/v1/identity/propagation", None).await;
    assert_eq!(signed_out.status, 401);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn with_an_issuer_a_complete_account_is_offered_once_and_its_yes_is_kept() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let made = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "eighteen_or_older") }),
        None,
    )
    .await;
    let account = hub
        .accounts
        .sign_in_password("ada", "a long and unusual passphrase")
        .await
        .unwrap();
    let issuer = IssuerView {
        url: "https://id.example.test".into(),
    };
    let offer = service::propagation(&hub.accounts, &account.id, Some(issuer.clone()))
        .await
        .unwrap();
    assert!(offer.offered, "{offer:?}");
    let sent: Vec<(&str, &str)> = offer
        .sends
        .iter()
        .map(|field| (field.field.as_str(), field.value.as_str()))
        .collect();
    assert_eq!(
        sent,
        [
            ("username", "ada"),
            ("email", "ada@example.com"),
            ("first_name", "Ada"),
            ("last_name", "Lovelace")
        ]
    );
    assert!(
        !format!("{offer:?}").contains("passphrase"),
        "the password is never sent"
    );
    crate::identity::onboarding::propagation::store::keep(
        &hub.accounts,
        &account.id,
        &issuer.url,
        "yes",
        &service::FIELDS,
        1_800_000_000,
    )
    .await
    .unwrap();
    let after = service::propagation(&hub.accounts, &account.id, Some(issuer))
        .await
        .unwrap();
    assert!(!after.offered, "asked once");
    assert_eq!(after.answer.as_deref(), Some("yes"));
    drop(made);
}
