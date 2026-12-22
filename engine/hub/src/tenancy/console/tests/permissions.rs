//! Cloud Admin by permission (`crate::authz`; POA&M 64): a staff member holding a built-in role
//! sees and changes what its permissions allow and is refused the rest with `not_permitted`,
//! saying which permission; their session lists those permissions, which is what Cloud Admin's
//! menu shows; a role taken away takes them off the staff. Through the whole router, on the test
//! Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use reqwest::header;
use serde_json::{Value, json};

use crate::tenancy::{tests::tenants::Hosted, web::tests::operator::hub_on};

/// `email`'s account holding the built-in role `role`, signed in: its id and its browser's cookie.
async fn holding(hub: &Hosted, email: &str, role: &str) -> (String, String) {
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
    // The session a sign-in opens, and for staff the panel's own beside it (ADR 0011).
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    );
    (account.id, cookie)
}

async fn get(hub: &Hosted, path: &str, cookie: &str) -> (u16, Value) {
    let response = hub
        .http
        .get(format!("{}{path}", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

async fn post(hub: &Hosted, path: &str, cookie: &str, body: Value) -> (u16, Value) {
    let response = hub
        .http
        .post(format!("{}{path}", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// Refused for want of `permission`, saying so.
fn refused_for(answer: &(u16, Value), permission: &str) {
    let (status, body) = answer;
    assert_eq!(*status, 403, "{body}");
    assert_eq!(body["error"]["code"], "not_permitted", "{body}");
    let message = body["error"]["message"].as_str().unwrap();
    assert!(message.contains(permission), "{message}");
}

#[tokio::test]
async fn billing_sees_and_changes_what_its_permissions_allow_and_nothing_else() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let (account, billing) = holding(&hub, "billing@example.com", "billing").await;

    // On the staff, not an operator, holding the Billing role's permissions and no others.
    let (status, session) = get(&hub, "/api/v1/identity/session", &billing).await;
    assert_eq!(status, 200, "{session}");
    assert_eq!(session["staff"], true);
    assert_eq!(session["operator"], false);
    assert_eq!(
        session["permissions"],
        json!([
            "service:read",
            "customers:read",
            "plans:manage",
            "billing:read",
            "billing:manage",
            "insights:read"
        ])
    );

    // The service's overview and the customers to read; who runs the service is not theirs to see,
    // and no change to a customer is offered.
    let (status, service) = get(&hub, "/api/v1/tenancy/service", &billing).await;
    assert_eq!(status, 200, "{service}");
    assert_eq!(service["can_change"], false);
    let (status, console) = get(&hub, "/api/v1/tenancy/console", &billing).await;
    assert_eq!(status, 200, "{console}");
    assert_eq!(console["can_change"], false);
    refused_for(
        &get(&hub, "/api/v1/authz/staff", &billing).await,
        "staff:read",
    );
    // Plans and prices: theirs to read and to change.
    let (status, plans) = get(&hub, "/api/v1/tenancy/plans", &billing).await;
    assert_eq!(status, 200, "{plans}");
    assert_eq!(plans["can_change"], true);

    // Everything else is refused, saying which permission it needs, and nothing changes.
    refused_for(
        &get(&hub, "/api/v1/providers", &billing).await,
        "providers:read",
    );
    refused_for(
        &post(
            &hub,
            "/api/v1/tenancy/admit",
            &billing,
            json!({ "tenants": [] }),
        )
        .await,
        "customers:manage",
    );
    refused_for(
        &post(
            &hub,
            "/api/v1/tenancy/sign-up",
            &billing,
            json!({ "mode": "open" }),
        )
        .await,
        "service:manage",
    );
    let (status, refused) = post(
        &hub,
        "/api/v1/settings/save",
        &billing,
        json!({ "group": "passwords", "values": { "passwords.min_length": "16" } }),
    )
    .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["error"]["code"], "not_permitted");
    assert!(hub.accounts.hub_settings().await.unwrap().is_empty());

    // The role taken away: off the staff, and Cloud Admin answers as for anyone else.
    assert!(
        hub.accounts
            .authz()
            .revoke(&account, "billing", "server")
            .await
            .unwrap()
    );
    let (status, _) = get(&hub, "/api/v1/tenancy/console", &billing).await;
    assert_eq!(status, 404);
    let (_, session) = get(&hub, "/api/v1/identity/session", &billing).await;
    assert_eq!(session["staff"], false);
    assert_eq!(session["permissions"], json!([]));
}
