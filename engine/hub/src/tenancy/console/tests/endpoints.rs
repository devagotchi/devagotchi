//! The operator console's endpoints through the whole router (`tenancy/console/http.rs`): an
//! operator (their own account, made one by a role link) reads the console, lets a waiting
//! customer in, comps their plan and makes a staff link; staff read it and are refused a change
//! with `not_permitted`; anyone else gets `not_found`; a post from another site is refused. On
//! the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use reqwest::header;
use serde_json::{Value, json};

use crate::{
    authz::links::Role,
    tenancy::{tests::tenants::Hosted, web::tests::operator::hub_on},
};

/// A person who signed up with an email and a password, holding `role` if any.
async fn person(hub: &Hosted, email: &str, role: Option<Role>) -> String {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    // The session a sign-in opens, and for staff the panel's own beside it (ADR 0011).
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    );
    if let Some(role) = role {
        let token = hub
            .accounts
            .authz()
            .issue_role_link(role, "server")
            .await
            .unwrap();
        let taken = hub
            .form("/account/role", Some(&cookie), &[("token", &token)])
            .await;
        assert_eq!(taken.status().as_u16(), 303);
    }
    cookie
}

async fn read(hub: &Hosted, cookie: Option<&str>) -> (u16, Value) {
    let mut request = hub
        .http
        .get(format!("{}/api/v1/tenancy/console", hub.url))
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    (response.status().as_u16(), response.json().await.unwrap())
}

async fn change(hub: &Hosted, path: &str, cookie: &str, body: Value, origin: &str) -> (u16, Value) {
    let response = hub
        .http
        .post(format!("{}{path}", hub.url))
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    (response.status().as_u16(), response.json().await.unwrap())
}

/// What the navigation is told about the browser (`identity_session_get`).
async fn session(hub: &Hosted, cookie: Option<&str>) -> Value {
    let mut request = hub.http.get(format!("{}/api/v1/identity/session", hub.url));
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    response.json().await.unwrap()
}

