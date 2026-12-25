//! Cloud Admin › Customers › Roles and Staff through the whole router (`authz/roles/http.rs`,
//! `authz/staff/http.rs`): a role of the service's own is made, refused when it is not whole,
//! given and used, kept while someone holds it, changed and deleted; a role given until a time
//! stops at that time, in the hub and in Postgres; a role taken away is gone at once; nobody gives,
//! takes or makes a role past their own permissions; a staff member keeps their own space; and
//! each change is a step on the home tenant's chain, by whoever made it. On the test Postgres.

use reqwest::header;
use serde_json::{Value, json};

use super::proof::person;
use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};
use crate::identity::authz::model::Permission;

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

fn code(answer: &(u16, Value)) -> (u16, &str) {
    (answer.0, answer.1["error"]["code"].as_str().unwrap_or(""))
}

fn role<'a>(roles: &'a Value, id: &str) -> Option<&'a Value> {
    roles["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|role| role["id"] == id)
}

/// The home tenant's latest steps, newest first, as `(actor, event, detail)`.
async fn chain(hub: &Hosted) -> Vec<(String, String, String)> {
    let home = hub.accounts.home_tenant().await.unwrap();
    hub.accounts
        .events(&home, 100)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.actor, event.event, event.detail))
        .collect()
}

