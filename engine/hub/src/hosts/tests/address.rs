//! The server's IP address loads every part under its path (the operator, 2026-12-21: "this
//! should work via IP"), on a hub whose parts also have names of their own, none proven yet:
//! nothing is sent away from the address, and the page on it names the address.

use axum::http::{StatusCode, header};

use super::{IP, at, get, hub, location, operator, read};

#[tokio::test]
async fn the_address_loads_the_site_the_app_sign_in_and_cloud_admin() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let on = format!("{IP}:{port}");
    // The site at `/`.
    let site = get(&hub, &on, "/").await;
    assert_eq!(site.status(), StatusCode::OK);
    let docs = get(&hub, &on, "/docs").await;
    assert_eq!(docs.status(), StatusCode::OK);
    // Its content too: a section, an item, the feed and the player's script.
    for path in [
        "/blog",
        "/guides/connect-claude",
        "/feed.xml",
        "/assets/content.js",
    ] {
        assert_eq!(
            get(&hub, &on, path).await.status(),
            StatusCode::OK,
            "{path}"
        );
    }
    // Sign-in at `/auth`, its form posting to the address itself.
    let sign_in = get(&hub, &on, "/auth/login").await;
    assert_eq!(sign_in.status(), StatusCode::OK);
    let policy = sign_in.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .to_string();
    assert!(policy.contains("form-action 'self'"), "{policy}");
    // The app at `/app`: a step on the address itself while signed out.
    let app = get(&hub, &on, "/app").await;
    assert!(
        app.status() == StatusCode::OK
            || (app.status() == StatusCode::SEE_OTHER && location(&app).starts_with('/')),
        "{} {:?}",
        app.status(),
        app.headers().get(header::LOCATION)
    );
    // Cloud Admin at `/ops`: its first page, on the address.
    let ops = get(&hub, &on, "/ops").await;
    assert_eq!(ops.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&ops), "/cloud");
    let cloud = get(&hub, &on, "/cloud").await;
    assert_eq!(cloud.status(), StatusCode::OK);
    // The AI address at `/mcp`: it asks for a token, here, and names the address's metadata.
    let mcp = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .header(header::HOST, &on)
        .json(&serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
        .send()
        .await
        .unwrap();
    assert_eq!(mcp.status(), StatusCode::UNAUTHORIZED);
    let challenge = mcp.headers()[header::WWW_AUTHENTICATE].to_str().unwrap();
    assert!(
        challenge.contains(&format!(
            "{}/.well-known/oauth-protected-resource",
            at(IP, &port)
        )),
        "{challenge}"
    );
}

/// An operator signs in on the address with a password and works in Cloud Admin there: the page
/// says passkeys need a name, the panel's API answers, and a change from its page is taken.
#[tokio::test]
async fn an_operator_signs_in_on_the_address_and_runs_cloud_admin_there() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let on = format!("{IP}:{port}");
    let origin = at(IP, &port);
    let (_, cookie) = operator(&hub, &on, &origin).await;
    let (status, console) = read(&hub, &on, &cookie, "/api/v1/tenancy/console").await;
    assert_eq!(status, 200, "{console}");
    let (status, names) = read(&hub, &on, &cookie, "/api/v1/hosts").await;
    assert_eq!(status, 200, "{names}");
    let here: Vec<&str> = names["names"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|name| name["here"] == true)
        .map(|name| name["name"].as_str().unwrap())
        .collect();
    // The address is the hub's own without being listed; it is where this page is open.
    assert!(here.is_empty() || here == [IP], "{names}");
    let parts = names["parts"].as_array().unwrap();
    let ops = parts.iter().find(|part| part["part"] == "ops").unwrap();
    assert_eq!(ops["name"], "ops.example.localhost", "{names}");
    assert_eq!(ops["proven"], false, "{names}");
    assert_eq!(ops["url"], origin.as_str(), "{names}");
}