/// The staff screen's answer (`authz_staff_get`) as `cookie` reads it.
async fn staff_of(hub: &Hosted, cookie: &str) -> Value {
    let response = hub
        .http
        .get(format!("{}/api/v1/authz/staff", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    response.json().await.unwrap()
}

fn customer<'a>(console: &'a Value, tenant: &str) -> &'a Value {
    console["customers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["tenant"] == tenant)
        .unwrap_or_else(|| panic!("{tenant} not in {console}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_operator_runs_the_service_from_the_console_and_staff_only_see_it() {
    let stores: Vec<Option<String>> = crate::store::testing::empty_postgres()
        .await
        .into_iter()
        .map(Some)
        .collect();
    for store in stores {
        console(or_skip!(hub_on(store.as_deref(), None))).await;
    }
}

async fn console(hub: Hosted) {
    let mut waiting = hub.first_connect("Claude").await;
    let who =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut waiting, "whoami", json!({})).await);
    let tenant = who["tenant"].as_str().unwrap().to_string();
    let me = person(&hub, "jesse@example.com", Some(Role::Operator)).await;
    let here = hub.url.clone();

    // A stranger, and a customer, find nothing.
    let (status, refused) = read(&hub, None).await;
    assert_eq!(
        (status, refused["error"]["code"].as_str()),
        (404, Some("not_found"))
    );
    let (status, _) = read(&hub, Some(&waiting.cookie)).await;
    assert_eq!(status, 404);

    // The navigation shows the console to the operator alone: not to a stranger or a customer.
    assert_eq!(session(&hub, None).await["signed_in"], false);
    let as_customer = session(&hub, Some(&waiting.cookie)).await;
    assert_eq!(
        (
            as_customer["signed_in"].as_bool(),
            as_customer["staff"].as_bool()
        ),
        (Some(true), Some(false))
    );
    let operator = session(&hub, Some(&me)).await;
    assert_eq!(
        (
            operator["staff"].as_bool(),
            operator["operator"].as_bool(),
            operator["settings"].as_bool()
        ),
        (Some(true), Some(true), Some(true))
    );

    // The operator reads the console: may change, sees the waiting customer and the site's
    // plans; the staff screen has them on the staff as an Admin.
    let (status, view) = read(&hub, Some(&me)).await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(view["can_change"], true);
    assert_eq!(view["sign_up"], "early_access");
    assert_eq!(customer(&view, &tenant)["waiting"], true);
    let staff_list = staff_of(&hub, &me).await;
    assert!(
        staff_list["people"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["you"] == true && row["grants"][0]["role"] == "admin"),
        "{staff_list}"
    );
    let plans: Vec<&str> = view["plans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|plan| plan["id"].as_str().unwrap())
        .collect();
    assert_eq!(plans, ["free", "pro"]);

    // The founder defines a plan in the catalog, assigns it before admission and keeps its terms.
    let catalog: Value = hub
        .http
        .get(format!("{here}/api/v1/tenancy/plans"))
        .header(header::COOKIE, &me)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut plans = catalog["plans"].as_array().unwrap().clone();
    plans.push(json!({
        "id": "pilot", "name": "Pilot", "price": "Early access", "default": false,
        "limits": {"machines": 2}, "features": []
    }));
    let (status, saved) = change(
        &hub,
        "/api/v1/tenancy/plans",
        &me,
        json!({ "plans": plans }),
        &here,
    )
    .await;
    assert_eq!(status, 200, "{saved}");
    let (status, view) = read(&hub, Some(&me)).await;
    assert_eq!(status, 200, "{view}");
    assert!(
        view["plans"]
            .as_array()
            .unwrap()
            .iter()
            .any(|plan| plan["id"] == "pilot")
    );
    let (status, view) = change(
        &hub,
        "/api/v1/tenancy/plan",
        &me,
        json!({ "tenant": tenant, "plan": "pilot", "basis": "comped",
                "cohort": "friends", "ends": "2027-01-31", "note": "Pilot terms" }),
        &here,
    )
    .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(customer(&view, &tenant)["waiting"], true);
    let (status, view) = change(
        &hub,
        "/api/v1/tenancy/admit",
        &me,
        json!({ "tenants": [tenant] }),
        &here,
    )
    .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(customer(&view, &tenant)["waiting"], false);
    let row = customer(&view, &tenant);
    assert_eq!(
        (row["plan"].as_str(), row["basis"].as_str()),
        (Some("pilot"), Some("comped"))
    );
    assert_eq!(row["cohort"], "friends");
    assert_eq!(row["note"], "Pilot terms");
    assert_eq!(row["ends_at"], 1_801_353_600);

    // A staff link, shown once; a post from another site changes nothing.
    let (status, made) = change(
        &hub,
        "/api/v1/tenancy/role-link",
        &me,
        json!({ "role": "staff" }),
        &here,
    )
    .await;
    assert_eq!(status, 200, "{made}");
    assert!(
        made["link"]
            .as_str()
            .unwrap()
            .contains("/account/role#dgl_"),
        "{made}"
    );
    let (status, refused) = change(
        &hub,
        "/api/v1/tenancy/role-link",
        &me,
        json!({ "role": "staff" }),
        "https://elsewhere.example",
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(refused["error"]["code"], "not_from_this_hub");

    // Staff read the console, may not change it, and are told so.
    let staff = person(&hub, "staff@example.com", Some(Role::Staff)).await;
    let (status, view) = read(&hub, Some(&staff)).await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(view["can_change"], false);
    assert!(customer(&view, &tenant).get("note").is_none());
    let staffed = session(&hub, Some(&staff)).await;
    assert_eq!(
        (
            staffed["staff"].as_bool(),
            staffed["operator"].as_bool(),
            staffed["settings"].as_bool()
        ),
        (Some(true), Some(false), Some(false))
    );
    let (status, refused) = change(
        &hub,
        "/api/v1/tenancy/admit",
        &staff,
        json!({ "tenants": [tenant] }),
        &here,
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(refused["error"]["code"], "not_permitted");
    assert_eq!(refused["error"]["next"], "/cloud");

    // The operator takes the role away (the staff screen's `authz_revoke`): the console is not
    // there for them any more.
    let account = staff_of(&hub, &staff).await["people"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["you"] == true)
        .map(|row| row["account"].as_str().unwrap().to_string())
        .unwrap();
    let (status, view) = change(
        &hub,
        "/api/v1/authz/revoke",
        &me,
        json!({ "account": account, "role": "read-only" }),
        &here,
    )
    .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(read(&hub, Some(&staff)).await.0, 404);
}
