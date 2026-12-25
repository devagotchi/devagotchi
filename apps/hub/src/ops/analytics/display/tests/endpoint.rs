//! `ops_insights_get` through the whole router, as Cloud Admin › Activity calls it, for each
//! kind of caller: a customer finds nothing, Support (no `insights:read`) is told which
//! permission it needs, Read-only, Operations and Admin read the measurements under the display
//! rules, and only those who may read customers get each space's own figures. On the test
//! Postgres.

use std::collections::BTreeSet;

use reqwest::header;
use serde_json::Value;

use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};
use crate::identity::authz::model::Permission;
use crate::ops::analytics::day_of;

/// An account signed up with a password, let in, holding `role` if any, signed in: its id and
/// its browser's cookies.
async fn person(hub: &Hosted, email: &str, role: Option<&str>) -> (String, String) {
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
    (account.id.clone(), cookie)
}

async fn insights(hub: &Hosted, cookie: &str) -> (u16, Value) {
    let response = hub
        .http
        .get(format!("{}/api/v1/ops/insights?days=7", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A page visited today by `visitors`.
async fn visited(hub: &Hosted, path: &str, visitors: &[&str]) {
    let today = day_of(crate::engine::system::now_secs());
    for visitor in visitors {
        sqlx::query(
            "INSERT INTO analytics_views
               (day, hour, path, utm_source, utm_medium, utm_campaign, referrer, device, visitor)
             VALUES ($1, 12, $2, '', '', '', '', 'desktop', $3)",
        )
        .bind(today)
        .bind(path)
        .bind(*visitor)
        .execute(hub.accounts.store().pool())
        .await
        .unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_role_reads_activity_as_the_matrix_says_and_never_a_group_under_five() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    visited(&hub, "/", &["v1", "v2", "v3", "v4", "v5", "v6", "v7"]).await;
    visited(&hub, "/docs", &["v1", "v2", "v3", "v4", "v5", "v6"]).await;
    visited(&hub, "/pricing", &["w1", "w2"]).await;

    let (_, customer) = person(&hub, "carol@example.com", None).await;
    let (_, support) = person(&hub, "sue@example.com", Some("support")).await;
    let (_, read_only) = person(&hub, "rory@example.com", Some("read-only")).await;
    let (_, operations) = person(&hub, "olu@example.com", Some("operations")).await;
    let (_, admin) = person(&hub, "ada@example.com", Some("admin")).await;
    // A role of the service's own that reads the measurements and not the customers.
    let analyst_role = hub
        .accounts
        .authz()
        .make_role(
            "server",
            &Permission::ALL.into_iter().collect::<BTreeSet<_>>(),
            "Analyst",
            "Reads the measurements.",
            &["service:read".into(), "insights:read".into()],
        )
        .await
        .unwrap();
    let (_, analyst) = person(&hub, "ana@example.com", Some(&analyst_role)).await;

    let (status, body) = insights(&hub, &customer).await;
    assert_eq!(
        (status, &body["error"]["code"]),
        (404, &Value::from("not_found"))
    );
    let (status, body) = insights(&hub, &support).await;
    assert_eq!(
        (status, &body["error"]["code"]),
        (403, &Value::from("not_permitted")),
        "{body}"
    );

    for (who, cookie) in [
        ("owner", &owner),
        ("read-only", &read_only),
        ("operations", &operations),
        ("admin", &admin),
    ] {
        let (status, body) = insights(&hub, cookie).await;
        assert_eq!(status, 200, "{who}: {body}");
        assert_eq!(body["smallest"], 5, "{who}");
        // 9 visitors today: the page of 2 is fewer, /docs withheld beside it, / shown.
        let pages: Vec<(String, Value)> = body["visits"]["pages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|page| {
                (
                    page["item"].as_str().unwrap().to_string(),
                    page["visitors"].clone(),
                )
            })
            .collect();
        assert_eq!(
            pages,
            vec![
                ("/".to_string(), Value::from(7)),
                ("/docs".to_string(), Value::from("inferable")),
                ("/pricing".to_string(), Value::from("fewer")),
            ],
            "{who}"
        );
        assert_eq!(body["visits"]["visitors"], 9, "{who}");
        // Every role here reads customers too: each space's own figures, never a name.
        let tenants = body["usage"]["tenants"]
            .as_array()
            .unwrap_or_else(|| panic!("{who}: {body}"));
        assert!(!tenants.is_empty(), "{who}");
        assert!(!body.to_string().contains("@example.com"), "{who}: {body}");
    }

    let (status, body) = insights(&hub, &analyst).await;
    assert_eq!(status, 200, "{body}");
    assert!(body["usage"]["tenants"].is_null(), "{body}");
    assert_eq!(body["visits"]["visitors"], 9);
}
