//! The operations panel on a host of its own (`hosts.ops`; docs/platform.md, "The addresses"), over
//! HTTP on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::{at, get, location};
use crate::identity::accounts::roles::Role;
use crate::tenancy::tests::hosted::{Hosted, hosted_with, set_cookie};

const PASSWORD: &str = "a long enough password";

/// A hosted hub with the operations panel on `ops.example.localhost`, and the site, the app,
/// sign-in, MCP and the API on theirs; requests reach it on loopback and name their host.
async fn panel() -> Option<(Hosted, String)> {
    let mut port = String::new();
    let hub = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        json!({
            "public_url": format!("http://app.example.localhost:{port}"),
            "hosts": { "site": "example.localhost", "auth": "auth.example.localhost",
                "mcp": "mcp.example.localhost", "api": "api.example.localhost",
                "ops": "ops.example.localhost" }
        })
    })
    .await?;
    Some((hub, port))
}

/// The operations panel on its own host (docs/platform.md, "The addresses"): Cloud Admin and the
/// operator's pages answer there alone; the customers' app sends them on, the panel sends a
/// customer's path back to the app, opens on Cloud Admin, and its pages call the API there.
#[tokio::test]
async fn the_operations_panel_answers_on_its_own_host_and_nowhere_else() {
    let Some((hub, port)) = panel().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    let (app, ops) = (
        at("app.example.localhost", &port),
        at("ops.example.localhost", &port),
    );
    for (on, path, to) in [
        (
            "app.example.localhost",
            "/cloud/customers/accounts",
            format!("{ops}/cloud/customers/accounts"),
        ),
        ("app.example.localhost", "/admin", format!("{ops}/admin")),
        ("ops.example.localhost", "/home", format!("{app}/home")),
    ] {
        let answer = get(&hub, &host(on), path).await;
        assert_eq!(
            answer.status(),
            StatusCode::PERMANENT_REDIRECT,
            "{on}{path}"
        );
        assert_eq!(location(&answer), to, "{on}{path}");
    }
    let root = get(&hub, &host("ops.example.localhost"), "/").await;
    assert_eq!(root.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&root), "/cloud");
    let api = get(
        &hub,
        &host("ops.example.localhost"),
        "/api/v1/tenancy/console",
    )
    .await;
    assert_ne!(api.status(), StatusCode::PERMANENT_REDIRECT);
}

/// An operator signs in on sign-in's host and works on the panel's: sign-in's page lets its form
/// lead on to the panel (a browser holds a form's redirects to `form-action`), the session is the
/// whole domain's so the panel receives it, and there Cloud Admin's page and its API answer and a
/// change sent from the panel's own page is taken.
#[tokio::test]
async fn an_operator_signs_in_and_works_on_the_panels_host() {
    let Some((hub, port)) = panel().await else {
        return;
    };
    let (auth, ops) = (
        at("auth.example.localhost", &port),
        at("ops.example.localhost", &port),
    );
    let on = |host: &str| format!("{host}:{port}");

    let page = get(&hub, &on("auth.example.localhost"), "/auth/login").await;
    let policy = page.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .to_string();
    let form_action = policy
        .split(';')
        .map(str::trim)
        .find(|directive| directive.starts_with("form-action"))
        .unwrap();
    assert!(
        form_action.split(' ').any(|origin| origin == ops),
        "{policy}"
    );

    let account = hub
        .accounts
        .sign_up_password("operator@example.com", PASSWORD)
        .await
        .unwrap();
    let link = hub
        .accounts
        .issue_role_link(Role::Operator, "server")
        .await
        .unwrap();
    hub.accounts
        .spend_role_link(&link, &account.id)
        .await
        .unwrap();
    // As the role form does (`tenancy/web/roles.rs`): the running hub knows it at once.
    hub.config.know_role(&account.id, Role::Operator, true);
    let signed = hub
        .http
        .post(format!("{}/auth/password", hub.url))
        .header(header::HOST, on("auth.example.localhost"))
        .header(header::ORIGIN, &auth)
        .form(&[
            ("email", "operator@example.com"),
            ("password", PASSWORD),
            ("return_to", "/cloud"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(signed.status(), StatusCode::SEE_OTHER);
    assert!(
        location(&signed).ends_with("/cloud"),
        "{}",
        location(&signed)
    );
    let scope = signed
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with("dg_session="))
        .unwrap()
        .to_string();
    assert!(scope.contains("; Domain=example.localhost"), "{scope}");
    let cookie = set_cookie(&signed, "dg_session").unwrap();

    let on_panel = |path: &str| {
        hub.http
            .get(format!("{}{path}", hub.url))
            .header(header::HOST, on("ops.example.localhost"))
            .header(header::COOKIE, &cookie)
    };
    let cloud = on_panel("/cloud").send().await.unwrap();
    assert_eq!(cloud.status(), StatusCode::OK);
    let console = on_panel("/api/v1/tenancy/console").send().await.unwrap();
    assert_eq!(console.status(), StatusCode::OK);

    let saved = hub
        .http
        .post(format!("{}/api/v1/settings/save", hub.url))
        .header(header::HOST, on("ops.example.localhost"))
        .header(header::COOKIE, &cookie)
        // No Sec-Fetch-Site, as from a browser that sends none: the panel's origin is checked.
        .header(header::ORIGIN, &ops)
        .json(&json!({ "group": "passwords", "values": { "passwords.min_length": "16" } }))
        .send()
        .await
        .unwrap();
    let status = saved.status();
    let answer: Value = saved.json().await.unwrap();
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["changed"], json!(["passwords.min_length"]));
}