fn on_chain(chain: &[(String, String, String)], actor: &str, event: &str, detail: &str) -> bool {
    chain
        .iter()
        .any(|(by, what, about)| by == actor && what == event && about.starts_with(detail))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_role_of_the_services_own_is_made_used_kept_while_held_changed_and_deleted() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let owner_id = hub.config.owner_id().unwrap().to_string();
    let (sam, sam_cookie) = person(&hub, "sam@example.com", None).await;

    // The built-in roles are listed with their plain words, and are not the operator's to change.
    let (status, roles) = get(&hub, "/api/v1/authz/roles", &owner).await;
    assert_eq!(status, 200, "{roles}");
    assert_eq!(roles["can_change"], true);
    assert_eq!(role(&roles, "admin").unwrap()["builtin"], true);
    assert!(
        !role(&roles, "admin").unwrap()["permissions"]
            .as_array()
            .unwrap()
            .contains(&json!("support:act-as")),
        "no built-in role holds support:act-as: {roles}"
    );
    assert_eq!(
        roles["areas"].as_array().unwrap().len(),
        crate::identity::authz::model::Area::ALL.len()
    );
    let edit_builtin = post(
        &hub,
        "/api/v1/authz/roles/edit",
        &owner,
        json!({ "id": "billing", "name": "Money", "permissions": ["billing:read"] }),
    )
    .await;
    assert_eq!(code(&edit_builtin), (400, "builtin_role"));

    // Refused when it is not whole, and nothing is made.
    let make = |name: &str, permissions: Value| json!({ "name": name, "permissions": permissions });
    for (body, refused) in [
        (make("Finance", json!([])), (400, "invalid_role")),
        (make(" ", json!(["billing:read"])), (400, "invalid_role")),
        (
            make("Finance", json!(["billing:all"])),
            (400, "unknown_permission"),
        ),
        (
            make("Finance", json!(["support:act-as"])),
            (400, "not_offered"),
        ),
        (make("Admin", json!(["billing:read"])), (409, "role_exists")),
    ] {
        let answer = post(&hub, "/api/v1/authz/roles/make", &owner, body).await;
        assert_eq!(code(&answer), refused, "{}", answer.1);
    }

    // Made, listed as the service's own, nobody holding it; on the chain by the owner.
    let (status, roles) = post(
        &hub,
        "/api/v1/authz/roles/make",
        &owner,
        json!({ "name": "Finance", "description": "Reads the money.",
                "permissions": ["billing:read", "insights:read"] }),
    )
    .await;
    assert_eq!(status, 200, "{roles}");
    let finance = role(&roles, "finance").expect("made");
    assert_eq!(finance["builtin"], false);
    assert_eq!(finance["holders"], 0);
    assert_eq!(
        finance["permissions"],
        json!(["billing:read", "insights:read"])
    );
    assert!(on_chain(
        &chain(&hub).await,
        &owner_id,
        "authz.role_made",
        "finance: billing:read insights:read"
    ));

    // Given to Sam and used: the plans to read, not to change; nothing else of Cloud Admin.
    let (status, staff) = post(
        &hub,
        "/api/v1/authz/grant",
        &owner,
        json!({ "account": sam, "role": "finance" }),
    )
    .await;
    assert_eq!(status, 200, "{staff}");
    let (status, plans) = get(&hub, "/api/v1/tenancy/plans", &sam_cookie).await;
    assert_eq!(status, 200, "{plans}");
    assert_eq!(plans["can_change"], false);
    assert_eq!(
        code(&get(&hub, "/api/v1/tenancy/console", &sam_cookie).await),
        (403, "not_permitted")
    );
    assert!(
        hub.accounts
            .authz()
            .can_in_postgres(&sam, Permission::BillingRead)
            .await
            .unwrap()
    );

    // Kept while Sam holds it.
    let held = post(
        &hub,
        "/api/v1/authz/roles/delete",
        &owner,
        json!({ "id": "finance" }),
    )
    .await;
    assert_eq!(code(&held), (409, "role_held"));

    // Changed: Sam may now read the customers too, and the change is on the chain.
    let (status, roles) = post(
        &hub,
        "/api/v1/authz/roles/edit",
        &owner,
        json!({ "id": "finance", "name": "Finance team", "description": "",
                "permissions": ["billing:read", "insights:read", "customers:read"] }),
    )
    .await;
    assert_eq!(status, 200, "{roles}");
    assert_eq!(role(&roles, "finance").unwrap()["name"], "Finance team");
    assert_eq!(role(&roles, "finance").unwrap()["holders"], 1);
    assert_eq!(
        get(&hub, "/api/v1/tenancy/console", &sam_cookie).await.0,
        200
    );
    assert!(on_chain(
        &chain(&hub).await,
        &owner_id,
        "authz.role_changed",
        "finance: customers:read billing:read insights:read"
    ));

    // Taken from Sam, then deleted; Sam is off the staff and the role gone, on the chain.
    let (status, _) = post(
        &hub,
        "/api/v1/authz/revoke",
        &owner,
        json!({ "account": sam, "role": "finance" }),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        code(&get(&hub, "/api/v1/tenancy/plans", &sam_cookie).await),
        (404, "not_found")
    );
    let (status, roles) = post(
        &hub,
        "/api/v1/authz/roles/delete",
        &owner,
        json!({ "id": "finance" }),
    )
    .await;
    assert_eq!(status, 200, "{roles}");
    assert!(role(&roles, "finance").is_none());
    let steps = chain(&hub).await;
    assert!(on_chain(
        &steps,
        &owner_id,
        "authz.revoked",
        &format!("finance: {sam}")
    ));
    assert!(on_chain(&steps, &owner_id, "authz.role_deleted", "finance"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_role_given_until_a_time_stops_then_and_a_staff_member_keeps_their_own_space() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let owner_id = hub.config.owner_id().unwrap().to_string();
    let (avery, avery_cookie) = person(&hub, "avery@example.com", None).await;
    let now = crate::engine::system::now_secs();

    for (body, refused) in [
        (
            json!({ "account": avery, "role": "support", "until": now - 1 }),
            (400, "invalid_grant"),
        ),
        (
            json!({ "account": "acct_nobodynobodynobodynobody", "role": "support" }),
            (400, "unknown_account"),
        ),
        (
            json!({ "account": avery, "role": "no-such-role" }),
            (400, "unknown_role"),
        ),
    ] {
        let answer = post(&hub, "/api/v1/authz/grant", &owner, body).await;
        assert_eq!(code(&answer), refused, "{}", answer.1);
    }

    // Support for three seconds: on the staff now, with its end shown; the grant is on the chain.
    let until = now + 3;
    let (status, staff) = post(
        &hub,
        "/api/v1/authz/grant",
        &owner,
        json!({ "account": avery, "role": "support", "until": until }),
    )
    .await;
    assert_eq!(status, 200, "{staff}");
    let grant_of = |staff: &Value| {
        staff["people"]
            .as_array()
            .unwrap()
            .iter()
            .find(|person| person["account"] == avery.as_str())
            .map(|person| person["grants"][0].clone())
    };
    let grant = grant_of(&staff).expect("listed");
    assert_eq!(grant["role"], "support");
    assert_eq!(grant["role_name"], "Support");
    assert_eq!(grant["expires_at"], until);
    assert_eq!(grant["expired"], false);
    assert!(on_chain(
        &chain(&hub).await,
        &owner_id,
        "authz.granted",
        &format!("support: {avery} until {until}")
    ));
    assert_eq!(
        get(&hub, "/api/v1/tenancy/console", &avery_cookie).await.0,
        200
    );
    // Their own space is still theirs, as a customer.
    assert_eq!(get(&hub, "/api/v1/machines", &avery_cookie).await.0, 200);

    // Past its end: nothing in the hub or in Postgres, listed as run out; the space stays.
    tokio::time::sleep(std::time::Duration::from_secs(4)).await;
    assert_eq!(
        code(&get(&hub, "/api/v1/tenancy/console", &avery_cookie).await),
        (404, "not_found")
    );
    assert!(
        !hub.accounts
            .authz()
            .can_in_postgres(&avery, Permission::CustomersRead)
            .await
            .unwrap()
    );
    let (_, staff) = get(&hub, "/api/v1/authz/staff", &owner).await;
    assert_eq!(grant_of(&staff).unwrap()["expired"], true);
    assert_eq!(get(&hub, "/api/v1/machines", &avery_cookie).await.0, 200);

    // Given again for good, then taken away: off the staff at once, the space still theirs.
    let (status, _) = post(
        &hub,
        "/api/v1/authz/grant",
        &owner,
        json!({ "account": avery, "role": "support" }),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        get(&hub, "/api/v1/tenancy/console", &avery_cookie).await.0,
        200
    );
    let (status, _) = post(
        &hub,
        "/api/v1/authz/revoke",
        &owner,
        json!({ "account": avery, "role": "support" }),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        code(&get(&hub, "/api/v1/tenancy/console", &avery_cookie).await),
        (404, "not_found")
    );
    assert_eq!(get(&hub, "/api/v1/machines", &avery_cookie).await.0, 200);
    assert!(on_chain(
        &chain(&hub).await,
        &owner_id,
        "authz.revoked",
        &format!("support: {avery}")
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_gives_takes_or_makes_a_role_past_their_own_permissions() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, roles) = post(
        &hub,
        "/api/v1/authz/roles/make",
        &owner,
        json!({ "name": "Support lead",
                "permissions": ["service:read", "customers:read", "staff:read", "staff:manage",
                                "roles:manage", "audit:read", "support:access",
                                "requests:read", "requests:answer"] }),
    )
    .await;
    assert!(role(&roles, "support-lead").is_some(), "{roles}");
    let (lead, lead_cookie) = person(&hub, "lead@example.com", Some("support-lead")).await;
    let (helper, _) = person(&hub, "helper@example.com", None).await;
    let (admin, _) = person(&hub, "admin@example.com", Some("admin")).await;

    // The lead gives Support (all theirs to give) and takes it back.
    let (status, staff) = post(
        &hub,
        "/api/v1/authz/grant",
        &lead_cookie,
        json!({ "account": helper, "role": "support" }),
    )
    .await;
    assert_eq!(status, 200, "{staff}");
    let roles_offered: Vec<(String, bool)> = staff["roles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|role| {
            (
                role["id"].as_str().unwrap().to_string(),
                role["yours"].as_bool().unwrap(),
            )
        })
        .collect();
    assert!(roles_offered.contains(&("support".into(), true)));
    assert!(roles_offered.contains(&("admin".into(), false)));
    assert_eq!(
        post(
            &hub,
            "/api/v1/authz/revoke",
            &lead_cookie,
            json!({ "account": helper, "role": "support" }),
        )
        .await
        .0,
        200
    );

    // Not Admin, to anyone, themself included; not taken from an Admin; no role past theirs.
    for (path, body) in [
        (
            "/api/v1/authz/grant",
            json!({ "account": lead, "role": "admin" }),
        ),
        (
            "/api/v1/authz/grant",
            json!({ "account": helper, "role": "billing" }),
        ),
        (
            "/api/v1/authz/revoke",
            json!({ "account": admin, "role": "admin" }),
        ),
        (
            "/api/v1/authz/roles/make",
            json!({ "name": "Money", "permissions": ["billing:manage"] }),
        ),
        (
            "/api/v1/authz/roles/edit",
            json!({ "id": "support-lead", "name": "Support lead",
                    "permissions": ["staff:manage", "roles:manage", "settings:manage"] }),
        ),
    ] {
        let answer = post(&hub, path, &lead_cookie, body).await;
        assert_eq!(
            code(&answer),
            (403, "beyond_your_permissions"),
            "{path} {}",
            answer.1
        );
        let message = answer.1["error"]["message"].as_str().unwrap().to_string();
        assert!(message.contains("You do not hold"), "{message}");
    }
    assert!(
        !hub.accounts
            .authz()
            .can(false, &lead, Permission::BillingManage)
    );
    assert!(
        hub.accounts
            .authz()
            .can(false, &admin, Permission::ServiceManage)
    );
}
