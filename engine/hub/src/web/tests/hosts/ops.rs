//! The operations panel on a host of its own (`hosts.ops`; docs/platform.md, "The addresses"), over
//! HTTP on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use axum::http::StatusCode;
use serde_json::json;

use super::{at, get, location};
use crate::tenancy::tests::hosted::hosted_with;

/// The operations panel on its own host (docs/platform.md, "The addresses"): Cloud Admin and the
/// operator's pages answer there alone; the customers' app sends them on, the panel sends a
/// customer's path back to the app, opens on Cloud Admin, and its pages call the API there.
#[tokio::test]
async fn the_operations_panel_answers_on_its_own_host_and_nowhere_else() {
    let mut port = String::new();
    let Some(hub) = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        json!({
            "public_url": format!("http://app.example.localhost:{port}"),
            "hosts": { "site": "example.localhost", "auth": "auth.example.localhost",
                "mcp": "mcp.example.localhost", "api": "api.example.localhost",
                "ops": "ops.example.localhost" }
        })
    })
    .await
    else {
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
