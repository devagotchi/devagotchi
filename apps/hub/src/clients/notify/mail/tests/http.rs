//! Settings › Email over HTTP, as Cloud Admin's page calls it, on the test Postgres: the install's
//! own server shown as the way mail goes until a provider is chosen; a custom server proven before
//! it is kept, then sending and every send logged with its recipient masked; an API sender
//! checked by its vendor and mail going through it; a secret left empty keeping the one in use;
//! no secret in any answer; and who may see and change it.

use serde_json::{Value, json};

use super::stand_in::smtp::{self, Refusals, Security, Stub};
use super::stand_in::{StandIn, postmark};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

pub(super) struct World {
    pub(super) hub: Hosted,
    pub(super) port: String,
    /// The install's own mail server (`auth.email`).
    pub(super) install: Stub,
}

/// A hosted hub run by `github:42`, its panel on `ops.example.localhost`, whose install named a
/// mail server (the stand-in, plain on loopback) sending as `Hub <hub@example.com>`.
pub(super) async fn world() -> Option<World> {
    let install = smtp::started("", Security::Plain, Refusals::default()).await;
    let seed = format!("smtp://127.0.0.1:{}?tls=none", install.port);
    let mut port = String::new();
    let hub = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        json!({
            "operators": ["github:42"],
            "public_url": format!("http://app.example.localhost:{port}"),
            "hosts": { "site": "example.localhost", "auth": "auth.example.localhost",
                "mcp": "mcp.example.localhost", "api": "api.example.localhost",
                "ops": "ops.example.localhost" },
            "auth": { "email": { "smtp_url": seed, "from": "Hub <hub@example.com>" } }
        })
    })
    .await?;
    Some(World { hub, port, install })
}

impl World {
    pub(super) fn mail(&self) -> &crate::clients::notify::mail::service::Mail {
        self.hub.passkeys.as_ref().unwrap().mail()
    }

    pub(super) async fn get(&self, path: &str, cookie: &str) -> (u16, Value) {
        let response = self
            .hub
            .http
            .get(format!("{}{path}", self.hub.url))
            .header("sec-fetch-site", "same-origin")
            .header(reqwest::header::COOKIE, cookie)
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or(Value::Null))
    }

    /// A change from the panel's own page, on its own name (ADR 0011).
    pub(super) async fn post(&self, path: &str, cookie: &str, body: Value) -> (u16, Value) {
        let response = self
            .hub
            .http
            .post(format!("{}{path}", self.hub.url))
            .header(
                reqwest::header::HOST,
                format!("ops.example.localhost:{}", self.port),
            )
            .header(
                reqwest::header::ORIGIN,
                format!("http://ops.example.localhost:{}", self.port),
            )
            .header(reqwest::header::COOKIE, cookie)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or(Value::Null))
    }
}

/// `email`'s account holding the built-in role `role`, signed in.
pub(super) async fn holding(hub: &Hosted, email: &str, role: &str) -> String {
    let accounts = &hub.accounts;
    let account = accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    accounts
        .authz()
        .grant(&account.id, role, "server", None)
        .await
        .unwrap();
    format!(
        "dg_session={}; dg_staff={}",
        accounts.open_session(&account.id, None).await.unwrap(),
        accounts.open_staff_session(&account.id).await.unwrap()
    )
}

