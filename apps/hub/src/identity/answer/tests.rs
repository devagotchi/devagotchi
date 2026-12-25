//! The one answer (`identity_session_get`, ADR 0027 point 2) through the whole router: what each
//! caller holds and what is on for them, a flag's rule reaching it at once; `access.changed` on
//! an account's stream when a role is given, changed or taken and when its space's plan is set;
//! and the stream watched live, sending it as it happens. On the test Postgres.

use std::time::Duration;

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};
use crate::engine::events::service::Events;
use crate::identity::authz::model::Permission;
use crate::ops::flags::model::{Condition, Rule, Value as FlagValue};

async fn session(hub: &Hosted, cookie: Option<&str>) -> Value {
    let response = hub.get("/api/v1/identity/session", cookie).await;
    assert_eq!(response.status().as_u16(), 200);
    response.json().await.unwrap()
}

/// A customer signed up with a password, signed in: their id, tenant and cookie.
async fn customer(hub: &Hosted, email: &str) -> (String, String, String) {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    let token = hub.accounts.open_session(&account.id, None).await.unwrap();
    (account.id, account.tenant, format!("dg_session={token}"))
}

/// The keys of every flag the UI is given.
fn ui_flags() -> Vec<String> {
    let mut keys: Vec<String> = crate::ops::flags::model::registry()
        .filter(|flag| flag.ui)
        .map(|flag| flag.key.to_string())
        .collect();
    keys.sort();
    keys
}

fn keys(object: &Value) -> Vec<String> {
    object.as_object().unwrap().keys().cloned().collect()
}

