//! Customers › Add a customer on a hub that sends no mail: the form's choices; the customer made on
//! the plan in a space of their own, let in at once, the invite listed as used by them and handed
//! over; the welcome link shown once, working once; an address with an account refused with
//! nothing made; and only staff holding `customers:manage` may.

use serde_json::{Value, json};

use super::{call, grace, token_in};
use crate::commercial::tenancy::tests::tenants::Hosted;
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};

/// Every customer the console lists.
async fn customers(hub: &Hosted, cookie: &str) -> Vec<Value> {
    let (status, console) = call(hub, "/api/v1/tenancy/console", None, cookie).await;
    assert_eq!(status, 200, "{console}");
    console["customers"].as_array().unwrap().clone()
}

fn code(answer: &(u16, Value)) -> (u16, &str) {
    (
        answer.0,
        answer.1["error"]["code"].as_str().unwrap_or_default(),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_add_a_customer_on_a_plan_and_hand_over_the_welcome_link_that_works_once() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (status, form) = call(&hub, "/api/v1/tenancy/customers", None, &owner).await;
    assert_eq!(status, 200, "{form}");
    assert_eq!(
        (&form["days"], &form["days_default"]),
        (&json!([1, 7, 30]), &json!(7))
    );
    assert_eq!(form["mail"], false, "this hub sends no mail");
    let plans: Vec<&str> = (form["plans"].as_array().unwrap().iter())
        .map(|plan| plan["id"].as_str().unwrap())
        .collect();
    assert_eq!(plans, ["free", "pro"]);

    let before = customers(&hub, &owner).await.len();
    let body = grace("Grace@Example.com", 7);
    let (status, made) = call(&hub, "/api/v1/tenancy/customers", Some(body), &owner).await;
    assert_eq!(status, 200, "{made}");
    assert_eq!(
        (&made["name"], &made["email"]),
        (&json!("Grace Hopper"), &json!("grace@example.com"))
    );
    assert_eq!(made["mailed"], false, "handed over, not emailed");
    let link = made["link"].as_str().unwrap();
    assert!(link.contains("/join#dgl_"), "{link}");
    let message = &made["message"];
    assert!(
        message["body"].as_str().unwrap().contains(link),
        "{message}"
    );
    assert!(
        message["subject"]
            .as_str()
            .unwrap()
            .ends_with("account is ready"),
        "{message}"
    );
    assert_eq!(message["note"], "Grace, this one is for you.");
    assert_eq!(
        message["offers"],
        json!(["50% off for your first 3 months", "20% off for life"])
    );

    // Her own space, on Pro, in at once though the hub keeps a waiting list.
    let listed = customers(&hub, &owner).await;
    assert_eq!(listed.len(), before + 1);
    let row = listed
        .iter()
        .find(|row| row["email"] == "grace@example.com")
        .unwrap();
    assert_eq!(
        (&row["tenant"], &row["waiting"]),
        (&made["tenant"], &json!(false))
    );
    assert_eq!(
        (&row["plan"], &row["basis"]),
        (&json!("pro"), &json!("comped"))
    );
    assert_eq!(
        row["username"],
        Value::Null,
        "her username is hers to choose"
    );
    // Sign-ups › Invites lists the invite made for her: used once, by her, its link handed over.
    let (_, invites) = call(&hub, "/api/v1/tenancy/invites", None, &owner).await;
    let invite = (invites["invites"].as_array().unwrap().iter())
        .find(|invite| invite["id"] == made["invite"])
        .unwrap();
    assert_eq!(
        (&invite["state"], &invite["sent_via"]),
        (&json!("used_up"), &json!("link"))
    );
    assert_eq!(invite["used_by"][0]["username"], "Grace Hopper");
    assert_eq!(invite["used_by"][0]["made"]["account"], made["account"]);

    // The link works once.
    let token = json!({ "token": token_in(link) });
    let (status, check) = call(&hub, "/api/v1/identity/join", Some(token.clone()), "").await;
    assert_eq!(status, 200, "{check}");
    assert_eq!(
        (&check["first_name"], &check["plan_name"]),
        (&json!("Grace"), &json!("Pro"))
    );
    let password = json!({ "token": token["token"], "password": "the harbour lights at dawn" });
    let path = "/api/v1/identity/join/password";
    let (status, set) = call(&hub, path, Some(password.clone()), "").await;
    assert_eq!(status, 200, "{set}");
    let again = call(&hub, path, Some(password), "").await;
    assert_eq!(code(&again), (400, "invalid_link"));

    // The same address again is refused, and nothing is made.
    let body = grace("GRACE@example.com", 7);
    let taken = call(&hub, "/api/v1/tenancy/customers", Some(body), &owner).await;
    assert_eq!(code(&taken), (409, "email_taken"), "{}", taken.1);
    // A welcome link lives one of the form's days; a plan is one the site offers.
    let odd = call(
        &hub,
        "/api/v1/tenancy/customers",
        Some(grace("lin@example.com", 3)),
        &owner,
    );
    assert_eq!(code(&odd.await), (400, "invalid_invite"));
    let mut unknown = grace("lin@example.com", 7);
    unknown["plan"] = json!("platinum");
    let unknown = call(&hub, "/api/v1/tenancy/customers", Some(unknown), &owner).await;
    assert_eq!(code(&unknown), (400, "unknown_plan"));
    let mut nameless = grace("lin@example.com", 7);
    nameless["first_name"] = json!("  ");
    let nameless = call(&hub, "/api/v1/tenancy/customers", Some(nameless), &owner).await;
    assert_eq!(code(&nameless), (400, "invalid_name"));
    assert_eq!(customers(&hub, &owner).await.len(), before + 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_without_customers_manage_are_refused_and_a_customer_finds_nothing() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let account = hub
        .accounts
        .sign_up_password("support@example.com", "a long enough password")
        .await
        .unwrap();
    let authz = hub.accounts.authz();
    authz
        .grant(&account.id, "support", "server", None)
        .await
        .unwrap();
    let support = format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    );
    let form = call(&hub, "/api/v1/tenancy/customers", None, &support).await;
    let made = call(
        &hub,
        "/api/v1/tenancy/customers",
        Some(grace("grace@example.com", 7)),
        &support,
    );
    for answer in [form, made.await] {
        assert_eq!(code(&answer), (403, "not_permitted"), "{}", answer.1);
        let message = answer.1["error"]["message"].as_str().unwrap();
        assert!(message.contains("customers:manage"), "{message}");
    }
    let customer = hub
        .accounts
        .sign_up_password("lin@example.com", "a long enough password")
        .await
        .unwrap();
    let cookie = format!(
        "dg_session={}",
        hub.accounts.open_session(&customer.id, None).await.unwrap()
    );
    let refused = call(
        &hub,
        "/api/v1/tenancy/customers",
        Some(grace("grace@example.com", 7)),
        &cookie,
    );
    assert_eq!(code(&refused.await), (404, "not_found"));
    let owner = operator_cookie(&hub).await;
    let listed = customers(&hub, &owner).await;
    assert!(
        listed.iter().all(|row| row["email"] != "grace@example.com"),
        "nothing was made"
    );
}
