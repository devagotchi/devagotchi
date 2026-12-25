//! Cloud Admin's first page and Sign-ups, as Support and as Operations (ADR 0027, the gates
//! inventory's gap 5): Overview › Summary opens for every role on `service:read` and shows each
//! of its other tiles by that tile's own permission, read from the engine's answers, so Support
//! (no `insights:read`) sees the service and the customers and is refused only the usage, never
//! the page; Operations, which sets who may sign up (`service:manage`), reads the customers and so
//! opens Sign-ups, the screen that sets it. On the test Postgres.

use reqwest::header;
use serde_json::{Value, json};

use super::proof::person;
use crate::commercial::tenancy::web::tests::operator::hub_on;

async fn get(
    hub: &crate::commercial::tenancy::tests::tenants::Hosted,
    path: &str,
    cookie: &str,
) -> (u16, String) {
    let response = hub
        .http
        .get(format!("{}{path}", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    (
        status,
        body["error"]["code"].as_str().unwrap_or("").to_string(),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn support_and_operations_open_overview_and_read_only_the_tiles_their_roles_hold() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let (_, support) = person(&hub, "support@example.com", Some("support")).await;
    let (_, operations) = person(&hub, "operations@example.com", Some("operations")).await;

    // What Overview › Summary reads: the service (its page's own permission), the customers and
    // the usage, each answered or refused on its own.
    const SERVICE: &str = "/api/v1/tenancy/service";
    const CUSTOMERS: &str = "/api/v1/tenancy/console";
    const USAGE: &str = "/api/v1/tenancy/usage";
    assert_eq!(get(&hub, SERVICE, &support).await.0, 200);
    assert_eq!(get(&hub, CUSTOMERS, &support).await.0, 200);
    assert_eq!(
        get(&hub, USAGE, &support).await,
        (403, "not_permitted".to_string())
    );
    for path in [SERVICE, CUSTOMERS, USAGE] {
        assert_eq!(get(&hub, path, &operations).await.0, 200, "{path}");
    }

    // Sign-ups, as Operations: the waiting list reads, and the rule it sets is past the gate
    // (an empty body is not a rule, so nothing changes).
    let response = hub
        .http
        .post(format!("{}/api/v1/tenancy/sign-up", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, &operations)
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    assert!(
        status == 400 || status == 422,
        "Operations reaches the sign-up rule: {status} {body}"
    );
    // And lets nobody in: that stays Admin's.
    let response = hub
        .http
        .post(format!("{}/api/v1/tenancy/admit", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, &operations)
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 403);
}
