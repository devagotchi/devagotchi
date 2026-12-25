//! Comped plans and usage on a hosted hub, the whole router as it serves (increment 362,
//! `.ai/commercial/archive/comped-plans-and-usage.md`): the operator puts a person on a paid plan for
//! free, for a cohort, until a day, and the person's next call is on it; the row says so and
//! the chain records it; a bad end, cohort or basis changes nothing; what the person's AI calls
//! is metered and shown on `/operator/usage` and by `tenancy_usage_get`, to the operator alone; and
//! a comped plan that has ended is the site's default plan. On the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use serde_json::{Value, json};

use super::operator::{hub_on, operator_cookie};
use crate::commercial::tenancy::{
    access::{Basis, Grant},
    tests::tenants::{Hosted, Person},
};

async fn whoami(hub: &Hosted, person: &mut Person) -> Value {
    devagotchi_mcp::outputs::payload_of(&hub.call(person, "whoami", json!({})).await)
}

async fn plan_form(hub: &Hosted, cookie: &str, fields: &[(&str, &str)]) -> (u16, String) {
    Hosted::text(hub.form("/operator/plan", Some(cookie), fields).await).await
}

async fn usage(hub: &Hosted, cookie: Option<&str>, query: &str) -> (u16, Value) {
    let response = hub
        .get(&format!("/api/v1/tenancy/usage{query}"), cookie)
        .await;
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_operator_comps_a_cohort_on_a_paid_plan_and_sees_what_everyone_uses() {
    let stores: Vec<Option<String>> = crate::engine::store::testing::empty_postgres()
        .await
        .into_iter()
        .map(Some)
        .collect();
    for store in stores {
        comped(or_skip!(hub_on(store.as_deref(), None))).await;
    }
}

async fn comped(hub: Hosted) {
    let operator = operator_cookie(&hub).await;
    let mut person = hub.first_connect("Claude").await;
    let tenant = whoami(&hub, &mut person).await["tenant"]
        .as_str()
        .unwrap()
        .to_string();
    let (status, _) = Hosted::text(
        hub.form(
            "/operator/admit",
            Some(&operator),
            &[
                ("tenant", tenant.as_str()),
                (&format!("plan.{tenant}"), "free"),
            ],
        )
        .await,
    )
    .await;
    assert_eq!(status, 303);

    // Pro, comped for friends and family until a day: the person's next call is on Pro.
    let comp = [
        ("tenant", tenant.as_str()),
        ("plan", "pro"),
        ("basis", "comped"),
        ("cohort", "friends-and-family"),
        ("ends", "2099-01-01"),
        ("note", "my sister"),
    ];
    let (status, body) = plan_form(&hub, &operator, &comp).await;
    assert_eq!(status, 303, "{body}");
    assert_eq!(whoami(&hub, &mut person).await["plan"], "pro");
    let (_, html) = Hosted::text(hub.get("/operator", Some(&operator)).await).await;
    for expected in [
        "Comped for friends-and-family until 2099-01-01",
        "<option value=\"comped\" selected>Comped (free)</option>",
        "name=\"cohort\" value=\"friends-and-family\"",
        "type=\"date\" value=\"2099-01-01\"",
        "name=\"note\" value=\"my sister\"",
        "href=\"/operator/usage\"",
    ] {
        assert!(html.contains(expected), "{expected:?} in {html}");
    }
    let events = hub.accounts.events(&tenant, 20).await.unwrap();
    assert!(
        events.iter().any(|e| e.event == "tenant.plan"
            && e.detail == "pro, comped for friends-and-family until 2099-01-01"),
        "{events:?}"
    );

    // What the form cannot keep straight changes nothing.
    for (field, value, said) in [
        ("ends", "next week", "next week is not a date"),
        ("cohort", "Friends & Family", "a cohort is lowercase"),
        ("basis", "free-forever", "is not standard, comped or paid"),
    ] {
        let fields: Vec<(&str, &str)> = comp
            .iter()
            .map(|&(name, old)| (name, if name == field { value } else { old }))
            .collect();
        let (status, body) = plan_form(&hub, &operator, &fields).await;
        assert_eq!(status, 400, "{field}: {body}");
        assert!(body.contains(said), "{said:?} in {body}");
    }
    assert_eq!(whoami(&hub, &mut person).await["plan"], "pro");

    // Moved to standard, the end the row still shows is dropped: only a comped plan ends.
    let standard = [
        ("tenant", tenant.as_str()),
        ("plan", "pro"),
        ("basis", "standard"),
        ("cohort", "friends-and-family"),
        ("ends", "2099-01-01"),
    ];
    let (status, body) = plan_form(&hub, &operator, &standard).await;
    assert_eq!(status, 303, "{body}");
    let events = hub.accounts.events(&tenant, 20).await.unwrap();
    assert_eq!(
        events[0].detail, "pro for friends-and-family",
        "newest first"
    );
    let (status, body) = plan_form(&hub, &operator, &comp).await;
    assert_eq!(status, 303, "{body}");

    // What the person's AI calls is metered: the calls above, and these.
    for tool in ["whoami", "whoami", "machines"] {
        hub.call(&mut person, tool, json!({})).await;
    }
    hub.hub.analytics.as_ref().unwrap().flush().await;
    let (status, answer) = usage(&hub, Some(&operator), "?days=7").await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["metered"], true);
    assert_eq!(answer["days"], 7);
    let row = answer["tenants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["tenant"] == tenant.as_str())
        .unwrap_or_else(|| panic!("{tenant} in {answer}"))
        .clone();
    assert_eq!(
        (
            &row["plan"],
            &row["basis"],
            &row["cohort"],
            &row["ends"],
            &row["ended"]
        ),
        (
            &json!("pro"),
            &json!("comped"),
            &json!("friends-and-family"),
            &json!("2099-01-01"),
            &json!(false)
        ),
        "{row}"
    );
    let calls = row["totals"]["calls"].as_u64().unwrap();
    assert!(calls >= 6, "{row}");
    assert!(row["totals"]["answer_bytes"].as_u64().unwrap() > 0, "{row}");
    assert_eq!(row["top_tools"][0], "whoami", "{row}");
    let group = answer["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["basis"] == "comped")
        .unwrap_or_else(|| panic!("a comped group in {answer}"))
        .clone();
    assert_eq!(
        (&group["plan"], &group["cohort"], &group["tenants"]),
        (&json!("pro"), &json!("friends-and-family"), &json!(1))
    );
    assert_eq!(group["totals"]["calls"].as_u64(), Some(calls));
    let tools = answer["tools"].as_array().unwrap();
    assert!(
        tools
            .iter()
            .any(|tool| tool["tool"] == "machines" && tool["tenants"] == 1),
        "{answer}"
    );
    let (status, html) =
        Hosted::text(hub.get("/operator/usage?days=7", Some(&operator)).await).await;
    assert_eq!(status, 200, "{html}");
    for expected in [
        "<h1>Usage</h1>",
        &format!("<code>{tenant}</code>"),
        "<td>Pro</td><td>Comped (free)</td><td>friends-and-family</td><td>1</td>",
        "Comped for friends-and-family until 2099-01-01",
        "<code>whoami</code>",
        "aria-current=\"page\">7 days</a>",
    ] {
        assert!(html.contains(expected), "{expected:?} in {html}");
    }
    assert!(!html.contains("<script"), "{html}");

    // To anyone but the operator, neither is there.
    let (missing, _) = Hosted::text(hub.get("/no-such-page", None).await).await;
    for cookie in [None, Some(person.cookie.as_str())] {
        let (status, _) = Hosted::text(hub.get("/operator/usage", cookie).await).await;
        assert_eq!(status, missing, "{cookie:?}");
        let (status, answer) = usage(&hub, cookie, "").await;
        assert_eq!(
            (status, &answer["error"]["code"]),
            (404, &json!("not_found"))
        );
    }
    let (status, answer) = usage(&hub, Some(&operator), "?days=5").await;
    assert_eq!(
        (status, &answer["error"]["code"]),
        (400, &json!("invalid_request"))
    );

    // A comped plan that has ended is the site's default plan, and shows as ended.
    let ended = Grant {
        plan: "pro".into(),
        basis: Basis::Comped,
        cohort: "friends-and-family".into(),
        note: String::new(),
        ends_at: Some(86_400),
    };
    hub.accounts
        .set_grant(&tenant, &ended, "acct_operator")
        .await
        .unwrap();
    assert_eq!(whoami(&hub, &mut person).await["plan"], "free");
    let (_, answer) = usage(&hub, Some(&operator), "").await;
    let row = answer["tenants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["tenant"] == tenant.as_str())
        .unwrap()
        .clone();
    assert_eq!(
        (&row["plan"], &row["basis"], &row["ended"], &row["ends"]),
        (
            &json!("free"),
            &json!("standard"),
            &json!(true),
            &json!("1970-01-02")
        ),
        "{row}"
    );
    let (_, html) = Hosted::text(hub.get("/operator", Some(&operator)).await).await;
    assert!(
        html.contains("Comped until 1970-01-02: now on the default plan"),
        "{html}"
    );
}
