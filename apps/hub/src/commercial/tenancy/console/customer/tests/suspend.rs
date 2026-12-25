//! A space suspended and resumed from a customer's page: suspended, it signs nobody in (a password,
//! a session, an AI app's token), its address answers nothing and gets no certificate; resumed, all
//! of it works as before, and an account switched off on its own stays off. The hub's own space,
//! a staff member's own and staff without `customers:manage` are refused, each in words.

use axum::http::{StatusCode, header};
use serde_json::json;

use super::{PASSWORD, call, code, customer, holding, hub, page, steps};
use crate::commercial::tenancy::hosts::store as hosts;
use crate::commercial::tenancy::tests::tenants::Hosted;
use crate::commercial::tenancy::web::tests::operator::operator_cookie;
use crate::engine::store::transaction;

/// What `host` answers to a request for the hub's health, as if it came there.
async fn at(hub: &Hosted, host: &str) -> StatusCode {
    let response = hub
        .http
        .get(format!("{}/healthz", hub.url))
        .header(header::HOST, host)
        .send()
        .await
        .unwrap();
    StatusCode::from_u16(response.status().as_u16()).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_suspended_space_signs_nobody_in_answers_no_address_and_runs_nothing_until_resumed() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (account, tenant, _) = customer(&hub, "lin@example.com").await;
    let session = hub.accounts.open_session(&account, None).await.unwrap();
    let store = hub.accounts.store();
    let host = hosts::hosts_of(store, &tenant).await.unwrap()[0].0.clone();
    // An AI app's space, suspended beside it: its token stops working.
    let person = hub.first_connect("Claude").await;
    let grant = hub
        .accounts
        .verify_access(&person.token)
        .await
        .unwrap()
        .unwrap();
    let app_space = grant.account.tenant.clone();
    assert_eq!(at(&hub, &host).await, StatusCode::OK, "the space answers");
    assert!(hosts::live_address(store, &host).await.unwrap());

    let body = json!({ "tenant": tenant, "reason": "  an unpaid   invoice " });
    let (status, suspended) =
        call(&hub, "/api/v1/tenancy/suspend", Some(body.clone()), &owner).await;
    assert_eq!(status, 200, "{suspended}");
    assert!(suspended["customer"]["suspended_at"].as_u64().unwrap() > 0);
    let body = json!({ "tenant": app_space });
    let (status, _) = call(&hub, "/api/v1/tenancy/suspend", Some(body), &owner).await;
    assert_eq!(status, 200);

    // Nobody signs in: not with a password, not with a session opened before, not an AI app.
    let refused = hub
        .accounts
        .sign_in_password("lin@example.com", PASSWORD)
        .await;
    assert_eq!(refused.unwrap_err().code, "account_disabled");
    assert!(hub.accounts.session(&session).await.unwrap().is_none());
    assert!(
        hub.accounts
            .verify_access(&person.token)
            .await
            .unwrap()
            .is_none()
    );
    // Its address answers nothing, and gets no certificate.
    assert_eq!(at(&hub, &host).await, StatusCode::NOT_FOUND);
    assert!(!hosts::live_address(store, &host).await.unwrap());
    // Accounts › Customers says so, and the chains: the space's, and the hub's with who did it.
    let (_, console) = call(&hub, "/api/v1/tenancy/console", None, &owner).await;
    let row = (console["customers"].as_array().unwrap().iter())
        .find(|row| row["tenant"] == tenant)
        .unwrap();
    assert!(row["suspended_at"].as_u64().is_some(), "{row}");
    let mine = steps(&hub, &tenant, "tenant.suspended").await;
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].detail, "an unpaid invoice");
    let home = hub.accounts.home_tenant().await.unwrap();
    let hubs = steps(&hub, &home, "tenant.suspended").await;
    assert!(
        hubs.iter()
            .any(|step| step.detail == format!("{tenant}: an unpaid invoice")),
        "{hubs:?}"
    );
    // Suspending it again changes nothing.
    let body = json!({ "tenant": tenant });
    let (status, _) = call(&hub, "/api/v1/tenancy/suspend", Some(body), &owner).await;
    assert_eq!(status, 200);
    assert_eq!(steps(&hub, &tenant, "tenant.suspended").await.len(), 1);

    // Resumed, it all works as before.
    for space in [&tenant, &app_space] {
        let body = json!({ "tenant": space });
        let (status, resumed) = call(&hub, "/api/v1/tenancy/resume", Some(body), &owner).await;
        assert_eq!(status, 200, "{resumed}");
        assert_eq!(resumed["customer"].get("suspended_at"), None);
    }
    let back = hub
        .accounts
        .sign_in_password("lin@example.com", PASSWORD)
        .await;
    assert_eq!(back.unwrap().id, account);
    assert!(
        hub.accounts
            .verify_access(&person.token)
            .await
            .unwrap()
            .is_some()
    );
    assert_eq!(at(&hub, &host).await, StatusCode::OK);
    assert!(hosts::live_address(store, &host).await.unwrap());
    assert_eq!(steps(&hub, &tenant, "tenant.resumed").await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resuming_switches_on_only_the_accounts_the_suspension_switched_off() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (account, tenant, _) = customer(&hub, "lin@example.com").await;
    // Switched off on its own before the space is suspended.
    let store = hub.accounts.store();
    transaction!(store, |c| {
        store.scope(c, &tenant).await?;
        sqlx::query("UPDATE auth_accounts SET disabled_at = 1 WHERE id = $1")
            .bind(&account)
            .execute(&mut *c)
            .await?;
        Ok(())
    })
    .unwrap();
    for path in ["/api/v1/tenancy/suspend", "/api/v1/tenancy/resume"] {
        let (status, _) = call(&hub, path, Some(json!({ "tenant": tenant })), &owner).await;
        assert_eq!(status, 200, "{path}");
    }
    let still = hub.accounts.get(&account).await.unwrap().unwrap();
    assert_eq!(still.disabled_at, Some(1), "it stays off");
    assert!(
        page(&hub, &tenant, &owner).await["customer"]
            .get("suspended_at")
            .is_none()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_hubs_own_space_a_staff_members_own_and_staff_without_customers_manage_are_refused() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, tenant, _) = customer(&hub, "lin@example.com").await;
    let home = hub.accounts.home_tenant().await.unwrap();
    let (_, own, admin) = holding(&hub, "admin@example.com", "admin").await;
    for path in ["/api/v1/tenancy/suspend", "/api/v1/tenancy/resume"] {
        // The hub's own space is no customer's, for an Admin; for its owner, their own.
        let refused = call(&hub, path, Some(json!({ "tenant": home })), &admin).await;
        assert_eq!(
            code(&refused),
            (404, "unknown_tenant"),
            "{path}: {}",
            refused.1
        );
        let refused = call(&hub, path, Some(json!({ "tenant": home })), &owner).await;
        assert_eq!(code(&refused), (409, "own_space"), "{path}: {}", refused.1);
    }
    // The hub's own space and its owner run on.
    assert!(steps(&hub, &home, "tenant.suspended").await.is_empty());
    let (status, _) = call(&hub, "/api/v1/tenancy/console", None, &owner).await;
    assert_eq!(status, 200, "the owner still signs in");
    // An Admin does not suspend their own space from here.
    let refused = call(
        &hub,
        "/api/v1/tenancy/suspend",
        Some(json!({ "tenant": own })),
        &admin,
    )
    .await;
    assert_eq!(code(&refused), (409, "own_space"));
    // A reason past its length is refused, and nothing changes.
    let long = json!({ "tenant": tenant, "reason": "x".repeat(201) });
    let refused = call(&hub, "/api/v1/tenancy/suspend", Some(long), &owner).await;
    assert_eq!(code(&refused), (400, "invalid_reason"));
    // Support reads customers and suspends none, told which permission it needs.
    let (_, _, support) = holding(&hub, "support@example.com", "support").await;
    for path in ["/api/v1/tenancy/suspend", "/api/v1/tenancy/resume"] {
        let refused = call(&hub, path, Some(json!({ "tenant": tenant })), &support).await;
        assert_eq!(code(&refused), (403, "not_permitted"), "{path}");
        let message = refused.1["error"]["message"].as_str().unwrap();
        assert!(message.contains("customers:manage"), "{message}");
    }
    assert!(steps(&hub, &tenant, "tenant.suspended").await.is_empty());
    assert!(
        page(&hub, &tenant, &owner).await["customer"]
            .get("suspended_at")
            .is_none()
    );
}
