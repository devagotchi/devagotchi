//! The passkey tests' world: a hub with its own accounts, served over HTTP, and the browser
//! the tests play (`passkeys.rs`, and every test that signs a person in through it).

use std::sync::Arc;

use axum::http::header;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};

use crate::{
    AppState,
    config::HubConfig,
    identity::accounts::{
        Accounts,
        passkey::{Alg, soft::Authenticator},
    },
    identity::auth::Verifier,
    machines::link::Links,
    mcp::Hub,
    ops::audit::Audit,
};
use crate::{identity::web::passkeys::HubSignIn, web::*};

pub(crate) struct World {
    pub(crate) url: String,
    pub(crate) http: reqwest::Client,
    pub(crate) accounts: Arc<Accounts>,
    pub(crate) config: Arc<HubConfig>,
    pub(crate) audit: Arc<Audit>,
    pub(crate) links: Arc<Links>,
    _dir: tempfile::TempDir,
}

pub(crate) async fn world() -> Option<World> {
    world_owned_by(None).await
}

/// A hub whose config names `owner`, as an existing hub's names its Nomen subject.
pub(crate) async fn world_owned_by(owner: Option<&str>) -> Option<World> {
    world_configured(owner, None, false).await
}

/// A hosted hub nobody has claimed, on an IP address and port as a fresh server is: its
/// operations panel (commercial-launch 1.7).
pub(crate) async fn world_hosted() -> Option<World> {
    world_configured(None, None, true).await
}

/// A hub drawn with the site directory `site` (`site.dir`).
pub(crate) async fn world_with_site(site: &std::path::Path) -> Option<World> {
    world_configured(None, Some(site), false).await
}

async fn world_configured(
    owner: Option<&str>,
    site: Option<&std::path::Path>,
    hosted: bool,
) -> Option<World> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let config = Arc::new(
        HubConfig::parse(
            &{
                let mut value = json!({
                    "listen": "127.0.0.1:1",
                    "public_url": url,
                    "auth": { "mode": "hub" },
                    "brokers": [{ "name": "wi1", "link": true }],
                    "grants": []
                });
                if let Some(owner) = owner {
                    value["owner"] = owner.into();
                }
                if let Some(site) = site {
                    value["site"] = json!({ "dir": site });
                }
                if hosted {
                    value["tenancy"] = json!({ "mode": "multi" });
                }
                value
            }
            .to_string(),
        )
        .unwrap(),
    );
    let accounts = Arc::new(
        Accounts::open(crate::store::testing::postgres().await?.store)
            .await
            .unwrap(),
    );
    let devices = crate::machines::devices::test_registry().await?;
    let audit = crate::ops::audit::test_audit().await?;
    let links = Arc::new(Links::new(config.clone(), devices.clone(), audit.clone()));
    let push = Arc::new(crate::notify::push::Push::open(dir.path(), &url, devices).unwrap());
    let state = AppState {
        verifier: Arc::new(
            Verifier::from_hub_config(&config, accounts.store(), Some(accounts.clone()))
                .await
                .unwrap(),
        ),
        hub: Hub {
            downloads: None,
            // The approval screen is the UI build's (`/oauth/authorize`).
            ui: Some(crate::web::ui_build::tests::fixture()),
            analytics: None,
            workflows: None,
            offers: None,
            connections: None,
            providers: None,
            updates: Default::default(),
            dns: Default::default(),
            domains: Default::default(),
            names: Default::default(),
            routed: Default::default(),
            sessions: Default::default(),
            push: Some(push),
            boards: Arc::new(
                crate::agenticff::mcp::Boards::new(&config, accounts.store().clone()).unwrap(),
            ),
            config: config.clone(),
            audit: audit.clone(),
            links: links.clone(),
        },
        issue_store: Arc::new(crate::agenticff::issue_lifecycle::IssueLifecycleStore::disabled()),
        web: None,
        passkeys: HubSignIn::new(config.clone(), accounts.clone()).map(Arc::new),
    };
    assert!(state.passkeys.is_some());
    // The join routes are merged where the hub serves (`serve`), not in `router`; the
    // machine's device grant (`/join/device`) is one of them.
    let app = router(true, state.hub.config.multi_tenant())
        .layer(axum::middleware::from_fn_with_state(state.clone(), bar))
        .merge(crate::machines::join::routes())
        .with_state(state);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    Some(World {
        url,
        http: reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap(),
        accounts,
        config,
        audit,
        links,
        _dir: dir,
    })
}

