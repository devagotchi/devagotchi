//! Cloud Admin › Service over HTTP on a hosted hub (the test Postgres): a customer finds none of
//! it; Read-only reads health and errors but neither a customer's request ids nor their traces;
//! Support opens a customer's requests only once that customer is at level 2, which Support turns
//! on (on the home tenant's chain and the customer's own) and off; level 3 is for whoever runs the
//! service; each level's limits hold.

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::Hosted;
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};
use crate::ops::observe::errors::model::ErrorRecord;
use crate::ops::observe::traces::model::{KeptBecause, SpanKind, SpanRecord, Trace};

async fn person(hub: &Hosted, email: &str, role: Option<&str>) -> (String, String, String) {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    hub.accounts
        .admit(std::slice::from_ref(&account.tenant), None, "server")
        .await
        .unwrap();
    if let Some(role) = role {
        hub.accounts
            .authz()
            .grant(&account.id, role, "server", None)
            .await
            .unwrap();
    }
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    );
    (account.id, account.tenant, cookie)
}

async fn call(hub: &Hosted, method: &str, path: &str, cookie: &str, body: Value) -> (u16, Value) {
    let url = format!("{}{path}", hub.url);
    let request = match method {
        "GET" => hub.http.get(url),
        _ => hub.http.post(url).json(&body),
    }
    .header("sec-fetch-site", "same-origin")
    .header(header::ORIGIN, &hub.url)
    .header(header::COOKIE, cookie);
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

fn code(answer: &Value) -> &str {
    answer["error"]["code"].as_str().unwrap_or("")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_role_sees_what_its_permissions_and_the_customer_s_levels_open() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (customer, customer_tenant, customer_cookie) =
        person(&hub, "customer@example.com", None).await;
    let (_, _, reader) = person(&hub, "reader@example.com", Some("read-only")).await;
    let (support_id, _, support) = person(&hub, "support@example.com", Some("support")).await;
    let store = hub.hub.audit.store().clone();
    let now_ms = crate::engine::system::now_secs() * 1000;
    let error = |request_id: &str, account: Option<&str>| ErrorRecord {
        at_ms: now_ms,
        request_id: request_id.into(),
        surface: "http",
        place: "/api/v1/machines".into(),
        code: "not_permitted".into(),
        domain: "machines".into(),
        status: 403,
        account: account.map(str::to_string),
        tenant: None,
    };
    crate::ops::observe::errors::store::put(
        &store,
        &[
            error("r-customer0001", Some(&customer)),
            error("r-anonymous001", None),
        ],
    )
    .await
    .unwrap();
    let trace = Trace {
        request_id: "r-customer0001".into(),
        at_ms: now_ms,
        duration_us: 1_500,
        method: "GET".into(),
        route: Some("/api/v1/machines".into()),
        status: 403,
        account: Some(customer.clone()),
        tenant: Some(customer_tenant.clone()),
        kept: KeptBecause::Error,
        spans: vec![SpanRecord {
            name: "SELECT machines_devices".into(),
            kind: SpanKind::Query,
            start_us: 200,
            duration_us: 300,
            depth: 1,
            fields: vec![("db.operation.name".into(), "SELECT".into())],
            whole: false,
        }],
        lines: Vec::new(),
        dropped: 0,
    };
    crate::ops::observe::traces::store::put(&store, &[trace])
        .await
        .unwrap();

    // A customer finds none of it: the same answer as a path that is not there.
    for path in [
        "/api/v1/observe/health",
        "/api/v1/observe/errors",
        "/api/v1/observe/levels",
        "/api/v1/observe/requests/r-customer0001",
    ] {
        let (status, answer) = call(&hub, "GET", path, &customer_cookie, Value::Null).await;
        assert_eq!((status, code(&answer)), (404, "not_found"), "{path}");
    }

    // Read-only: health and errors; a customer's request id withheld, and its trace not opened.
    let (status, health) = call(
        &hub,
        "GET",
        "/api/v1/observe/health?hours=1",
        &reader,
        Value::Null,
    )
    .await;
    assert_eq!(status, 200, "{health}");
    assert_eq!(health["timeline"].as_array().unwrap().len(), 60);
    assert!(health["objectives"].as_array().unwrap().len() >= 5);
    let (status, errors) = call(&hub, "GET", "/api/v1/observe/errors", &reader, Value::Null).await;
    assert_eq!(status, 200, "{errors}");
    assert_eq!(errors["total"], 2);
    assert_eq!(errors["withheld"], 1);
    let rows = errors["rows"].as_array().unwrap();
    assert!(rows.iter().any(|row| row["request_id"] == "r-anonymous001"));
    assert!(rows.iter().all(|row| row["request_id"] != "r-customer0001"));
    let (status, answer) = call(
        &hub,
        "GET",
        "/api/v1/observe/requests/r-customer0001",
        &reader,
        Value::Null,
    )
    .await;
    assert_eq!((status, code(&answer)), (404, "request_not_kept"));
    let (status, answer) = call(
        &hub,
        "POST",
        "/api/v1/observe/advanced",
        &reader,
        json!({"account": customer, "on": true}),
    )
    .await;
    assert_eq!((status, code(&answer)), (403, "not_permitted"));
    let (status, answer) = call(
        &hub,
        "POST",
        "/api/v1/observe/debug",
        &reader,
        json!({"on": true}),
    )
    .await;
    assert_eq!((status, code(&answer)), (403, "not_permitted"));

    // Support: the same until the customer is at level 2, which Support turns on for an hour.
    let (status, answer) = call(
        &hub,
        "GET",
        "/api/v1/observe/requests/r-customer0001",
        &support,
        Value::Null,
    )
    .await;
    assert_eq!((status, code(&answer)), (404, "request_not_kept"));
    let (status, answer) = call(
        &hub,
        "POST",
        "/api/v1/observe/advanced",
        &support,
        json!({"account": customer, "on": true, "hours": 25}),
    )
    .await;
    assert_eq!((status, code(&answer)), (400, "too_long"), "{answer}");
    let (status, answer) = call(
        &hub,
        "POST",
        "/api/v1/observe/advanced",
        &support,
        json!({"account": "acct_nobody", "on": true}),
    )
    .await;
    assert_eq!(
        (status, code(&answer)),
        (400, "unknown_account"),
        "{answer}"
    );
    let (status, changed) = call(
        &hub,
        "POST",
        "/api/v1/observe/advanced",
        &support,
        json!({"account": customer, "on": true, "hours": 1}),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    let window = &changed["levels"]["advanced"][0];
    assert_eq!(window["account"], customer.as_str());
    assert_eq!(window["by"], support_id.as_str());
    assert!(
        changed["recorded"]
            .as_str()
            .unwrap()
            .starts_with("observe.advanced_on level 2 for ")
    );
    let (status, trace) = call(
        &hub,
        "GET",
        "/api/v1/observe/requests/r-customer0001",
        &support,
        Value::Null,
    )
    .await;
    assert_eq!(status, 200, "{trace}");
    assert_eq!(trace["account"], customer.as_str());
    assert_eq!(trace["spans"][0]["kind"], "query");
    let (_, errors) = call(
        &hub,
        "GET",
        "/api/v1/observe/errors?request=r-customer0001",
        &support,
        Value::Null,
    )
    .await;
    assert_eq!(errors["rows"][0]["opens"], true, "{errors}");
    // On the home tenant's chain and the customer's own.
    let home = hub.accounts.home_tenant().await.unwrap();
    for tenant in [&home, &customer_tenant] {
        let chain = hub.accounts.events(tenant, 20).await.unwrap();
        assert!(
            chain
                .iter()
                .any(|event| event.event == "observe.advanced_on" && event.actor == support_id),
            "{tenant}: {chain:?}"
        );
    }
    // The customer's own switch says someone else turned it on.
    let (_, stats) = call(
        &hub,
        "GET",
        "/api/v1/ops/dev-stats",
        &customer_cookie,
        Value::Null,
    )
    .await;
    assert_eq!(
        (stats["on"].clone(), stats["by_staff"].clone()),
        (json!(true), json!(true)),
        "{stats}"
    );
    // Off early: closed again, and off twice is refused.
    let (status, _) = call(
        &hub,
        "POST",
        "/api/v1/observe/advanced",
        &support,
        json!({"account": customer, "on": false}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, answer) = call(
        &hub,
        "POST",
        "/api/v1/observe/advanced",
        &support,
        json!({"account": customer, "on": false}),
    )
    .await;
    assert_eq!((status, code(&answer)), (409, "not_on"));
    let (status, _) = call(
        &hub,
        "GET",
        "/api/v1/observe/requests/r-customer0001",
        &support,
        Value::Null,
    )
    .await;
    assert_eq!(status, 404);
    let (_, levels) = call(&hub, "GET", "/api/v1/observe/levels", &support, Value::Null).await;
    assert!(
        levels["advanced"].as_array().unwrap().is_empty(),
        "{levels}"
    );
    assert_eq!(levels["ended"][0]["ended_by"], support_id.as_str());
    assert_eq!(levels["can_advance"], true);
    assert_eq!(levels["can_debug"], false);

    // The owner opens any request; level 3 is theirs to turn on, for at most an hour.
    let (status, _) = call(
        &hub,
        "GET",
        "/api/v1/observe/requests/r-customer0001",
        &owner,
        Value::Null,
    )
    .await;
    assert_eq!(status, 200);
    let (status, answer) = call(
        &hub,
        "POST",
        "/api/v1/observe/debug",
        &owner,
        json!({"on": true, "minutes": 61}),
    )
    .await;
    assert_eq!((status, code(&answer)), (400, "too_long"));
    let (status, changed) = call(
        &hub,
        "POST",
        "/api/v1/observe/debug",
        &owner,
        json!({"on": true, "minutes": 5}),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    assert_eq!(changed["levels"]["debug"]["level"], 3);
    assert!(devagotchi_diagnostics::trace::debug_active());
    let (status, _) = call(
        &hub,
        "POST",
        "/api/v1/observe/debug",
        &owner,
        json!({"on": false}),
    )
    .await;
    assert_eq!(status, 200);
    assert!(!devagotchi_diagnostics::trace::debug_active());
    let chain = hub.accounts.events(&home, 40).await.unwrap();
    assert!(chain.iter().any(|event| event.event == "observe.debug_on"));
    assert!(chain.iter().any(|event| event.event == "observe.debug_off"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_s_own_dev_stats_is_their_level_2_kept_and_on_the_chain() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let (me, tenant, cookie) = person(&hub, "me@example.com", None).await;
    let (status, stats) = call(
        &hub,
        "POST",
        "/api/v1/ops/dev-stats",
        &cookie,
        json!({"on": true}),
    )
    .await;
    assert_eq!(status, 200, "{stats}");
    assert_eq!(
        (stats["on"].clone(), stats["by_staff"].clone()),
        (json!(true), json!(false))
    );
    let levels = &hub.hub.audit.diagnostics.levels;
    assert!(levels.advanced(&me));
    // Read again by another process: kept in the store, not this hub's memory alone.
    let other = crate::ops::observe::levels::service::Levels::default();
    other.attach(hub.accounts.store().clone());
    other
        .refresh(crate::engine::system::now_secs())
        .await
        .unwrap();
    assert!(other.advanced(&me));
    let chain = hub.accounts.events(&tenant, 20).await.unwrap();
    assert!(
        chain
            .iter()
            .any(|event| event.event == "observe.advanced_on" && event.actor == me)
    );
    let (_, stats) = call(
        &hub,
        "POST",
        "/api/v1/ops/dev-stats",
        &cookie,
        json!({"on": false}),
    )
    .await;
    assert_eq!(stats["on"], false);
    assert!(!levels.advanced(&me));
}