#[test]
fn a_permission_is_its_name_on_the_wire() {
    for permission in Permission::ALL {
        let wire = serde_json::to_value(permission).unwrap();
        assert_eq!(wire, json!(permission.as_str()));
        assert_eq!(
            serde_json::from_value::<Permission>(wire).unwrap(),
            permission
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_one_answer_says_what_each_caller_holds_and_what_is_on_for_them() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    // Signed out: nothing held, every flag the UI is given, no entitlements yet.
    let out = session(&hub, None).await;
    assert_eq!(out["signed_in"], false);
    assert_eq!(out["permissions"], json!([]));
    assert_eq!(keys(&out["flags"]), ui_flags());
    assert_eq!(out["entitlements"], json!({}));
    assert_eq!(out["flags"]["tenancy.sign_up"], "waiting_list");

    // A customer holds no permission; the owner holds every one.
    let (ada, _, ada_cookie) = customer(&hub, "ada@example.com").await;
    let mine = session(&hub, Some(&ada_cookie)).await;
    assert_eq!(mine["signed_in"], true);
    assert_eq!(mine["staff"], false);
    assert_eq!(mine["permissions"], json!([]));
    assert_eq!(keys(&mine["flags"]), ui_flags());
    let owner = session(&hub, Some(&operator_cookie(&hub).await)).await;
    let every: Vec<&str> = Permission::ALL.iter().map(|p| p.as_str()).collect();
    let mut held: Vec<&str> = owner["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect();
    held.sort_unstable();
    let mut every_sorted = every.clone();
    every_sorted.sort_unstable();
    assert_eq!(held, every_sorted);

    // A role given shows at once: Support's permissions, no more.
    hub.accounts
        .authz()
        .grant(&ada, "support", "server", None)
        .await
        .unwrap();
    let support = session(&hub, Some(&ada_cookie)).await;
    assert_eq!(support["staff"], true);
    assert_eq!(
        support["permissions"],
        json!([
            "service:read",
            "customers:read",
            "staff:read",
            "audit:read",
            "support:access",
            "requests:read",
            "requests:answer"
        ])
    );

    // Each flag as the evaluator answers it for this caller; a rule set for one account reaches
    // that account's answer at once and no one else's.
    let before = owner["flags"]["notify.push"].clone();
    hub.config
        .flags()
        .set(
            "server",
            crate::clients::notify::model::PUSH.key,
            &[Rule {
                when: vec![Condition::Account(ada.clone())],
                value: FlagValue::Bool(!before.as_bool().unwrap()),
            }],
        )
        .await
        .unwrap();
    let turned = session(&hub, Some(&ada_cookie)).await;
    assert_eq!(turned["flags"]["notify.push"], !before.as_bool().unwrap());
    let others = session(&hub, Some(&operator_cookie(&hub).await)).await;
    assert_eq!(others["flags"]["notify.push"], before);
}

/// The `why` of every `access.changed` on `account`'s stream, oldest first.
async fn changed(hub: &Hosted, tenant: &str, account: &str) -> Vec<String> {
    Events::new(hub.accounts.store().clone())
        .since(tenant, account, 0, 200)
        .await
        .unwrap()
        .into_iter()
        .filter(|event| event.kind == "access.changed")
        .map(|event| event.facts["why"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_role_given_changed_or_taken_and_a_plan_set_are_on_the_accounts_stream() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let (ada, tenant, _) = customer(&hub, "ada@example.com").await;
    let (bea, bea_tenant, _) = customer(&hub, "bea@example.com").await;
    let authz = hub.accounts.authz();
    authz.grant(&ada, "support", "server", None).await.unwrap();
    assert_eq!(changed(&hub, &tenant, &ada).await, ["role"]);
    assert!(changed(&hub, &bea_tenant, &bea).await.is_empty());

    // A role of the service's own, changed: whoever holds it is told.
    let owner = hub.config.owner_id().map(str::to_string);
    let every: std::collections::BTreeSet<Permission> = Permission::ALL.into_iter().collect();
    let by = owner.as_deref().unwrap_or("server");
    let role = authz
        .make_role(by, &every, "Helpers", "", &["customers:read".into()])
        .await
        .unwrap();
    authz.grant(&bea, &role, "server", None).await.unwrap();
    authz
        .edit_role(
            by,
            &every,
            &role,
            "Helpers",
            "",
            &["customers:read".into(), "staff:read".into()],
        )
        .await
        .unwrap();
    assert_eq!(changed(&hub, &bea_tenant, &bea).await, ["role", "role"]);
    assert_eq!(
        changed(&hub, &tenant, &ada).await,
        ["role"],
        "Ada holds no Helpers"
    );

    assert!(authz.revoke(&ada, "support", "server").await.unwrap());
    assert_eq!(changed(&hub, &tenant, &ada).await, ["role", "role"]);

    // Their space's plan set: everyone in it is told.
    hub.accounts
        .set_plan(&tenant, "pro", "server")
        .await
        .unwrap();
    assert_eq!(changed(&hub, &tenant, &ada).await, ["role", "role", "plan"]);
    assert_eq!(changed(&hub, &bea_tenant, &bea).await, ["role", "role"]);
}

/// Read `response`'s server-sent events until one holds `wanted`, or fail after a few seconds.
async fn until(response: &mut reqwest::Response, wanted: &str, read: &mut String) {
    let found = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if read.contains(wanted) {
                return;
            }
            let chunk = response
                .chunk()
                .await
                .unwrap()
                .expect("the stream stays open");
            read.push_str(&String::from_utf8_lossy(&chunk));
        }
    })
    .await;
    assert!(found.is_ok(), "no {wanted:?} in: {read}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_stream_watched_live_says_access_changed_as_it_happens() {
    let Some(url) = crate::engine::store::testing::empty_postgres().await else {
        return;
    };
    let hub = hub_on(Some(&url), None).await.unwrap();
    hub.config.live_events().serve(&url).await.unwrap();
    let (ada, _, cookie) = customer(&hub, "ada@example.com").await;
    // Something kept before the page opened is the list's, not the live stream's.
    hub.accounts
        .authz()
        .grant(&ada, "read-only", "server", None)
        .await
        .unwrap();
    let mut response = hub
        .http
        .get(format!("{}/api/v1/activity", hub.url))
        .header(header::ACCEPT, "text/event-stream")
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    let mut read = String::new();

    // A role given now arrives, kept, with its seq as its id.
    hub.accounts
        .authz()
        .grant(&ada, "support", "server", None)
        .await
        .unwrap();
    until(&mut response, "\"why\":\"role\"", &mut read).await;
    assert!(read.contains("id: ") || read.contains("id:"), "{read}");
    assert_eq!(
        read.matches("access.changed").count(),
        1,
        "only what happened after it opened: {read}"
    );

    // A flag's rules changed: everyone watching is told, with nothing kept.
    hub.config
        .flags()
        .set(
            "server",
            crate::clients::notify::model::PUSH.key,
            &[Rule {
                when: Vec::new(),
                value: FlagValue::Bool(true),
            }],
        )
        .await
        .unwrap();
    until(&mut response, "\"why\":\"flag\"", &mut read).await;
}