/// `name=value` from the response's Set-Cookie for `name`.
pub(crate) fn cookie(response: &reqwest::Response, name: &str) -> Option<String> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with(&format!("{name}=")))
        .map(|v| v.split(';').next().unwrap().to_string())
}

pub(crate) fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

impl World {
    pub(crate) fn phone(&self) -> Authenticator {
        Authenticator::for_site(Alg::Es256, "127.0.0.1", &self.url)
    }

    pub(crate) async fn get(&self, path: &str, cookie: Option<&str>) -> reqwest::Response {
        let mut request = self.http.get(format!("{}{path}", self.url));
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        request.send().await.unwrap()
    }

    /// The app and the account the approval screen shows for `authorize`
    /// (`/oauth/authorize?…`), from the consent JSON the browser holding `cookie` reads.
    pub(crate) async fn consent(&self, authorize: &str, cookie: &str) -> serde_json::Value {
        let asked = authorize.trim_start_matches("/oauth/authorize?");
        let path = format!("/api/v1/identity/consent?{asked}");
        let answer: serde_json::Value = self.get(&path, Some(cookie)).await.json().await.unwrap();
        serde_json::json!([answer["app"], answer["account"]])
    }

    /// A POST as the hub's own page makes it: same origin, JSON.
    pub(crate) async fn post(
        &self,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> reqwest::Response {
        let mut request = self
            .http
            .post(format!("{}{path}", self.url))
            .header(header::ORIGIN, &self.url)
            .json(&body);
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        request.send().await.unwrap()
    }

    /// Ask for a ceremony's options: its challenge, and the cookie that carries it.
    pub(crate) async fn options(&self, path: &str, body: Value) -> (Vec<u8>, String, Value) {
        let response = self.post(path, None, body).await;
        assert_eq!(response.status(), 200, "{path}");
        let jar = cookie(&response, "dg_challenge").expect("the challenge cookie");
        let options: Value = response.json().await.unwrap();
        let challenge = URL_SAFE_NO_PAD
            .decode(options["challenge"].as_str().unwrap())
            .unwrap();
        (challenge, jar, options)
    }

    /// The owner's link, used: returns the session cookie.
    pub(crate) async fn make_passkey(&self, phone: &Authenticator, link: &str) -> String {
        let (challenge, jar, options) = self
            .options("/passkey/register/options", json!({ "link": link }))
            .await;
        assert_eq!(options["rp"]["id"], "127.0.0.1");
        assert_eq!(
            options["authenticatorSelection"]["userVerification"],
            "required"
        );
        let sent = phone.register(&challenge);
        let response = self
            .post(
                "/passkey/register",
                Some(&jar),
                json!({
                    "link": link,
                    "id": b64(&sent.credential_id),
                    "clientDataJSON": b64(&sent.client_data_json),
                    "authenticatorData": b64(&sent.authenticator_data),
                    "publicKey": b64(&sent.public_key),
                    "publicKeyAlgorithm": sent.alg,
                }),
            )
            .await;
        assert_eq!(response.status(), 200);
        let session = cookie(&response, "dg_session").expect("a session");
        let done: Value = response.json().await.unwrap();
        // The owner's first passkey: on to finishing the account (`ui_build::welcome`).
        assert_eq!(done["next"], "/welcome");
        session
    }

    /// A sign-in body for `phone`, answering `challenge`.
    pub(crate) fn assertion(
        phone: &mut Authenticator,
        challenge: &[u8],
        handle: Option<&str>,
    ) -> Value {
        let sent = phone.assert(challenge);
        json!({
            "id": b64(&sent.credential_id),
            "clientDataJSON": b64(&sent.client_data_json),
            "authenticatorData": b64(&sent.authenticator_data),
            "signature": b64(&sent.signature),
            "userHandle": handle.map(|h| b64(h.as_bytes())),
            "returnTo": "/approvals",
        })
    }
}
