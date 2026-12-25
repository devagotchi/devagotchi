//! A customer's page (`console/customer/`, POA&M 51 and 77), the whole router as it serves, a file
//! per subject: what the page answers (`page`), a space suspended and resumed (`suspend`), and the
//! welcome sent again (`welcome`); the staff's notes are `notes/tests`. On the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`).

mod page;
mod suspend;
mod welcome;

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::Hosted;
use crate::commercial::tenancy::{tests::hosted::hosted_with, web::tests::operator::site_dir};

/// The suffix every space's address is under.
pub(in crate::commercial::tenancy::console::customer) const SUFFIX: &str = "hub.example";
pub(in crate::commercial::tenancy::console::customer) const PASSWORD: &str =
    "a long enough password";

/// A hosted hub run by `github:42`, its spaces' addresses under [`SUFFIX`], a Free plan (the
/// default: one project, two machines) and a Pro plan, new sign-ups on its waiting list.
pub(in crate::commercial::tenancy::console::customer) async fn hub() -> Option<Hosted> {
    let hub = hosted_with(None, |dir, _| {
        let site = site_dir(dir, None, |value| {
            value["plans"] = json!([
                { "id": "free", "name": "Free", "price": "Free", "default": true,
                  "limits": { "projects": 1, "machines": 2 } },
                { "id": "pro", "name": "Pro", "price": "Ask",
                  "limits": { "projects": "unlimited", "machines": 5, "clients": 4, "usernames": 1 } }
            ]);
        });
        json!({
            "site": { "dir": site.to_string_lossy() },
            "operators": ["github:42"],
            "tenancy": { "mode": "multi", "domains": [SUFFIX], "starts_per_hour": 100,
                         "anonymous_connect": true }
        })
    })
    .await?;
    hub.sign_up("waiting_list").await;
    Some(hub)
}

/// `path` (a post with `body`) from the hub's own page as `cookie`: status and body.
pub(in crate::commercial::tenancy::console::customer) async fn call(
    hub: &Hosted,
    path: &str,
    body: Option<Value>,
    cookie: &str,
) -> (u16, Value) {
    let url = format!("{}{path}", hub.url);
    let request = match body {
        Some(body) => hub.http.post(url).json(&body),
        None => hub.http.get(url),
    };
    let response = request
        .header("sec-fetch-site", "same-origin")
        .header(header::ORIGIN, &hub.url)
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A refusal's status and code.
pub(in crate::commercial::tenancy::console::customer) fn code(
    answer: &(u16, Value),
) -> (u16, &str) {
    (
        answer.0,
        answer.1["error"]["code"].as_str().unwrap_or_default(),
    )
}

/// A customer signed up with `email` and a password, let in, signed in: their account, their
/// space and their browser's cookie.
pub(in crate::commercial::tenancy::console::customer) async fn customer(
    hub: &Hosted,
    email: &str,
) -> (String, String, String) {
    let account = hub
        .accounts
        .sign_up_password(email, PASSWORD)
        .await
        .unwrap();
    hub.accounts
        .admit(std::slice::from_ref(&account.tenant), None, "server")
        .await
        .unwrap();
    let cookie = format!(
        "dg_session={}",
        hub.accounts.open_session(&account.id, None).await.unwrap()
    );
    (account.id, account.tenant, cookie)
}

/// `email`'s account holding the built-in role `role`, signed in with the panel's own session
/// beside it (ADR 0011): its id, its space and its browser's cookie.
pub(in crate::commercial::tenancy::console::customer) async fn holding(
    hub: &Hosted,
    email: &str,
    role: &str,
) -> (String, String, String) {
    let (account, tenant, cookie) = customer(hub, email).await;
    hub.accounts
        .authz()
        .grant(&account, role, "server", None)
        .await
        .unwrap();
    let staff = hub.accounts.open_staff_session(&account).await.unwrap();
    (account, tenant, format!("{cookie}; dg_staff={staff}"))
}

/// The page of `tenant` as `cookie` sees it, answered.
pub(in crate::commercial::tenancy::console::customer) async fn page(
    hub: &Hosted,
    tenant: &str,
    cookie: &str,
) -> Value {
    let (status, page) = call(
        hub,
        &format!("/api/v1/tenancy/customers/{tenant}"),
        None,
        cookie,
    )
    .await;
    assert_eq!(status, 200, "{page}");
    page
}

/// The events of `tenant`'s chain named `kind`, the newest first.
pub(in crate::commercial::tenancy::console::customer) async fn steps(
    hub: &Hosted,
    tenant: &str,
    kind: &str,
) -> Vec<crate::identity::accounts::tenants::Event> {
    hub.accounts.events_of(tenant, kind, 50).await.unwrap()
}
