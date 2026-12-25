//! The connected apps over HTTP, as the connected apps screen calls them (connect-scopes rule 7):
//! the person's own apps with their switches and session end, a switch turned on that holds at
//! once for the app's live token, a session ended, and the refusals: another site, another
//! person's app, no session. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use axum::http::header;
use serde_json::{Value, json};

use super::consent::connect_with;
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};
use crate::identity::apps::http::{
    IDENTITY_APP_END, IDENTITY_APP_SCOPES_SET, IDENTITY_APPS_LIST, shown,
};
use crate::identity::apps::model::{AppChanged, ConnectedApps};
use crate::identity::apps::store::Connection;
use crate::identity::model::Scope;

/// The list, as the screen reads it: a same-origin `GET` from a page the hub served.
async fn list(hub: &Hosted, cookie: Option<&str>) -> reqwest::Response {
    let mut request = hub
        .http
        .get(format!("{}{}", hub.url, IDENTITY_APPS_LIST.path))
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.send().await.unwrap()
}

/// A change, as `call()` posts it from the screen: JSON, with the page's `Origin` and
/// `Sec-Fetch-Site: same-origin`. `from_page: false` is a request from another site.
async fn change(
    hub: &Hosted,
    path: &str,
    cookie: &str,
    from_page: bool,
    body: Value,
) -> reqwest::Response {
    let request = hub
        .http
        .post(format!("{}{path}", hub.url))
        .header(header::COOKIE, cookie)
        .header(header::ACCEPT, "application/json")
        .json(&body);
    let request = if from_page {
        request
            .header(header::ORIGIN, &hub.url)
            .header("sec-fetch-site", "same-origin")
    } else {
        request
            .header(header::ORIGIN, "https://elsewhere.example")
            .header("sec-fetch-site", "cross-site")
    };
    request.send().await.unwrap()
}

async fn code(response: reqwest::Response) -> (u16, String) {
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        IDENTITY_APPS_LIST.refusals.contains(&code.as_str()),
        "{body}"
    );
    assert!(
        body["error"]["next"]
            .as_str()
            .is_some_and(|next| !next.is_empty()),
        "{body}"
    );
    (status, code)
}

#[test]
fn a_connection_shows_all_five_switches_each_on_when_held() {
    let connection = Connection {
        family: "f1".into(),
        name: "Claude".into(),
        scope: "machines.run approvals offline_access".into(),
        active_at: 0,
        ends_at: Some(8 * 3600),
    };
    let app = shown(&connection);
    assert_eq!(app.id, "f1");
    assert_eq!(
        app.switches.iter().map(|s| s.id).collect::<Vec<_>>(),
        Scope::ALL
    );
    let on: Vec<Scope> = app.switches.iter().filter(|s| s.on).map(|s| s.id).collect();
    assert_eq!(on, [Scope::MachinesRun, Scope::Approvals]);
    assert_eq!(app.active_at, "1970-01-01T00:00:00.000Z");
    assert_eq!(
        app.session_ends_at.as_deref(),
        Some("1970-01-01T08:00:00.000Z")
    );
    let everything = shown(&Connection {
        scope: "mcp".into(),
        ends_at: None,
        ..connection
    });
    assert!(everything.switches.iter().all(|s| s.on));
    assert_eq!(everything.session_ends_at, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_person_turns_a_switch_on_for_a_live_app_and_ends_its_session() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let on = [
        Scope::MachinesRun,
        Scope::MachinesManage,
        Scope::Agenticff,
        Scope::Approvals,
    ];
    let (mut person, _) = connect_with(&hub, "Claude", "mcp offline_access", &on).await;
    let cookie = person.cookie.clone();

    // Signed out: told to sign in, and where.
    assert_eq!(
        code(list(&hub, None).await).await,
        (401, "sign_in_required".into())
    );

    let answer = list(&hub, Some(&cookie)).await;
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["cache-control"], "no-store");
    let apps: ConnectedApps = answer.json().await.unwrap();
    assert_eq!(apps.apps.len(), 1, "{apps:?}");
    let app = &apps.apps[0];
    assert_eq!(app.name, "Claude");
    assert!(
        app.session_ends_at.is_some(),
        "the session the person chose ends"
    );
    let files = app
        .switches
        .iter()
        .find(|s| s.id == Scope::MachinesFiles)
        .unwrap();
    assert!(!files.on, "left off at Connect");

    // Another site cannot change it, and nothing changes.
    let every = Scope::ALL.map(|scope| scope.as_str());
    let refused = change(
        &hub,
        IDENTITY_APP_SCOPES_SET.path,
        &cookie,
        false,
        json!({ "id": app.id, "scopes": every }),
    )
    .await;
    assert_eq!(code(refused).await, (403, "not_from_this_hub".into()));

    // Files on, from the screen: the receipt, and the app's live token holds it at once.
    let turned = change(
        &hub,
        IDENTITY_APP_SCOPES_SET.path,
        &cookie,
        true,
        json!({ "id": app.id, "scopes": every }),
    )
    .await;
    assert_eq!(turned.status(), 200);
    let changed: AppChanged = turned.json().await.unwrap();
    assert!(
        changed.recorded.starts_with("Claude: "),
        "{}",
        changed.recorded
    );
    assert!(changed.apps.apps[0].switches.iter().all(|s| s.on));
    let whoami: Value =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut person, "whoami", json!({})).await);
    assert_eq!(whoami["scopes_missing"], json!([]), "{whoami}");

    // Someone else, signed in to their own account, cannot see or change it.
    let other = hub.first_connect("Codex").await;
    let theirs: ConnectedApps = list(&hub, Some(&other.cookie)).await.json().await.unwrap();
    assert!(theirs.apps.iter().all(|shown| shown.id != app.id));
    let stranger = change(
        &hub,
        IDENTITY_APP_END.path,
        &other.cookie,
        true,
        json!({ "id": app.id }),
    )
    .await;
    assert_eq!(code(stranger).await, (404, "app_not_found".into()));

    // Ended: gone from the list; ending it again finds nothing.
    let ended = change(
        &hub,
        IDENTITY_APP_END.path,
        &cookie,
        true,
        json!({ "id": app.id }),
    )
    .await;
    assert_eq!(ended.status(), 200);
    let ended: AppChanged = ended.json().await.unwrap();
    assert_eq!(ended.recorded, "Claude: session ended");
    assert!(ended.apps.apps.is_empty(), "{:?}", ended.apps);
    let again = change(
        &hub,
        IDENTITY_APP_END.path,
        &cookie,
        true,
        json!({ "id": app.id }),
    )
    .await;
    assert_eq!(code(again).await, (404, "app_not_found".into()));

    // An answer with a field the screen never sends is refused, not half read.
    let odd = change(
        &hub,
        IDENTITY_APP_SCOPES_SET.path,
        &cookie,
        true,
        json!({ "id": "x", "scopes": [], "extra": 1 }),
    )
    .await;
    assert_eq!(code(odd).await, (400, "invalid_request".into()));
}
