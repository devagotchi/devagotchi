//! The product on hosts of its own (`config/hosts/mod.rs`, `web/hosts/mod.rs`), over HTTP on the test
//! Postgres: each host answers its own paths and sends the rest on, the card and the OAuth
//! metadata name each host, and an AI app connects through sign-in's host to the MCP host with
//! a session that is the app's too.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use crate::identity::accounts::oauth::s256;
use crate::tenancy::tests::hosted::{Hosted, hosted_with, query_param, set_cookie};

mod ops;

/// A hosted hub whose app is `app.example.localhost`, with the site, sign-in, MCP and the API
/// on their own hosts; requests reach it on loopback and name their host.
async fn hub() -> Option<(Hosted, String)> {
    let mut port = String::new();
    let hub = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        json!({
            "public_url": format!("http://app.example.localhost:{port}"),
            "hosts": {
                "site": "example.localhost",
                "auth": "auth.example.localhost",
                "mcp": "mcp.example.localhost",
                "api": "api.example.localhost"
            }
        })
    })
    .await?;
    Some((hub, port))
}

/// `host`'s address as a browser writes it.
fn at(host: &str, port: &str) -> String {
    format!("http://{host}:{port}")
}

async fn get(hub: &Hosted, host: &str, path: &str) -> reqwest::Response {
    hub.http
        .get(format!("{}{path}", hub.url))
        .header(header::HOST, host)
        .send()
        .await
        .unwrap()
}