fn custom(stub: &Stub, password: &str) -> Value {
    json!({
        "provider": "smtp",
        "credentials": { "host": "127.0.0.1", "port": stub.port.to_string(), "security": "none",
                         "username": "relay-user", "password": password },
        "from": "Service <service@example.com>"
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_install_s_server_is_shown_until_a_custom_one_is_proven_kept_and_sending() {
    let world = or_skip!(world());
    let owner = crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;

    // The install's server, its sender, and the whole email catalog with its links.
    let (status, answer) = world.get("/api/v1/notify/mail", &owner).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["in_use"]["source"], "install", "{answer}");
    assert_eq!(answer["from"], "Hub <hub@example.com>");
    assert_eq!(answer["can_change"], true);
    let providers = answer["providers"].as_array().unwrap();
    assert_eq!(providers.len(), 18, "{answer}");
    assert!(
        providers
            .iter()
            .all(|p| p["links"]["create"]["url"].is_string())
    );

    // A server that refuses the login: refused, and nothing kept.
    let refusing = smtp::started(
        "",
        Security::Plain,
        Refusals {
            password: Some("the-right-one".into()),
            ..Refusals::default()
        },
    )
    .await;
    let (status, refused) = world
        .post(
            "/api/v1/notify/mail",
            &owner,
            custom(&refusing, "the-wrong-one"),
        )
        .await;
    assert_eq!(status, 400, "{refused}");
    assert_eq!(refused["error"]["code"], "mail_refused", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("refused the login")
    );
    assert!(!refused.to_string().contains("the-wrong-one"), "{refused}");
    let accounts = world
        .hub
        .hub
        .providers
        .as_ref()
        .unwrap()
        .list()
        .await
        .unwrap();
    assert!(accounts.is_empty(), "nothing kept: {accounts:?}");

    // The right login: proven, kept sealed, put in use, sending as the address given.
    let (status, saved) = world
        .post(
            "/api/v1/notify/mail",
            &owner,
            custom(&refusing, "the-right-one"),
        )
        .await;
    assert_eq!(status, 200, "{saved}");
    let answer = &saved["answer"];
    assert_eq!(answer["in_use"]["source"], "provider", "{saved}");
    assert_eq!(answer["in_use"]["provider"], "smtp");
    assert_eq!(answer["from"], "Service <service@example.com>");
    assert!(
        !saved.to_string().contains("the-right-one"),
        "no secret answered: {saved}"
    );
    assert_eq!(answer["in_use"]["secrets"][0]["credential"], "password");

    // A test to an address typed there: it arrives, and the log keeps it masked.
    let (status, tested) = world
        .post(
            "/api/v1/notify/mail/test",
            &owner,
            json!({ "to": "ops@example.org" }),
        )
        .await;
    assert_eq!(status, 200, "{tested}");
    assert_eq!(tested["ok"], true, "{tested}");
    let received = refusing.received.lock().unwrap().clone();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].to, "ops@example.org");
    assert_eq!(received[0].from, "service@example.com");
    assert!(
        received[0].data.contains("test email"),
        "{}",
        received[0].data
    );
    assert!(
        world.install.received.lock().unwrap().is_empty(),
        "not the install's"
    );
    let (_, answer) = world.get("/api/v1/notify/mail", &owner).await;
    assert_eq!(answer["sends"][0]["to"], "o…@example.org", "{answer}");
    assert_eq!(answer["sends"][0]["purpose"], "test");
    assert_eq!(answer["sends"][0]["ok"], true);
    assert_eq!(answer["sent_today"], 1);
    assert!(!answer.to_string().contains("ops@example.org"), "{answer}");

    // Saved again with the password left empty: the one in use is kept, and the old account goes.
    let mut again = custom(&refusing, "");
    again["from"] = json!("service@example.com");
    let (status, saved) = world.post("/api/v1/notify/mail", &owner, again).await;
    assert_eq!(status, 200, "{saved}");
    let accounts = world
        .hub
        .hub
        .providers
        .as_ref()
        .unwrap()
        .list()
        .await
        .unwrap();
    assert_eq!(
        accounts.len(),
        1,
        "the new account replaced the old: {accounts:?}"
    );

    // A failed test is said as what it is, and logged.
    let (_, tested) = world
        .post(
            "/api/v1/notify/mail/test",
            &owner,
            json!({ "to": "not an address" }),
        )
        .await;
    assert_eq!(tested["error"]["code"], "invalid_request", "{tested}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_api_sender_is_checked_by_its_vendor_and_mail_then_goes_through_it() {
    let world = or_skip!(world());
    let owner = crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;
    let vendor = StandIn::start(&postmark::KIT).await;
    world
        .hub
        .hub
        .providers
        .as_ref()
        .unwrap()
        .send_checks_to(&vendor.url);
    world.mail().send_api_to(&vendor.url);
    let save = |token: &str| {
        json!({ "provider": "postmark", "credentials": { "server_token": token },
                "from": "Hub <hub@example.com>" })
    };
    let (status, refused) = world
        .post("/api/v1/notify/mail", &owner, save("wrong-token"))
        .await;
    assert_eq!(status, 502, "{refused}");
    assert_eq!(refused["error"]["code"], "credentials_refused", "{refused}");
    let (status, saved) = world
        .post("/api/v1/notify/mail", &owner, save(postmark::KIT.key))
        .await;
    assert_eq!(status, 200, "{saved}");
    assert_eq!(saved["answer"]["in_use"]["provider"], "postmark", "{saved}");
    assert!(
        saved["answer"]["in_use"]["summary"]
            .as_str()
            .unwrap()
            .contains("Email API")
    );
    let (_, tested) = world
        .post(
            "/api/v1/notify/mail/test",
            &owner,
            json!({ "to": "ada@example.com" }),
        )
        .await;
    assert_eq!(tested["ok"], true, "{tested}");
    assert!(
        vendor.calls().iter().any(|call| call.path == "/email"),
        "sent through Postmark"
    );
    assert!(world.install.received.lock().unwrap().is_empty());
    // The healthz line names the provider, never a key or an address.
    let (_, health) = Hosted::text(world.hub.get("/healthz", None).await).await;
    let health: Value = serde_json::from_str(&health).unwrap();
    assert_eq!(health["mail"]["provider"], "postmark", "{health}");
    assert!(!health.to_string().contains(postmark::KIT.key));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn staff_see_it_with_service_read_and_change_it_with_settings_manage() {
    let world = or_skip!(world());
    let support = holding(&world.hub, "support@example.com", "support").await;
    let (status, answer) = world.get("/api/v1/notify/mail", &support).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["can_change"], false);
    let stub = smtp::started("", Security::Plain, Refusals::default()).await;
    let (status, refused) = world
        .post("/api/v1/notify/mail", &support, custom(&stub, "p"))
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["error"]["code"], "not_permitted");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("settings:manage")
    );
    let (status, _) = world
        .post(
            "/api/v1/notify/mail/test",
            &support,
            json!({ "to": "a@example.com" }),
        )
        .await;
    assert_eq!(status, 403);
    let operations = holding(&world.hub, "ops@example.com", "operations").await;
    let (status, saved) = world
        .post("/api/v1/notify/mail", &operations, custom(&stub, "p"))
        .await;
    assert_eq!(status, 200, "{saved}");
    // A customer finds nothing; a change from another site changes nothing.
    let customer = world
        .hub
        .accounts
        .sign_up_password("customer@example.com", "a long enough password")
        .await
        .unwrap();
    let customer = format!(
        "dg_session={}",
        world
            .hub
            .accounts
            .open_session(&customer.id, None)
            .await
            .unwrap()
    );
    let (status, _) = world.get("/api/v1/notify/mail", &customer).await;
    assert_eq!(status, 404);
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/notify/mail/test", world.hub.url))
        .header(reqwest::header::ORIGIN, "https://elsewhere.example")
        .header(reqwest::header::COOKIE, &operations)
        .json(&json!({ "to": "a@example.com" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 403);
}
