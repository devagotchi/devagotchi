//! Vaultix as a connection's secret source (X5): the reference's form on its own, and end to
//! end against a stand-in Vaultix that answers as Vaultix's source declares (universal-auth
//! login, `GET /api/v4/secrets/:name`) and a stand-in service. The owner sets the Vaultix on
//! `/admin` (a sign-in is checked first, the client secret sealed), connects Resend with a
//! reference, and an app's call reads the secret at that moment; nothing keeps it, and no
//! answer, audit line or stored row holds it or the client secret. Another account cannot read
//! through the hub's identity; each failure says which part failed. No real Vaultix is called.

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use serde_json::{Value, json};

use super::{Reference, valid_url};
use crate::commercial::tenancy::tests::tenants::Hosted;
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};
use crate::connections::http::CONNECTIONS_ADD;
use crate::connections::tests::{GOOD, screen_list, screen_post, stand_in};

#[test]
fn a_reference_names_a_project_an_environment_a_path_and_a_secret() {
    let deep = Reference::parse("vaultix://p1/prod/apps/lovable#RESEND_API_KEY").unwrap();
    assert_eq!(
        (
            deep.project.as_str(),
            deep.environment.as_str(),
            deep.path.as_str(),
            deep.name.as_str()
        ),
        ("p1", "prod", "/apps/lovable", "RESEND_API_KEY")
    );
    assert_eq!(
        deep.to_string(),
        "vaultix://p1/prod/apps/lovable#RESEND_API_KEY"
    );
    let top = Reference::parse("vaultix://p1/dev#KEY").unwrap();
    assert_eq!(top.path, "/");
    assert_eq!(top.to_string(), "vaultix://p1/dev#KEY");
    for bad in [
        "https://p1/prod#KEY",
        "vaultix://p1/prod",
        "vaultix://p1#KEY",
        "vaultix://p1/prod/../x#KEY",
        "vaultix://p1/prod/a b#KEY",
        "vaultix://p1/prod#",
        "vaultix://p1//x#KEY",
        "vaultix://p1/prod#KEY?x=1",
    ] {
        // One refusal for every bad reference: it says the form, and never echoes what it got.
        assert_eq!(
            Reference::parse(bad).unwrap_err(),
            Reference::parse("x").unwrap_err(),
            "{bad}"
        );
    }
    assert!(Reference::parse(&format!("vaultix://p1/prod#{}", "K".repeat(600))).is_err());
}

#[test]
fn the_hub_signs_in_to_vaultix_over_https_or_this_machines_loopback_only() {
    for good in [
        "https://vaultix.example.com/",
        "https://vaultix.example.com:8443/",
        "http://127.0.0.1:8080/",
        "http://localhost:8080/",
    ] {
        assert!(valid_url(good).is_ok(), "{good}");
    }
    for bad in [
        "http://vaultix.example.com/",
        "https://user:pass@vaultix.example.com/",
        "https://vaultix.example.com/api/",
        "https://vaultix.example.com/?x=1",
        "ftp://vaultix.example.com/",
        "vaultix.example.com",
    ] {
        assert!(valid_url(bad).is_err(), "{bad}");
    }
}

const CLIENT_ID: &str = "machine-identity-1";
const CLIENT_SECRET: &str = "vx_client_secret_98765";
const ACCESS_TOKEN: &str = "vx_access_token_abcdef";
const REFERENCE: &str = "vaultix://p1/prod/apps#RESEND_API_KEY";

/// The stand-in Vaultix: the client secret it takes (changed to make a sign-in fail), and
/// every request it was sent, as method and path.
#[derive(Clone)]
struct Vaultix {
    secret: Arc<Mutex<String>>,
    seen: Arc<Mutex<Vec<String>>>,
}

async fn login(
    State(vaultix): State<Vaultix>,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    vaultix.seen.lock().unwrap().push("POST login".into());
    let wanted = vaultix.secret.lock().unwrap().clone();
    if body["clientId"] != CLIENT_ID || body["clientSecret"] != wanted.as_str() {
        // As a careless server might, it quotes what it was sent.
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": format!("invalid client secret {}", body["clientSecret"]) })),
        );
    }
    (
        StatusCode::OK,
        Json(json!({ "accessToken": ACCESS_TOKEN, "expiresIn": 7200,
                     "accessTokenMaxTTL": 7200, "tokenType": "Bearer" })),
    )
}