fn location(response: &reqwest::Response) -> String {
    response.headers()[header::LOCATION]
        .to_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn each_host_answers_its_own_paths_and_sends_the_rest_on() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    let site = at("example.localhost", &port);
    let app = at("app.example.localhost", &port);
    let auth = at("auth.example.localhost", &port);
    let mcp = at("mcp.example.localhost", &port);
    let api = at("api.example.localhost", &port);

    for (on, path, to) in [
        ("app.example.localhost", "/docs", format!("{site}/docs")),
        ("auth.example.localhost", "/home", format!("{app}/home")),
        (
            "app.example.localhost",
            "/auth/login?return_to=/home",
            format!("{auth}/auth/login?return_to=/home"),
        ),
        (
            "example.localhost",
            "/.well-known/oauth-authorization-server",
            format!("{auth}/.well-known/oauth-authorization-server"),
        ),
        (
            "app.example.localhost",
            "/.well-known/oauth-protected-resource/mcp",
            format!("{mcp}/.well-known/oauth-protected-resource/mcp"),
        ),
        (
            "example.localhost",
            "/api/v1/identity/session",
            format!("{api}/api/v1/identity/session"),
        ),
        ("api.example.localhost", "/home", format!("{app}/home")),
        ("mcp.example.localhost", "/", format!("{site}/")),
        ("www.example.localhost", "/", format!("{site}/")),
        ("www.example.localhost", "/docs", format!("{site}/docs")),
    ] {
        let answer = get(&hub, &host(on), path).await;
        assert_eq!(
            answer.status(),
            StatusCode::PERMANENT_REDIRECT,
            "{on}{path}"
        );
        assert_eq!(location(&answer), to, "{on}{path}");
    }
    // A POST keeps its method and body through a 308: a client posting to the app's /mcp is
    // sent to the MCP host's.
    let answer = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .header(header::HOST, host("app.example.localhost"))
        .json(&json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(location(&answer), format!("{mcp}/mcp"));

    // Each host's own paths, and the shared ones on every host.
    for (on, path) in [
        ("example.localhost", "/docs"),
        ("example.localhost", "/"),
        ("app.example.localhost", "/"),
        (
            "auth.example.localhost",
            "/.well-known/oauth-authorization-server",
        ),
        (
            "mcp.example.localhost",
            "/.well-known/oauth-protected-resource/mcp",
        ),
        ("app.example.localhost", "/api/v1/identity/session"),
        ("auth.example.localhost", "/api/v1/identity/session"),
        ("api.example.localhost", "/api/v1/identity/session"),
        ("mcp.example.localhost", "/healthz"),
        ("example.localhost", "/.well-known/devagotchi.json"),
        ("auth.example.localhost", "/_app/immutable/entry/start.js"),
    ] {
        let answer = get(&hub, &host(on), path).await;
        assert_ne!(
            answer.status(),
            StatusCode::PERMANENT_REDIRECT,
            "{on}{path} answers here"
        );
        assert!(!answer.status().is_server_error(), "{on}{path}");
    }
    // The hub's listen address and loopback are not product names: nothing is sent on.
    assert_eq!(
        get(&hub, &format!("127.0.0.1:{port}"), "/docs")
            .await
            .status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn the_card_and_the_oauth_metadata_name_each_host() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    let site = at("example.localhost", &port);
    let app = at("app.example.localhost", &port);
    let auth = at("auth.example.localhost", &port);
    let mcp = at("mcp.example.localhost", &port);
    let api = at("api.example.localhost", &port);

    let card: Value = get(
        &hub,
        &host("example.localhost"),
        "/.well-known/devagotchi.json",
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(card["site"], site.as_str(), "{card}");
    assert_eq!(card["url"], app.as_str(), "{card}");
    assert_eq!(card["mcp"], format!("{mcp}/mcp"), "{card}");
    assert_eq!(card["api"], format!("{api}/api"), "{card}");
    assert_eq!(card["sign_in"], format!("{auth}/auth/login"), "{card}");

    let metadata: Value = get(
        &hub,
        &host("auth.example.localhost"),
        "/.well-known/oauth-authorization-server",
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(metadata["issuer"], auth.as_str(), "{metadata}");
    for endpoint in [
        "authorization_endpoint",
        "token_endpoint",
        "registration_endpoint",
        "device_authorization_endpoint",
    ] {
        assert!(
            metadata[endpoint]
                .as_str()
                .unwrap()
                .starts_with(&format!("{auth}/oauth/")),
            "{endpoint}: {metadata}"
        );
    }

    let resource: Value = get(
        &hub,
        &host("mcp.example.localhost"),
        "/.well-known/oauth-protected-resource/mcp",
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(resource["resource"], format!("{mcp}/mcp"), "{resource}");
    assert_eq!(
        resource["authorization_servers"],
        json!([auth]),
        "{resource}"
    );
    assert_eq!(
        resource["resource_documentation"],
        format!("{site}/docs"),
        "{resource}"
    );

    // An MCP client with no token is told where the MCP host's metadata is.
    let refused = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .header(header::HOST, host("mcp.example.localhost"))
        .json(&json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    let challenge = refused.headers()[header::WWW_AUTHENTICATE]
        .to_str()
        .unwrap();
    assert!(
        challenge.contains(&format!(
            "resource_metadata=\"{mcp}/.well-known/oauth-protected-resource\""
        )),
        "{challenge}"
    );
}

/// Someone new connects an AI app the way Claude does on the hosted product: it registers and
/// asks for consent on sign-in's host, Connect opens an account whose session is the site's
/// domain's (so the app's too), and its token works on the MCP host alone.
#[tokio::test]
async fn an_ai_app_connects_through_sign_in_to_the_mcp_host() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    let auth = at("auth.example.localhost", &port);
    let mcp = at("mcp.example.localhost", &port);
    let on_auth = |request: reqwest::RequestBuilder| {
        request
            .header(header::HOST, host("auth.example.localhost"))
            .header(header::ORIGIN, auth.as_str())
    };

    let redirect = "http://127.0.0.1:9/callback";
    let registered: Value = on_auth(hub.http.post(format!("{}/oauth/register", hub.url)))
        .json(&json!({ "client_name": "Claude", "redirect_uris": [redirect] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let client = registered["client_id"].as_str().unwrap().to_string();
    let verifier = "v".repeat(64);
    let challenge = s256(&verifier);
    let resource = format!("{mcp}/mcp");
    let answer = on_auth(hub.http.post(format!("{}/oauth/authorize", hub.url)))
        .form(&crate::identity::web::consent::approval_form(&[
            ("client_id", client.as_str()),
            ("redirect_uri", redirect),
            ("code_challenge", challenge.as_str()),
            ("resource", resource.as_str()),
            ("scope", "mcp offline_access"),
            ("state", "s1"),
            ("decision", "approve"),
        ]))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 303);
    // The session is for the site's domain, so the browser carries it to the app's host.
    let cookie_header = answer
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with("dg_session="))
        .expect("a session")
        .to_string();
    assert!(
        cookie_header.contains("; Domain=example.localhost"),
        "{cookie_header}"
    );
    let cookie = set_cookie(&answer, "dg_session").unwrap();
    let location = location(&answer);
    assert!(location.starts_with(redirect), "{location}");
    assert_eq!(
        query_param(&location, "iss").as_deref(),
        Some(auth.as_str())
    );
    let code = query_param(&location, "code").expect("a code");

    let tokens: Value = on_auth(hub.http.post(format!("{}/oauth/token", hub.url)))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect),
            ("client_id", client.as_str()),
            ("code_verifier", verifier.as_str()),
            ("resource", resource.as_str()),
        ])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = tokens["access_token"]
        .as_str()
        .expect("a token")
        .to_string();

    let initialize = |on: String| {
        hub.http
            .post(format!("{}/mcp", hub.url))
            .header(header::HOST, on)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::ACCEPT, "application/json, text/event-stream")
            .json(
                &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "test", "version": "1"}}}),
            )
            .send()
    };
    assert_eq!(
        initialize(host("mcp.example.localhost"))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    // The same session is signed in on the app's host.
    let session: Value = hub
        .http
        .get(format!("{}/api/v1/identity/session", hub.url))
        .header(header::HOST, host("app.example.localhost"))
        .header(header::COOKIE, &cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(session["signed_in"], true, "{session}");
}

/// The landing page is the site's (commercial-launch 1.4): a visitor on the app's host is sent
/// there, and a person signed in on the site goes to their own place on the app's host.
#[tokio::test]
async fn the_landing_page_is_the_sites_and_a_person_signed_in_goes_to_the_app() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    let site = at("example.localhost", &port);
    let app = at("app.example.localhost", &port);

    // A visitor on the app's host is sent to the site, which has the landing page.
    let visitor = get(&hub, &host("app.example.localhost"), "/").await;
    assert_eq!(visitor.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&visitor), format!("{site}/"));
    let landing = get(&hub, &host("example.localhost"), "/").await;
    assert_eq!(landing.status(), StatusCode::OK);

    // A customer signed in goes from the site to their Home on the app's host.
    let account = hub
        .accounts
        .sign_up_password("customer@example.com", "a long enough password")
        .await
        .unwrap();
    let cookie = format!(
        "dg_session={}",
        hub.accounts.open_session(&account.id, None).await.unwrap()
    );
    let signed_in = |on: &str| {
        hub.http
            .get(format!("{}/", hub.url))
            .header(header::HOST, host(on))
            .header(header::COOKIE, &cookie)
            .send()
    };
    let from_site = signed_in("example.localhost").await.unwrap();
    assert_eq!(from_site.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&from_site), format!("{app}/home"));
    let on_app = signed_in("app.example.localhost").await.unwrap();
    assert_eq!(on_app.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&on_app), "/home");
}

