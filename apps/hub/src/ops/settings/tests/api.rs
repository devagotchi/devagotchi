use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::Hosted;
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};

fn list(hub: &Hosted, cookie: &str) -> reqwest::RequestBuilder {
    hub.http
        .get(format!("{}/api/v1/settings", hub.url))
        .header(axum::http::header::COOKIE, cookie)
}

fn save(hub: &Hosted, cookie: &str, origin: &str, body: Value) -> reqwest::RequestBuilder {
    hub.http
        .post(format!("{}/api/v1/settings/save", hub.url))
        .header(axum::http::header::COOKIE, cookie)
        .header(axum::http::header::ORIGIN, origin)
        .json(&body)
}

fn setting<'a>(answer: &'a Value, key: &str) -> &'a Value {
    answer["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["settings"].as_array().unwrap())
        .find(|setting| setting["key"] == key)
        .unwrap_or_else(|| panic!("{key} in {answer}"))
}

/// The app's settings screen reads and saves the same settings as `/admin`, by the same rules:
/// the owner (an operator here) changes them, nobody else sees them, a save comes only from the
/// hub's own page, it is all of a group or nothing with every reason, it is in force at once,
/// and what the configuration pins is shown with where to change it and never changed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_app_reads_and_saves_the_hubs_settings_by_the_same_rules_as_its_admin_page() {
    let store = or_skip!(crate::engine::store::testing::empty_postgres());
    let hub = or_skip!(hub_on(Some(&store), None));
    let owner = operator_cookie(&hub).await;

    // Every group, the values in force, the pinned one with where to change it, the keys set
    // when the hub is deployed.
    let read = list(&hub, &owner).send().await.unwrap();
    assert_eq!(read.status(), 200);
    assert_eq!(read.headers()["cache-control"], "no-store");
    let answer: Value = read.json().await.unwrap();
    assert_eq!(answer["can_change"], true);
    let ids: Vec<&str> = answer["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "sign-up",
            "passwords",
            "machines",
            "workflows",
            "visits",
            "feedback",
            "owner",
            "email"
        ]
    );
    // The install's owner address: where a fresh claim link is emailed (ADR 0020, amended).
    let owner_email = setting(&answer, "identity.owner_email");
    assert_eq!(owner_email["value"], "");
    assert_eq!(owner_email["kind"]["kind"], "text");
    assert_eq!(owner_email["kind"]["max"], 254);
    let length = setting(&answer, "passwords.min_length");
    assert_eq!(length["value"], "8");
    assert_eq!(
        length["kind"],
        json!({ "kind": "number", "min": 8, "max": 128, "unit": "characters" })
    );
    assert!(length["pinned"].is_null());
    let pinned = setting(&answer, "tenancy.starts_per_hour");
    assert!(
        pinned["pinned"]
            .as_str()
            .unwrap()
            .contains("tenancy.starts_per_hour"),
        "{pinned}"
    );
    assert!(
        answer["deploy_time"]
            .as_array()
            .unwrap()
            .iter()
            .any(|key| key["key"] == "tenancy.mode"),
        "{answer}"
    );

    // Nobody else sees them, and nobody else or another site changes them.
    let other = hub.first_connect("Claude").await;
    assert_eq!(
        list(&hub, &other.cookie).send().await.unwrap().status(),
        404
    );
    let body = json!({ "group": "passwords", "values": { "passwords.min_length": "16" } });
    let denied = save(&hub, &other.cookie, &hub.url, body.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), 404);
    let foreign = save(&hub, &owner, "https://elsewhere.example", body.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(foreign.status(), 403);
    let foreign: Value = foreign.json().await.unwrap();
    assert_eq!(foreign["error"]["code"], "not_from_this_hub");
    let unknown = save(
        &hub,
        &owner,
        &hub.url,
        json!({ "group": "no-such-group", "values": {} }),
    )
    .send()
    .await
    .unwrap();
    assert_eq!(unknown.status(), 400);
    let unknown: Value = unknown.json().await.unwrap();
    assert_eq!(unknown["error"]["code"], "unknown_group");

    // Out of range: nothing saved, every reason given.
    let short = save(
        &hub,
        &owner,
        &hub.url,
        json!({ "group": "passwords", "values": { "passwords.min_length": "7" } }),
    )
    .send()
    .await
    .unwrap();
    assert_eq!(short.status(), 400);
    let short: Value = short.json().await.unwrap();
    assert_eq!(short["error"]["code"], "invalid_settings");
    assert!(
        short["error"]["message"]
            .as_str()
            .unwrap()
            .contains("8 to 128"),
        "{short}"
    );
    assert!(hub.accounts.hub_settings().await.unwrap().is_empty());
    assert_eq!(hub.config.live().password_min, 8);

    // Saved: in force at once, and the answer shows it.
    let saved = save(&hub, &owner, &hub.url, body).send().await.unwrap();
    assert_eq!(saved.status(), 200);
    let saved: Value = saved.json().await.unwrap();
    assert_eq!(saved["changed"], json!(["passwords.min_length"]));
    assert_eq!(
        setting(&saved["settings"], "passwords.min_length")["value"],
        "16"
    );
    assert_eq!(hub.config.live().password_min, 16);

    // A switch sent off is off; a pinned value sent anyway changes nothing.
    assert!(hub.config.live().auto_update);
    let off = save(
        &hub,
        &owner,
        &hub.url,
        json!({ "group": "machines", "values": { "machines.auto_update": "off" } }),
    )
    .send()
    .await
    .unwrap();
    assert_eq!(off.status(), 200);
    assert!(!hub.config.live().auto_update);
    let limits = save(
        &hub,
        &owner,
        &hub.url,
        json!({ "group": "sign-up", "values": {
            "tenancy.starts_per_hour": "1",
            "tenancy.max_unsecured": "50",
            "tenancy.anonymous_connect": "off",
            "tenancy.sign_up": "",
            "tenancy.unsecured.machines": "1",
            "tenancy.unsecured.clients": "2",
            "tenancy.unsecured.idle_days": "3"
        } }),
    )
    .send()
    .await
    .unwrap();
    assert_eq!(limits.status(), 200);
    let live = hub.config.live();
    assert_eq!(live.starts_per_hour, 100, "the configuration's value stays");
    assert_eq!(live.max_unsecured, 50);
}
