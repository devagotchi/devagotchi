//! What a customer's page answers: a customer staff added who has not signed in yet (who they are,
//! the invite they came by, their welcome link live, their plan and who changed it); an active
//! customer with a machine and an AI app, against their plan's limits; and only for staff who may
//! read customers, about a space that is a customer's.

use serde_json::{Value, json};

use super::{call, code, customer, holding, hub, page};
use crate::commercial::tenancy::web::tests::operator::operator_cookie;
use crate::identity::accounts::tenants;
use crate::site::LIMIT_KEYS;

/// Grace Hopper as Customers › Add a customer sends her: on Pro, comped for early adopters, with
/// the team's note and two offers, her welcome link live seven days.
pub(in crate::commercial::tenancy::console::customer) fn grace() -> Value {
    json!({
        "email": "grace@example.com",
        "first_name": "Grace",
        "last_name": "Hopper",
        "plan": "pro",
        "grant": { "cohort": "early-adopters", "ends": "" },
        "note": "Grace, this one is for you.",
        "offers": [
            { "percent_off": 50, "duration": "repeating", "months": 3 },
            { "percent_off": 20, "duration": "forever" }
        ],
        "days": 7,
    })
}

/// The limit `key` of a page.
fn limit<'a>(page: &'a Value, key: &str) -> &'a Value {
    (page["limits"].as_array().unwrap().iter())
        .find(|limit| limit["key"] == key)
        .unwrap_or_else(|| panic!("no limit {key}: {page}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_customer_added_directly_shows_who_they_are_how_they_came_in_and_that_they_cannot_sign_in_yet()
 {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (status, made) = call(&hub, "/api/v1/tenancy/customers", Some(grace()), &owner).await;
    assert_eq!(status, 200, "{made}");
    let tenant = made["tenant"].as_str().unwrap();
    let shown = page(&hub, tenant, &owner).await;

    // Who she is, and that she cannot sign in until she uses her welcome link.
    let row = &shown["customer"];
    assert_eq!(
        (&row["name"], &row["email"], &row["tenant"]),
        (
            &json!("Grace Hopper"),
            &json!("grace@example.com"),
            &json!(tenant)
        )
    );
    assert_eq!(shown["account"], made["account"]);
    assert_eq!(
        (&shown["password"], &shown["passkeys"]),
        (&json!(false), &json!(0))
    );
    assert_eq!(shown["added_directly"], true);
    assert_eq!(shown["welcome_until"], made["expires_at"]);
    assert!(shown["joined_at"].as_u64().unwrap() > 0);
    assert_eq!(row.get("suspended_at"), None, "her space runs");
    assert_eq!(shown["can_change"], true);
    // Her space's address, its kind with it.
    let addresses = shown["addresses"].as_array().unwrap();
    assert_eq!(addresses.len(), 1, "{shown}");
    assert_eq!(addresses[0]["kind"], "random");
    assert!(
        addresses[0]["host"]
            .as_str()
            .unwrap()
            .ends_with(".hub.example")
    );
    // The invite she came by: its note and offers, made by the operator.
    let invite = &shown["invite"];
    assert_eq!(invite["id"], made["invite"]);
    assert_eq!(invite["note"], "Grace, this one is for you.");
    assert_eq!(invite["offers"].as_array().unwrap().len(), 2);
    assert_eq!(invite["created_by"], "Jesse");
    // Her plan now and how it came to be: let in on the invite, comped for early adopters.
    assert_eq!(
        (&row["plan"], &row["basis"], &row["cohort"]),
        (&json!("pro"), &json!("comped"), &json!("early-adopters"))
    );
    let history = shown["history"].as_array().unwrap();
    assert_eq!(history[0]["event"], "tenant.admitted", "{history:?}");
    assert!(
        history[0]["detail"]
            .as_str()
            .unwrap()
            .starts_with("invite inv_")
    );
    // What she holds against Pro's limits: nothing yet.
    let keys: Vec<&str> = (shown["limits"].as_array().unwrap().iter())
        .map(|limit| limit["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, LIMIT_KEYS);
    assert_eq!(
        limit(&shown, "machines"),
        &json!({ "key": "machines", "used": 0, "most": 5, "unlimited": false })
    );
    assert_eq!(limit(&shown, "projects")["unlimited"], true);
    assert_eq!(limit(&shown, "domains")["most"], Value::Null);
    assert_eq!(
        (&shown["machines"], &shown["apps"], &shown["notes"]),
        (&json!([]), &json!([]), &json!([]))
    );
    assert_eq!(shown["welcome_days"], json!([1, 7, 30]));
    assert_eq!(shown["mail"], false);
    assert!(
        (shown["events"].as_array().unwrap().iter())
            .any(|event| event["event"] == "tenant.admitted"),
        "{shown}"
    );

    // A change of plan is her history's newest step, by the operator, named.
    let free = json!({ "tenant": tenant, "plan": "free", "basis": "standard" });
    let (status, _) = call(&hub, "/api/v1/tenancy/plan", Some(free), &owner).await;
    assert_eq!(status, 200);
    let shown = page(&hub, tenant, &owner).await;
    let newest = &shown["history"][0];
    assert_eq!(
        (&newest["event"], &newest["detail"]),
        (&json!("tenant.plan"), &json!("free"))
    );
    assert_eq!(newest["by"], "Jesse");
    assert_eq!(shown["history"].as_array().unwrap().len(), 2);
    assert_eq!(limit(&shown, "machines")["most"], 2, "Free's two machines");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_active_customer_shows_their_machines_and_ai_apps_against_their_plans_limits() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let person = hub.first_connect("Claude").await;
    let grant = hub
        .accounts
        .verify_access(&person.token)
        .await
        .unwrap()
        .unwrap();
    let (account, tenant) = (grant.account.id.clone(), grant.account.tenant.clone());
    hub.accounts
        .admit(std::slice::from_ref(&tenant), None, "server")
        .await
        .unwrap();
    // A machine joined with a code of theirs, stored under their space's tag.
    let stored = format!("{}-laptop", tenants::tag(&tenant));
    let join = hub
        .hub
        .links
        .issue_owned_code(&account, &stored)
        .await
        .unwrap();
    hub.hub
        .links
        .enroll_owned(&stored, &join, "a-public-key")
        .await
        .unwrap();

    let shown = page(&hub, &tenant, &owner).await;
    let machines = shown["machines"].as_array().unwrap();
    assert_eq!(machines.len(), 1, "{shown}");
    assert_eq!(machines[0]["name"], "laptop", "the name they gave it");
    assert_eq!(machines[0]["online"], false, "its link is not connected");
    assert!(machines[0]["joined_at"].as_u64().unwrap() > 0);
    let apps = shown["apps"].as_array().unwrap();
    assert_eq!(apps.len(), 1, "{shown}");
    let app = apps[0]["name"].as_str().unwrap();
    assert!(app.starts_with("Claude"), "{app}");
    let made_by = shown["customer"]["made_by"].as_str().unwrap();
    assert!(
        made_by.starts_with("Claude"),
        "the app whose connect made it: {made_by}"
    );
    assert_eq!(
        limit(&shown, "machines"),
        &json!({ "key": "machines", "used": 1, "most": 2, "unlimited": false })
    );
    assert_eq!(limit(&shown, "clients")["used"], 1);
    assert_eq!(shown["added_directly"], false);
    assert_eq!(shown["invite"], Value::Null);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_page_is_for_staff_who_read_customers_and_names_only_a_customers_space() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, tenant, customer_cookie) = customer(&hub, "lin@example.com").await;
    let path = format!("/api/v1/tenancy/customers/{tenant}");
    // Support reads customers and changes none of them.
    let (_, _, support) = holding(&hub, "support@example.com", "support").await;
    let seen = page(&hub, &tenant, &support).await;
    assert_eq!(seen["can_change"], false);
    // A customer finds nothing there, their own space included.
    let refused = call(&hub, &path, None, &customer_cookie).await;
    assert_eq!(code(&refused), (404, "not_found"));
    // No space, or the hub's own: no customer's.
    let home = hub.accounts.home_tenant().await.unwrap();
    for other in [
        "t-00000000-0000-4000-8000-000000000000",
        home.as_str(),
        "nonsense",
    ] {
        let path = format!("/api/v1/tenancy/customers/{other}");
        let unknown = call(&hub, &path, None, &owner).await;
        assert_eq!(
            code(&unknown),
            (404, "unknown_tenant"),
            "{other}: {}",
            unknown.1
        );
    }
    // Staff whose roles hold no customers:read are told which permission it needs.
    let every = crate::identity::authz::model::Permission::ALL
        .into_iter()
        .collect();
    let authz = hub.accounts.authz();
    let role = authz
        .make_role(
            "server",
            &every,
            "Settings",
            "Runs the settings.",
            &["service:read".into()],
        )
        .await
        .unwrap();
    let (_, _, settings) = holding(&hub, "settings@example.com", &role).await;
    let refused = call(&hub, &path, None, &settings).await;
    assert_eq!(code(&refused), (403, "not_permitted"));
    let message = refused.1["error"]["message"].as_str().unwrap();
    assert!(message.contains("customers:read"), "{message}");
}
