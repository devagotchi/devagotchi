//! An edition's operator page asks the hub through its handle (`extensions::HubHandle`,
//! increment 363, cloud edition C18): mounted with `mount_with`, its route learns who the
//! signed-in operator is and what every tenant used, and answers in the hub's own page;
//! anyone else gets the empty 404 an unknown path gets. Billing's seams (cloud edition C4): the
//! person signed in and their tenant, the hub's store, its vault (a secret sealed for one name
//! opens for that name alone) and its plans, putting a tenant on a paid one. On the test
//! Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderMap, StatusCode},
    routing::get,
};
use serde_json::json;

use super::operator::{operator_cookie, site_dir};
use crate::commercial::extensions::{Extensions, HubHandle, RouteMount};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with_edition};

/// An edition's page: the operator's id and how many tenants the usage lists.
struct Edition;

impl RouteMount for Edition {
    fn mount_with(&self, router: Router, hub: HubHandle) -> Router {
        let seams = hub.clone();
        let router = router.route(
            "/edition/pay",
            get(move |headers: HeaderMap| {
                let hub = seams.clone();
                async move {
                    let Some(person) = hub.person(&headers).await else {
                        return HubHandle::hidden();
                    };
                    let tenant = person.tenant.clone().unwrap();
                    // The vault: sealed for one name, opened for that name alone.
                    let sealed = hub.seal("billing:stripe", "sk_test_secret").unwrap();
                    assert!(!sealed.contains("sk_test_secret"));
                    assert_eq!(
                        hub.open("billing:stripe", &sealed).as_deref(),
                        Some("sk_test_secret")
                    );
                    assert_eq!(hub.open("billing:paypal", &sealed), None);
                    assert!(hub.store().is_some());
                    // A payment puts the person's tenant on the paid plan.
                    let plans = hub.plans();
                    // The hub's own site's plans, not the built-in site's.
                    let ids: Vec<&str> = plans.iter().map(|plan| plan.id.as_str()).collect();
                    assert_eq!(ids, ["free", "pro"]);
                    let paid = plans.iter().find(|plan| !plan.default).unwrap();
                    hub.set_plan(&tenant, &paid.id, "paid", "billing:stripe")
                        .await
                        .unwrap();
                    assert!(
                        hub.set_plan(&tenant, &paid.id, "gift", "billing:stripe")
                            .await
                            .is_err()
                    );
                    HubHandle::page(StatusCode::OK, "Paid", &HubHandle::escape(&paid.id))
                }
            }),
        );
        let permitted = hub.clone();
        let router = router.route(
            "/edition/billing",
            get(move |headers: HeaderMap| {
                let hub = permitted.clone();
                async move {
                    // A name no permission has is nobody's.
                    assert_eq!(hub.permitted(&headers, "billing:everything").await, None);
                    match hub.permitted(&headers, "billing:manage").await {
                        Some(id) => {
                            HubHandle::page(StatusCode::OK, "Billing", &HubHandle::escape(&id))
                        }
                        None => HubHandle::hidden(),
                    }
                }
            }),
        );
        router.route(
            "/edition/usage",
            get(move |headers: HeaderMap| {
                let hub = hub.clone();
                async move {
                    let Some(operator) = hub.operator(&headers).await else {
                        return HubHandle::hidden();
                    };
                    let usage = hub.usage(7).await.unwrap();
                    let body = format!(
                        "<h1>Edition</h1><p id=\"who\">{}</p><p id=\"tenants\">{}</p>",
                        HubHandle::escape(&operator),
                        usage.tenants.len()
                    );
                    HubHandle::page(StatusCode::OK, "Edition", &body)
                }
            }),
        )
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_editions_page_asks_the_hub_who_the_operator_is_and_what_everyone_used() {
    let stores: Vec<Option<String>> = crate::engine::store::testing::empty_postgres()
        .await
        .into_iter()
        .map(Some)
        .collect();
    for store in stores {
        let edition = Extensions::core().with_routes(Arc::new(Edition));
        let hub = or_skip!(hosted_with_edition(
            store.as_deref(),
            |dir, _| {
                // A free plan everyone starts on, and a paid one a payment moves them to.
                let site = site_dir(dir, None, |value| {
                    value["plans"] = json!([
                        { "id": "free", "name": "Free", "price": "Free", "default": true,
                          "limits": { "projects": 1, "machines": 2 } },
                        { "id": "pro", "name": "Pro", "price": "$20",
                          "limits": { "projects": "unlimited", "machines": 5 } }
                    ]);
                });
                json!({ "operators": ["github:42"], "site": { "dir": site.to_string_lossy() } })
            },
            edition
        ));
        asks(hub).await;
    }
}

async fn asks(hub: Hosted) {
    let operator = operator_cookie(&hub).await;
    let mut person = hub.first_connect("Claude").await;
    hub.call(&mut person, "whoami", json!({})).await;
    hub.hub.analytics.as_ref().unwrap().flush().await;

    let (status, html) = Hosted::text(hub.get("/edition/usage", Some(&operator)).await).await;
    assert_eq!(status, 200, "{html}");
    let operator_id = hub.config.owner_id().unwrap();
    for expected in [
        "<h1>Edition</h1>",
        &format!("<p id=\"who\">{operator_id}</p>"),
        "<p id=\"tenants\">1</p>",
        "<!doctype html>",
    ] {
        assert!(
            html.to_lowercase().contains(&expected.to_lowercase()),
            "{expected:?} in {html}"
        );
    }
    let (missing, _) = Hosted::text(hub.get("/no-such-page", None).await).await;
    for cookie in [None, Some(person.cookie.as_str())] {
        let (status, body) = Hosted::text(hub.get("/edition/usage", cookie).await).await;
        assert_eq!((status, body.is_empty()), (missing, true), "{cookie:?}");
    }

    // An edition's endpoint checks its own permission: the operator, and staff holding a role
    // that includes it (Billing), pass; staff whose role does not (Support), and customers, get
    // what an unknown page gets.
    let role = |email: &'static str, role: &'static str| {
        let hub = &hub;
        async move {
            let account = hub
                .accounts
                .sign_up_password(email, "a long enough password")
                .await
                .unwrap();
            hub.accounts
                .authz()
                .grant(&account.id, role, "server", None)
                .await
                .unwrap();
            let session = hub.accounts.open_session(&account.id, None).await.unwrap();
            let staff = hub.accounts.open_staff_session(&account.id).await.unwrap();
            (
                account.id,
                format!("dg_session={session}; dg_staff={staff}"),
            )
        }
    };
    let (billing_id, billing) = role("billing@example.com", "billing").await;
    let (_, support) = role("support@example.com", "support").await;
    for (cookie, allowed) in [
        (operator.as_str(), true),
        (billing.as_str(), true),
        (support.as_str(), false),
        (person.cookie.as_str(), false),
    ] {
        let (status, body) = Hosted::text(hub.get("/edition/billing", Some(cookie)).await).await;
        if allowed {
            assert_eq!(status, 200, "{body}");
        } else {
            assert_eq!((status, body.is_empty()), (missing, true), "{body}");
        }
    }
    let (_, html) = Hosted::text(hub.get("/edition/billing", Some(&billing)).await).await;
    assert!(html.contains(&billing_id), "{html}");

    // Billing's seams, for the person signed in: their tenant goes on the paid plan.
    assert_eq!(
        hub.get("/edition/pay", None).await.status().as_u16(),
        missing
    );
    let (status, html) = Hosted::text(hub.get("/edition/pay", Some(&person.cookie)).await).await;
    assert_eq!(status, 200, "{html}");
    let who =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut person, "whoami", json!({})).await);
    assert_eq!(who["plan"], "pro", "{who}");
}
