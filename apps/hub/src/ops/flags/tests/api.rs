//! `flags_list` and `flags_set` through the whole router, as Cloud Admin calls them, and the gate
//! they put on another endpoint: staff read the flags with their value for themselves; only
//! `settings:manage` changes one, from this hub's own pages; a flag turned off answers whoever
//! may call its endpoint `not_available` with the flag's words, and turned on for one account it
//! opens for that account alone. On the test Postgres.

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};

/// An account signed up with a password, let in, holding `role` if any, signed in: its id and
/// its browser's cookies (its session and the panel's beside it, as a sign-in leaves them).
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
        .post(format!("{}/api/v1/flags/set", hub.url))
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

fn flag<'a>(answer: &'a Value, key: &str) -> &'a Value {
    answer["flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|flag| flag["key"] == key)
        .unwrap_or_else(|| panic!("{key} in {answer}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_read_the_flags_and_only_settings_manage_changes_one() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, read_only) = person(&hub, "ro@example.com", Some("read-only")).await;
    let (_, customer) = person(&hub, "carol@example.com", None).await;

    let (status, listed) = get(&hub, "/api/v1/flags", &owner).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["can_change"], true);
    let push = flag(&listed, "notify.push");
    assert_eq!(push["kind"], "release");
    assert_eq!(push["remove_by"], "2027-01-31");
    assert_eq!(push["type"], "boolean");
    assert_eq!(push["default"], false);
    assert_eq!(push["rules"], json!([]));
    // The test hub is a development build: on, by the rule every release flag ships with, for
    // the person asking and for someone signed out alike; on each edition, as it ships here.
    assert_eq!(push["evaluation"]["value"], true);
    assert_eq!(push["evaluation"]["reason"], "TARGETING_MATCH");
    assert_eq!(push["signed_out"]["value"], true);
    assert_eq!(
        push["shipped"],
        json!([
            { "edition": "self_hosted", "value": true },
            { "edition": "hosted", "value": true }
        ])
    );
    assert_eq!(push["last_day"]["date"], "2027-01-31");
    assert!(push["last_day"]["days_left"].is_i64());
    assert!(push["home"].is_null());
    assert!(listed["today"].as_str().unwrap().len() == 10);
    // The test hub's sign-up rule, set as it started, is the one change so far.
    assert_eq!(listed["changes"][0]["key"], "tenancy.sign_up");
    assert_eq!(listed["changes"][0]["by"], "server");
    assert_eq!(listed["changes"].as_array().unwrap().len(), 1);
    // The sign-up rule is shown, and says where it is changed.
    let sign_up = flag(&listed, "tenancy.sign_up");
    assert_eq!(sign_up["kind"], "ops");
    assert!(sign_up["last_day"].is_null());
    assert_eq!(sign_up["home"], "/cloud/signups/waiting#sign-up");
    for key in ["dns.untried_adapters", "tenancy.own_domains"] {
        flag(&listed, key);
    }

    let (status, seen) = get(&hub, "/api/v1/flags", &read_only).await;
    assert_eq!((status, seen["can_change"].clone()), (200, json!(false)));
    assert_eq!(
        code(&get(&hub, "/api/v1/flags", &customer).await),
        (404, "not_found")
    );

    let off = json!({ "key": "notify.push", "rules": [{ "when": [], "value": false }] });
    assert_eq!(
        code(&set(&hub, &read_only, off.clone()).await),
        (403, "not_permitted")
    );
    assert_eq!(
        code(&set(&hub, &customer, off.clone()).await),
        (404, "not_found")
    );
    assert_eq!(
        code(&set(&hub, &owner, json!({ "key": "nobody.this", "rules": [] })).await),
        (400, "unknown_flag")
    );
    assert_eq!(
        code(
            &set(
                &hub,
                &owner,
                json!({ "key": "notify.push", "rules": [{ "when": [], "value": "on" }] })
            )
            .await
        ),
        (400, "invalid_rules")
    );
    assert_eq!(
        code(&set(&hub, &owner, json!({ "key": "notify.push", "extra": 1 })).await),
        (400, "invalid_request")
    );
    // From another site: refused, nothing changed.
    let response = hub
        .http
        .post(format!("{}/api/v1/flags/set", hub.url))
        .header(header::ORIGIN, "https://elsewhere.example")
        .header(header::COOKIE, &owner)
        .json(&off)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 403);
    assert!(hub.config.flags().stored("notify.push").is_none());

    let (status, changed) = set(&hub, &owner, off).await;
    assert_eq!(status, 200, "{changed}");
    assert_eq!(changed["flag"]["evaluation"]["value"], false);
    assert_eq!(changed["flag"]["evaluation"]["reason"], "STATIC");
    assert!(
        changed["recorded"]
            .as_str()
            .unwrap()
            .starts_with("flags.changed notify.push")
    );
    // Who changed it, by name, and the change on the list, as the chain recorded it.
    assert_eq!(changed["flag"]["changed_by"], "Jesse");
    let (_, listed) = get(&hub, "/api/v1/flags", &read_only).await;
    let change = &listed["changes"][0];
    assert_eq!(change["key"], "notify.push");
    assert_eq!(
        (&change["by"], &change["you"]),
        (&json!("Jesse"), &json!(false))
    );
    assert_eq!(change["rules"], json!([{ "when": [], "value": false }]));
    assert!(change["at"].as_str().unwrap().ends_with('Z'));
    // Back to as it ships: the change says so, the latest first.
    let cleared = json!({ "key": "notify.push", "rules": [] });
    assert_eq!(set(&hub, &owner, cleared).await.0, 200);
    let (_, listed) = get(&hub, "/api/v1/flags", &owner).await;
    assert_eq!(listed["changes"][0]["rules"], Value::Null);
    assert_eq!(listed["changes"][0]["you"], true);
    assert_eq!(listed["changes"].as_array().unwrap().len(), 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sign_up_rule_is_changed_on_its_own_page_never_here() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let before = hub.config.flags().stored("tenancy.sign_up");
    let rules = json!({ "key": "tenancy.sign_up", "rules": [{ "when": [], "value": "open" }] });
    let refused = set(&hub, &owner, rules).await;
    assert_eq!(code(&refused), (409, "changed_elsewhere"), "{}", refused.1);
    assert_eq!(refused.1["error"]["next"], "/cloud/signups/waiting#sign-up");
    assert_eq!(hub.config.flags().stored("tenancy.sign_up"), before);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flag_off_answers_not_available_and_on_for_one_account_opens_for_them_alone() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (alice_id, alice) = person(&hub, "alice@example.com", None).await;
    let (_, bob) = person(&hub, "bob@example.com", None).await;

    // On (a development build): the opt-in answers.
    assert_eq!(get(&hub, "/api/v1/notify/push", &bob).await.0, 200);

    // Off for everyone but Alice.
    let rules = json!({ "key": "notify.push", "rules": [
        { "when": [{ "account": alice_id }], "value": true },
        { "when": [], "value": false }
    ]});
    assert_eq!(set(&hub, &owner, rules).await.0, 200);
    let refused = get(&hub, "/api/v1/notify/push", &bob).await;
    assert_eq!(code(&refused), (404, "not_available"), "{}", refused.1);
    assert_eq!(
        refused.1["error"]["message"],
        crate::clients::notify::model::PUSH.off
    );
    assert!(refused.1["error"]["next"].is_string());
    assert_eq!(get(&hub, "/api/v1/notify/push", &alice).await.0, 200);
    // Signed out, the permission answers first: nothing is said about the flag.
    let response = hub
        .http
        .get(format!("{}/api/v1/notify/push", hub.url))
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 401);

    // Back to what it ships with: on for Bob again.
    let cleared = json!({ "key": "notify.push", "rules": [] });
    assert_eq!(set(&hub, &owner, cleared).await.0, 200);
    assert_eq!(get(&hub, "/api/v1/notify/push", &bob).await.0, 200);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_address_page_says_its_own_domains_are_not_available_while_their_flag_is_off() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, carol) = person(&hub, "carol@example.com", None).await;
    let off = json!({ "key": "tenancy.own_domains", "rules": [{ "when": [], "value": false }] });
    assert_eq!(set(&hub, &owner, off).await.0, 200);
    let (status, page) = get(&hub, "/api/v1/tenancy/address", &carol).await;
    if status == 404 {
        // This hub gives its spaces no addresses: nothing to say about domains.
        return;
    }
    assert_eq!(status, 200, "{page}");
    assert!(
        page["domains"]["state"] == "not_available" || page["domains"]["state"] == "not_offered",
        "{page}"
    );
    let response = hub
        .http
        .post(format!("{}/api/v1/tenancy/address/domains", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, &carol)
        .json(&json!({ "domain": "carol.example" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 404);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["error"]["code"], "not_available", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn with_phone_notifications_off_no_page_offers_their_controls() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, carol) = person(&hub, "carol@example.com", None).await;
    let page = |path: &'static str| {
        let hub = &hub;
        let carol = carol.clone();
        async move {
            let (status, html) = Hosted::text(hub.get(path, Some(&carol)).await).await;
            assert_eq!(status, 200, "{path}: {html}");
            html
        }
    };
    // On (a development build): the account page and the approvals page offer them.
    for path in ["/app/me", "/approvals"] {
        assert!(page(path).await.contains("Notify this phone"), "{path}");
    }
    let off = json!({ "key": "notify.push", "rules": [{ "when": [], "value": false }] });
    assert_eq!(set(&hub, &owner, off).await.0, 200);
    for path in ["/app/me", "/approvals"] {
        let html = page(path).await;
        assert!(!html.contains("Notify this phone"), "{path}: {html}");
        assert!(!html.contains("Send me a test approval"), "{path}: {html}");
    }
}