async fn secret(
    State(vaultix): State<Vaultix>,
    Path(name): Path<String>,
    Query(query): Query<std::collections::BTreeMap<String, String>>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    vaultix.seen.lock().unwrap().push(format!("GET {name}"));
    if headers.get("authorization").and_then(|v| v.to_str().ok())
        != Some(&format!("Bearer {ACCESS_TOKEN}"))
    {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "message": "no" })));
    }
    let place = (
        query.get("projectId").map(String::as_str),
        query.get("environment").map(String::as_str),
        query.get("secretPath").map(String::as_str),
    );
    if name != "RESEND_API_KEY" || place != (Some("p1"), Some("prod"), Some("/apps")) {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "message": format!("Secret with name '{name}' not found") })),
        );
    }
    (
        StatusCode::OK,
        Json(
            json!({ "secret": { "id": "s1", "secretKey": name, "secretValue": GOOD,
                                 "secretValueHidden": false, "secretPath": "/apps" } }),
        ),
    )
}

async fn vaultix_stand_in() -> (String, Vaultix) {
    let vaultix = Vaultix {
        secret: Arc::new(Mutex::new(CLIENT_SECRET.into())),
        seen: Arc::default(),
    };
    let app = Router::new()
        .route("/api/v1/auth/universal-auth/login", post(login))
        .route("/api/v4/secrets/{name}", get(secret))
        .with_state(vaultix.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, vaultix)
}

async fn admin(hub: &Hosted, cookie: &str, url: &str, secret: &str) -> u16 {
    let fields = [
        ("url", url),
        ("client_id", CLIENT_ID),
        ("client_secret", secret),
        ("enabled", "on"),
    ];
    hub.form("/admin/vaultix", Some(cookie), &fields)
        .await
        .status()
        .as_u16()
}

