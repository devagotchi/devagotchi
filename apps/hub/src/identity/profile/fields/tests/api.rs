//! `identity_fields_get` and `identity_fields_set` through the whole router, as Cloud Admin calls
//! them: staff whose roles include `service:read` read the table, only `settings:manage` changes it,
//! a customer finds nothing there, a locked cell is refused in plain words, and what is saved is
//! what the sign-up page asks next. On the test Postgres.

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};

const FIELDS: &str = "/api/v1/identity/fields";

/// An account signed up with a password, let in, holding `role` if any, signed in: its browser's
/// cookies (its session and the panel's beside it).
async fn person(hub: &Hosted, email: &str, role: Option<&str>) -> String {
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
    format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    )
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

async fn set(hub: &Hosted, cookie: &str, body: Value) -> (u16, Value) {
    let response = hub
        .http
        .post(format!("{}{FIELDS}", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

fn code(answer: &(u16, Value)) -> (u16, &str) {
    (answer.0, answer.1["error"]["code"].as_str().unwrap_or(""))
}

/// The cell of `field` in the row of `kind` and `plan`.
fn cell<'a>(answer: &'a Value, kind: &str, plan: Value, field: &str) -> &'a Value {
    let row = answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["kind"] == kind && row["plan"] == plan)
        .unwrap_or_else(|| panic!("{kind} {plan} in {answer}"));
    row["cells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|cell| cell["field"] == field)
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_read_the_fields_and_only_settings_manage_changes_them() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let read_only = person(&hub, "ro@example.com", Some("read-only")).await;
    let customer = person(&hub, "carol@example.com", None).await;

    // The table: every customer, each of the site's plans, staff; the defaults are today's rule.
    let (status, table) = get(&hub, FIELDS, &owner).await;
    assert_eq!(status, 200, "{table}");
    assert_eq!(table["can_change"], true);
    let kinds: Vec<(Value, Value)> = table["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["kind"].clone(), row["plan"].clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            (json!("customer"), Value::Null),
            (json!("customer"), json!("free")),
            (json!("customer"), json!("pro")),
            (json!("staff"), Value::Null),
        ]
    );
    let first = cell(&table, "customer", Value::Null, "first_name");
    assert_eq!(
        (&first["ask"], &first["asks"]),
        (&json!("required"), &json!("required"))
    );
    assert!(first["locked"].is_null());
    let email = cell(&table, "customer", json!("pro"), "email");
    assert_eq!(
        (&email["asks"], &email["locked"]),
        (&json!("required"), &json!("sign_in"))
    );
    let on_pro = cell(&table, "customer", json!("pro"), "age");
    assert!(
        on_pro["ask"].is_null(),
        "a plan's cell is as for every customer: {on_pro}"
    );
    let staff_age = cell(&table, "staff", Value::Null, "age");
    assert_eq!(
        (&staff_age["asks"], &staff_age["locked"]),
        (&json!("not_asked"), &json!("staff_no_age"))
    );
    assert_eq!(table["changes"], json!([]));

    // Read only: seen, not changed; a customer finds nothing.
    let (status, seen) = get(&hub, FIELDS, &read_only).await;
    assert_eq!((status, seen["can_change"].clone()), (200, json!(false)));
    assert_eq!(
        code(&get(&hub, FIELDS, &customer).await),
        (404, "not_found")
    );
    let off =
        json!({ "changes": [{ "kind": "customer", "field": "first_name", "ask": "not_asked" }] });
    assert_eq!(
        code(&set(&hub, &read_only, off.clone()).await),
        (403, "not_permitted")
    );
    assert_eq!(
        code(&set(&hub, &customer, off.clone()).await),
        (404, "not_found")
    );
    assert_eq!(
        code(&set(&hub, &owner, json!({})).await),
        (400, "invalid_request")
    );
    let locked = json!({ "changes": [{ "kind": "customer", "field": "email", "ask": "asked" }] });
    let refused = set(&hub, &owner, locked).await;
    assert_eq!(code(&refused), (400, "field_locked"));
    assert!(
        refused.1["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Nothing was changed")
    );

    // The owner changes it: in force at once, and the change listed with who made it.
    let (status, saved) = set(&hub, &owner, off).await;
    assert_eq!(status, 200, "{saved}");
    let first = cell(&saved, "customer", Value::Null, "first_name");
    assert_eq!(first["asks"], "not_asked");
    let on_free = cell(&saved, "customer", json!("free"), "first_name");
    assert_eq!(
        (&on_free["ask"], &on_free["asks"]),
        (&Value::Null, &json!("not_asked"))
    );
    let change = &saved["changes"][0];
    assert_eq!(
        (&change["by"], &change["you"]),
        (&json!("Jesse"), &json!(true))
    );
    assert_eq!(
        (&change["field"], &change["ask"]),
        (&json!("first_name"), &json!("not_asked"))
    );

    // What the sign-up page asks next is what was saved.
    let (status, sign_up) = get(&hub, "/api/v1/identity/sign-up", "").await;
    assert_eq!(status, 200, "{sign_up}");
    assert_eq!(sign_up["fields"]["first_name"], "not_asked");
    assert_eq!(sign_up["fields"]["last_name"], "required");
}
