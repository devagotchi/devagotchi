//! Cloud Admin by permission (`crate::identity::authz`; POA&M 64): a staff member holding a built-in role
//! sees and changes what its permissions allow and is refused the rest with `not_permitted`,
//! saying which permission; their session lists those permissions, which is what Cloud Admin's
//! menu shows; a role taken away takes them off the staff. Through the whole router, on the test
//! Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::{tests::tenants::Hosted, web::tests::operator::hub_on};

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

/// POA&M 77: Sign-ups' waiting list names its people: each one's name, username and email go to
/// every role that reads customers (each built-in role) and the owner, and to nobody else. A role
/// of the hub's own with `service:manage` alone may set who gets in, all four rules, nobody among
/// them, and the console it answers that change with names nobody; the console itself it may not
/// read. A customer is answered as for a page that is not there.
#[tokio::test]
async fn who_waits_is_named_to_staff_who_read_customers_and_to_nobody_else() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let signed = hub
        .http
        .post(format!("{}/api/v1/identity/sign-up", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .json(&json!({ "invite": null, "person": {
            "username": "grace", "email": "grace@example.com", "first_name": "Grace",
            "last_name": "Hopper", "password": "the harbour lights at dawn", "age": "eighteen_or_older",
        }}))
        .send()
        .await
        .unwrap();
    assert_eq!(signed.status(), 200);
    let grace =
        crate::commercial::tenancy::tests::hosted::set_cookie(&signed, "dg_session").unwrap();
    // Everyone waiting (the staff below signed up too, onto the same list).
    let waiting = |console: &Value| -> Vec<Value> {
        let rows: Vec<Value> = console["customers"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["waiting"] == true)
            .cloned()
            .collect();
        assert!(!rows.is_empty(), "nobody waits: {console}");
        rows
    };
    let grace_in = |console: &Value| -> Value {
        waiting(console)
            .into_iter()
            .find(|row| row["username"] == "grace")
            .unwrap_or_else(|| panic!("Grace is not named: {console}"))
    };
    let named = |row: &Value, who: &str| {
        assert_eq!(
            (&row["name"], &row["username"], &row["email"]),
            (
                &json!("Grace Hopper"),
                &json!("grace"),
                &json!("grace@example.com")
            ),
            "{who}: {row}"
        );
    };

    for role in crate::identity::authz::model::BUILTIN
        .iter()
        .map(|role| role.id)
    {
        let (_, cookie) = holding(&hub, &format!("{role}@staff.example.com"), role).await;
        let (status, console) = get(&hub, "/api/v1/tenancy/console", &cookie).await;
        assert_eq!(status, 200, "{role}: {console}");
        named(&grace_in(&console), role);
    }
    let owner = crate::commercial::tenancy::web::tests::operator::operator_cookie(&hub).await;
    let (_, console) = get(&hub, "/api/v1/tenancy/console", &owner).await;
    named(&grace_in(&console), "the owner");

    // `service:manage` alone: every rule, nobody too, and nobody named in the answer.
    let account = hub
        .accounts
        .sign_up_password("rules@staff.example.com", "a long enough password")
        .await
        .unwrap();
    let every = crate::identity::authz::model::Permission::ALL
        .into_iter()
        .collect();
    let role = hub
        .accounts
        .authz()
        .make_role(
            "server",
            &every,
            "Sign-up rule",
            "Sets who gets in.",
            &["service:manage".into()],
        )
        .await
        .unwrap();
    hub.accounts
        .authz()
        .grant(&account.id, &role, "server", None)
        .await
        .unwrap();
    let rules = format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    );
    refused_for(
        &get(&hub, "/api/v1/tenancy/console", &rules).await,
        "customers:read",
    );
    for mode in ["none", "closed", "open", "early_access"] {
        let (status, answer) = post(
            &hub,
            "/api/v1/tenancy/sign-up",
            &rules,
            json!({ "mode": mode }),
        )
        .await;
        assert_eq!(
            (status, answer["sign_up"].as_str()),
            (200, Some(mode)),
            "{answer}"
        );
        for row in waiting(&answer) {
            assert!(
                row["name"].is_null() && row["username"].is_null() && row["email"].is_null(),
                "{row}"
            );
        }
    }
    let (status, _) = get(&hub, "/api/v1/tenancy/console", &grace).await;
    assert_eq!(status, 404, "a customer");
}