/// A refusal's code, held to the add endpoint's declared refusals; the secrets never in it.
async fn code(response: reqwest::Response) -> (u16, String) {
    let status = response.status().as_u16();
    let text = response.text().await.unwrap();
    for secret in [GOOD, CLIENT_SECRET, ACCESS_TOKEN] {
        assert!(!text.contains(secret), "{text}");
    }
    let body: Value = serde_json::from_str(&text).unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(CONNECTIONS_ADD.refusals.contains(&code.as_str()), "{body}");
    (status, code)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_connection_reads_its_secret_from_vaultix_at_each_call_and_keeps_none() {
    let store = or_skip!(crate::engine::store::testing::empty_postgres());
    let hub = or_skip!(hub_on(Some(&store), None));
    let owner = operator_cookie(&hub).await;
    let (service, seen) = stand_in().await;
    let connections = hub.hub.connections.clone().expect("connections");
    connections.send_everything_to(&service);
    let (vaultix_url, vaultix) = vaultix_stand_in().await;
    let by_reference = json!({ "service": "resend", "reference": REFERENCE });

    // No Vaultix yet: the screen offers none, and a reference is refused, saying where to set one.
    let (status, page) = Hosted::text(hub.get("/admin", Some(&owner)).await).await;
    assert_eq!(status, 200);
    assert!(page.contains("id=\"vaultix\""), "{page}");
    let list: Value = screen_list(&hub, &owner).await.json().await.unwrap();
    assert_eq!(list["vaultix"], false);
    let none = screen_post(&hub, &owner, CONNECTIONS_ADD.path, by_reference.clone()).await;
    assert_eq!(code(none).await, (409, "vaultix_not_set".into()));

    // /admin: a client secret Vaultix refuses is not kept; the right one is, sealed.
    assert_eq!(
        admin(&hub, &owner, &vaultix_url, "vx_wrong_secret").await,
        400
    );
    assert!(hub.accounts.stored_vaultix().await.unwrap().is_none());
    assert_eq!(admin(&hub, &owner, &vaultix_url, CLIENT_SECRET).await, 303);
    let saved = hub.accounts.hub_settings().await.unwrap();
    assert_eq!(saved["vaultix.client_id"], CLIENT_ID);
    assert!(saved.values().all(|value| !value.contains(CLIENT_SECRET)));
    let list: Value = screen_list(&hub, &owner).await.json().await.unwrap();
    assert_eq!(list["vaultix"], true);

    // Connected by reference: the secret is read to check it against the service, and kept
    // nowhere: no sealed key, no last four, only the reference.
    let added = screen_post(&hub, &owner, CONNECTIONS_ADD.path, by_reference.clone()).await;
    assert_eq!(added.status(), 200);
    let added: Value = added.json().await.unwrap();
    let row = &added["list"]["connections"][0];
    assert_eq!(
        (row["reference"].as_str(), row["hint"].as_str()),
        (Some(REFERENCE), Some(""))
    );
    assert!(!added.to_string().contains(GOOD));
    let home = hub.accounts.home_tenant().await.unwrap();
    let stored = hub.accounts.connections(&home).await.unwrap();
    assert_eq!(stored[0].secret_ref.as_deref(), Some(REFERENCE));
    assert_eq!(
        (stored[0].sealed_key.as_str(), stored[0].hint.as_str()),
        ("", "")
    );
    assert_eq!(
        seen.0.lock().unwrap().last().unwrap().2,
        format!("Bearer {GOOD}"),
        "the service was checked with the secret Vaultix holds"
    );

    // Refused, and nothing kept: a reference that is not one, a secret Vaultix does not have.
    for (reference, expected) in [
        ("vaultix://p1/prod", "invalid_reference"),
        ("vaultix://p1/prod/apps#NOT_THERE", "vaultix_secret_missing"),
    ] {
        let body = json!({ "service": "resend", "name": "other", "reference": reference });
        let refused = screen_post(&hub, &owner, CONNECTIONS_ADD.path, body).await;
        assert_eq!(code(refused).await.1, expected, "{reference}");
    }

    // An app's call reads the secret at that moment: Vaultix is asked again, and the service
    // gets the secret; the answer has it redacted.
    let made = hub
        .form(
            "/app/keys",
            Some(&owner),
            &[("name", "app"), ("hours", "24"), ("connection", "resend")],
        )
        .await;
    let html = made.text().await.unwrap();
    let start = html.find("dgk_").expect("the key is on the page");
    let key: String = html[start..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        .collect();
    let call = |body: Value| {
        hub.http
            .post(format!("{}/api/v1/connections/call", hub.url))
            .bearer_auth(&key)
            .json(&body)
            .send()
    };
    let asked = vaultix.seen.lock().unwrap().len();
    let sent = json!({ "connection": "resend", "method": "GET", "path": "/domains" });
    let called = call(sent.clone()).await.unwrap();
    assert_eq!(called.status(), 200);
    let text = called.text().await.unwrap();
    assert!(!text.contains(GOOD), "{text}");
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap()["body"]["auth"],
        "Bearer [redacted]"
    );
    assert_eq!(
        vaultix.seen.lock().unwrap()[asked..].to_vec(),
        vec!["POST login".to_string(), "GET RESEND_API_KEY".to_string()]
    );

    // Vaultix stops taking the hub's identity: the call says the sign-in failed, nothing more.
    *vaultix.secret.lock().unwrap() = "vx_rotated_secret".into();
    let failed = call(sent).await.unwrap();
    assert_eq!(failed.status(), 502);
    let text = failed.text().await.unwrap();
    let body: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(body["error"]["code"], "vaultix_sign_in", "{body}");
    assert!(
        body["error"]["next"]
            .as_str()
            .unwrap()
            .starts_with("/admin")
    );
    for secret in [GOOD, CLIENT_SECRET, ACCESS_TOKEN] {
        assert!(!text.contains(secret), "{text}");
    }

    // Another account never reads through the hub's identity.
    let stranger = hub.first_connect("Claude").await;
    let theirs: Value = screen_list(&hub, &stranger.cookie)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(theirs["vaultix"], false);
    let refused = screen_post(&hub, &stranger.cookie, CONNECTIONS_ADD.path, by_reference).await;
    assert_eq!(code(refused).await, (403, "vaultix_not_offered".into()));

    // No audit line holds a secret.
    for line in hub.hub.audit.after(0, 1000).await.unwrap() {
        for secret in [GOOD, CLIENT_SECRET, ACCESS_TOKEN] {
            assert!(
                !line.operation_id.contains(secret) && !line.broker.contains(secret),
                "{line:?}"
            );
        }
    }
}