/// A form on sign-in's host may lead on to the site and the app (a browser holds a form's
/// redirects to `form-action`): signing up ends on the app, the site's `/` on the way.
#[tokio::test]
async fn sign_ins_forms_may_lead_on_to_the_site_and_the_app_and_nowhere_else() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let page = get(
        &hub,
        &format!("auth.example.localhost:{port}"),
        "/auth/login?tab=up",
    )
    .await;
    let policy = page.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .to_string();
    let form_action = policy
        .split(';')
        .map(str::trim)
        .find(|directive| directive.starts_with("form-action"))
        .unwrap();
    assert_eq!(
        form_action,
        format!(
            "form-action 'self' {} {} {}",
            at("example.localhost", &port),
            at("app.example.localhost", &port),
            at("auth.example.localhost", &port)
        )
    );
}

/// The sign-in form on sign-in's host posts to it from its own page, whether or not the browser
/// sends `Sec-Fetch-Site`: its origin is one of the hub's. Another site's form is refused.
#[tokio::test]
async fn sign_ins_own_page_posts_its_forms_and_another_sites_cannot() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let post = |origin: String| {
        hub.http
            .post(format!("{}/auth/password", hub.url))
            .header(header::HOST, format!("auth.example.localhost:{port}"))
            .header(header::ORIGIN, origin)
            .form(&[
                ("email", "nobody@example.com"),
                ("password", "not-the-password"),
                ("return_to", "/home"),
            ])
            .send()
    };
    let own = post(at("auth.example.localhost", &port)).await.unwrap();
    let (status, page) = Hosted::text(own).await;
    assert_ne!(status, 403, "{page}");
    assert!(!page.contains("Not from this hub"), "{page}");
    let foreign = post("http://evil.example".to_string()).await.unwrap();
    assert_eq!(foreign.status(), StatusCode::FORBIDDEN);
}
