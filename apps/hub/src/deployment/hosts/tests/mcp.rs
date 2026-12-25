//! The AI address on every name (ADR 0011, and what the plugins need, proven with Claude Code and
//! Codex): `/mcp` and its protected-resource metadata answer on the name a client was given, the
//! server's address included, and are never sent to another name, even once the AI address has a
//! proven name of its own; the metadata names that address; a token minted for it is good there
//! and on no other name.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::{IP, at, get, hub, proven};
use crate::commercial::tenancy::tests::hosted::{Hosted, query_param};
use crate::identity::accounts::oauth::s256;

/// An AI app that connects at `name` (with the port): registers, is approved and trades its code
/// for a token for `resource`, all on that name, as an MCP client does from the address it was
/// given. The access token.
async fn token_on(hub: &Hosted, name: &str, port: &str, resource: &str) -> String {
    let host = format!("{name}:{port}");
    let origin = at(name, port);
    let on = |request: reqwest::RequestBuilder| {
        request
            .header(header::HOST, &host)
            .header(header::ORIGIN, &origin)
    };
    let redirect = "http://127.0.0.1:9/callback";
    let registered: Value = on(hub.http.post(format!("{}/oauth/register", hub.url)))
        .json(&json!({ "client_name": "An AI app", "redirect_uris": [redirect] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let client = registered["client_id"]
        .as_str()
        .expect("a client")
        .to_string();
    let verifier = "v".repeat(64);
    let challenge = s256(&verifier);
    let answer = on(hub.http.post(format!("{}/oauth/authorize", hub.url)))
        .form(&crate::identity::web::consent::approval_form(&[
            ("client_id", client.as_str()),
            ("redirect_uri", redirect),
            ("code_challenge", challenge.as_str()),
            ("resource", resource),
            ("scope", "mcp offline_access"),
            ("state", "s1"),
            ("decision", "approve"),
        ]))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), StatusCode::SEE_OTHER, "approved");
    let location = answer.headers()[header::LOCATION]
        .to_str()
        .unwrap()
        .to_string();
    let code = query_param(&location, "code").expect("a code");
    let tokens: Value = on(hub.http.post(format!("{}/oauth/token", hub.url)))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect),
            ("client_id", client.as_str()),
            ("code_verifier", verifier.as_str()),
            ("resource", resource),
        ])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    tokens["access_token"]
        .as_str()
        .unwrap_or_else(|| panic!("a token: {tokens}"))
        .to_string()
}

/// An MCP initialize with `token`, on `host`: its status.
async fn initialize(hub: &Hosted, host: &str, token: &str) -> StatusCode {
    hub.http
        .post(format!("{}/mcp", hub.url))
        .header(header::HOST, host)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::ACCEPT, "application/json, text/event-stream")
        .json(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}}}),
        )
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn a_token_minted_for_the_address_works_there_and_on_no_other_name() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let resource = format!("{}/mcp", at(IP, &port));
    let token = token_on(&hub, IP, &port, &resource).await;
    assert_eq!(
        initialize(&hub, &format!("{IP}:{port}"), &token).await,
        StatusCode::OK
    );
    for other in [
        "app.example.localhost",
        "mcp.example.localhost",
        "203.0.113.8",
    ] {
        assert_eq!(
            initialize(&hub, &format!("{other}:{port}"), &token).await,
            StatusCode::UNAUTHORIZED,
            "{other}"
        );
    }
}

#[tokio::test]
async fn the_ai_address_answers_where_it_was_given_even_once_its_own_name_is_proven() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    proven(&hub, &["mcp.example.localhost", "auth.example.localhost"]).await;
    let on = format!("{IP}:{port}");
    let here = at(IP, &port);
    // No redirect for the AI address or its metadata, on the address or the app's name.
    for host in [on.clone(), format!("app.example.localhost:{port}")] {
        for path in [
            "/.well-known/oauth-protected-resource",
            "/.well-known/oauth-protected-resource/mcp",
            "/.well-known/oauth-authorization-server",
        ] {
            let answer = get(&hub, &host, path).await;
            assert_eq!(answer.status(), StatusCode::OK, "{host}{path}");
        }
        let mcp = hub
            .http
            .post(format!("{}/mcp", hub.url))
            .header(header::HOST, &host)
            .json(&json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
            .send()
            .await
            .unwrap();
        assert_eq!(mcp.status(), StatusCode::UNAUTHORIZED, "{host}");
    }
    // The metadata names the address it was asked on; its authorization server is sign-in's
    // proven name, which takes a resource at the address and mints a token good there.
    let resource: Value = get(&hub, &on, "/.well-known/oauth-protected-resource/mcp")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(resource["resource"], format!("{here}/mcp"), "{resource}");
    let auth = at("auth.example.localhost", &port);
    assert_eq!(
        resource["authorization_servers"],
        json!([auth]),
        "{resource}"
    );
    let challenge = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .header(header::HOST, &on)
        .json(&json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
        .send()
        .await
        .unwrap();
    let named = challenge.headers()[header::WWW_AUTHENTICATE]
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        named.contains(&format!("{here}/.well-known/oauth-protected-resource")),
        "{named}"
    );
    let token = token_on(
        &hub,
        "auth.example.localhost",
        &port,
        &format!("{here}/mcp"),
    )
    .await;
    assert_eq!(initialize(&hub, &on, &token).await, StatusCode::OK);
    assert_eq!(
        initialize(&hub, &format!("mcp.example.localhost:{port}"), &token).await,
        StatusCode::UNAUTHORIZED
    );
}

/// The site's own name is a name like every other (the plugins' e2e gives Claude Code the site's
/// address): a client there is given that name's resource, with or without `/mcp`, and it is
/// taken and good there.
#[tokio::test]
async fn the_site_s_name_is_a_resource_like_every_other() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let site = at("example.localhost", &port);
    for resource in [format!("{site}/mcp"), site.clone()] {
        let token = token_on(&hub, "example.localhost", &port, &resource).await;
        assert_eq!(
            initialize(&hub, &format!("example.localhost:{port}"), &token).await,
            StatusCode::OK,
            "{resource}"
        );
    }
}

/// This machine's loopback names are one place (the command line signs in at `localhost` and
/// relays at `127.0.0.1`, tests/device_login_browser.py): a token for one is good on the others,
/// in the same port, and still on no other name.
#[tokio::test]
async fn a_token_for_loopback_is_good_on_every_loopback_name_alone() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let token = token_on(
        &hub,
        "localhost",
        &port,
        &format!("http://localhost:{port}/mcp"),
    )
    .await;
    for loopback in ["localhost", "127.0.0.1", "[::1]"] {
        assert_eq!(
            initialize(&hub, &format!("{loopback}:{port}"), &token).await,
            StatusCode::OK,
            "{loopback}"
        );
    }
    for other in ["app.example.localhost", IP] {
        assert_eq!(
            initialize(&hub, &format!("{other}:{port}"), &token).await,
            StatusCode::UNAUTHORIZED,
            "{other}"
        );
    }
}
