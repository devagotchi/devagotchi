//! A hosted hub (`tenancy.mode multi`) served over HTTP, the whole router as it serves, and
//! the people and AI clients the tests play against it (`tenants.rs` and every hosted test).

use std::{net::SocketAddr, sync::Arc};

use axum::http::header;
use serde_json::{Value, json};

use crate::identity::{self, accounts::oauth::s256, auth::Verifier, web};
use crate::{
    AppState, agenticff, clients::mcp::Hub, deployment::serve, engine::config::HubConfig,
    engine::store, machines, ops,
};

pub(crate) struct Hosted {
    pub(crate) url: String,
    pub(crate) http: reqwest::Client,
    pub(crate) accounts: Arc<identity::accounts::Accounts>,
    pub(crate) devices: Arc<machines::devices::Devices>,
    pub(crate) config: Arc<HubConfig>,
    /// The hub as the router serves it, for what a test drives under HTTP.
    pub(crate) hub: Hub,
    /// Its sign-in, with the hub's one sender (`notify::mail`), for what a test points elsewhere.
    pub(crate) passkeys: Option<Arc<identity::web::passkeys::HubSignIn>>,
    /// The state the router serves, for what an edition is handed (`extensions::HubHandle`).
    pub(crate) state: AppState,
    pub(crate) dir: tempfile::TempDir,
}

/// A person's browser and AI client after their first connect.
pub(crate) struct Person {
    pub(crate) cookie: String,
    pub(crate) token: String,
    pub(crate) session: Option<String>,
}

pub(super) async fn hosted() -> Option<Hosted> {
    hosted_on(None).await
}

/// A hosted hub whose store is `url` (a Postgres database under test), or a new database on
/// the test Postgres; `None` without a test Postgres.
async fn hosted_on(store: Option<&str>) -> Option<Hosted> {
    hosted_with(store, |_, _| json!({})).await
}

/// A hosted hub with more config: `extra(dir, url)` is merged in (its `auth` into `auth`).
pub(crate) async fn hosted_with(
    store: Option<&str>,
    extra: impl FnOnce(&std::path::Path, &str) -> Value,
) -> Option<Hosted> {
    hosted_with_ingress(
        store,
        extra,
        crate::agenticff::issue_lifecycle::IssueLifecycleStore::disabled(),
    )
    .await
}

pub(crate) async fn hosted_with_ingress(
    store: Option<&str>,
    extra: impl FnOnce(&std::path::Path, &str) -> Value,
    ingress: crate::agenticff::issue_lifecycle::IssueLifecycleStore,
) -> Option<Hosted> {
    hosted_as(
        store,
        extra,
        ingress,
        crate::commercial::extensions::Extensions::core(),
    )
    .await
}

/// A hosted hub, as `hosted_with`, started with an edition's `extensions` in place of the core
/// defaults, as `serve_with` starts one.
pub(crate) async fn hosted_with_edition(
    store: Option<&str>,
    extra: impl FnOnce(&std::path::Path, &str) -> Value,
    extensions: crate::commercial::extensions::Extensions,
) -> Option<Hosted> {
    hosted_as(
        store,
        extra,
        crate::agenticff::issue_lifecycle::IssueLifecycleStore::disabled(),
        extensions,
    )
    .await
}

async fn hosted_as(
    store: Option<&str>,
    extra: impl FnOnce(&std::path::Path, &str) -> Value,
    ingress: crate::agenticff::issue_lifecycle::IssueLifecycleStore,
    extensions: crate::commercial::extensions::Extensions,
) -> Option<Hosted> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let mut value = json!({
        "listen": "127.0.0.1:1",
        "public_url": url,
        "auth": { "mode": "hub" },
        "tenancy": { "mode": "multi", "starts_per_hour": 100, "anonymous_connect": true },
        "account_boards": { "free_limit": 5 },
        "brokers": [{ "name": "wi1", "link": true }],
        "grants": []
    });
    for (key, more) in extra(dir.path(), &url).as_object().unwrap() {
        match (key.as_str(), value.get_mut(key)) {
            ("auth", Some(auth)) => {
                for (k, v) in more.as_object().unwrap() {
                    auth[k] = v.clone();
                }
            }
            _ => value[key] = more.clone(),
        }
    }
    let mut config = HubConfig::parse(&value.to_string()).unwrap();
    config.extensions = extensions;
    let config = Arc::new(config);
    let store_url = match store {
        Some(url) => url.to_string(),
        None => store::testing::empty_postgres().await?,
    };
    // As `run` wires them, with what the owner saved on /admin over the file.
    let store = store::open(&store_url).await.unwrap();
    // The flags on the hub's store, as `run` opens them, so a test turns one as staff do.
    config.flags().attach(store.clone()).await.unwrap();
    let accounts = Arc::new(identity::configured_accounts(store, &config).await.unwrap());
    crate::ops::settings::store::apply_saved(&config, &accounts)
        .await
        .unwrap();
    // As `run` wires it: a hosted hub counts unless its config says not to.
    let analytics = config.hosting().counts_for_operator().then(|| {
        ops::analytics::Analytics::start_with(accounts.store().clone(), config.live_handle(), &url)
    });
    // The real server uses one PostgreSQL store for accounts, machine enrollment and
    // access transactions. A second test database hides broken cross-owner wiring.
    let devices = Arc::new(machines::devices::Devices::new(accounts.store().clone()));
    let audit = crate::ops::audit::test_audit().await?;
    // The levels are kept where the accounts and their spaces' chains are, as on a real hub.
    audit.diagnostics.levels.attach(accounts.store().clone());
    let changes = Arc::new(tokio::sync::Notify::new());
    let links = Arc::new(
        machines::link::Links::new(config.clone(), devices.clone(), audit.clone())
            .gated(accounts.enroll_gate())
            .counting(analytics.clone())
            .signalling(changes.clone()),
    );
    // As `run` wires them: phones on a hub with its own accounts, and the build it hands out
    // when the config names one (`workflows/tests.rs` does).
    let push = Some(Arc::new(
        crate::clients::notify::push::Push::open(dir.path(), &url, devices.clone()).unwrap(),
    ));
    let downloads = config.downloads.as_ref().map(|dir| {
        Arc::new(crate::machines::downloads::Downloads::open(std::path::Path::new(dir)).unwrap())
    });
    let boards = Arc::new(agenticff::mcp::Boards::new(&config, accounts.store().clone()).unwrap());
    let board_changes = agenticff::mcp::Boards::postgres_listener(&store_url)
        .await
        .unwrap();
    tokio::spawn(boards.clone().listen_postgres(board_changes));
    tokio::spawn(boards.clone().reap_on_time());
    let state = AppState {
        verifier: Arc::new(
            Verifier::from_hub_config(&config, accounts.store(), Some(accounts.clone()))
                .await
                .unwrap(),
        ),
        hub: Hub {
            boards,
            config: config.clone(),
            audit,
            links,
            push,
            downloads,
            // The UI build a hub from the image serves, so its converted pages answer here too.
            ui: Some(crate::ui::web::ui_build::tests::fixture()),
            analytics,
            workflows: Some(Arc::new(crate::machines::workflows::Workflows::new(
                accounts.clone(),
                changes,
                config.live_handle(),
            ))),
            offers: Some(Arc::new(
                crate::site::offers::Offers::from_config(&config, accounts.clone()).unwrap(),
            )),
            connections: Some(Arc::new(
                crate::connections::Connections::new(
                    accounts.clone(),
                    crate::identity::Sealer::ephemeral(),
                )
                .unwrap(),
            )),
            providers: Some(
                crate::ops::providers::service::Providers::new(
                    accounts.store().clone(),
                    crate::identity::Sealer::ephemeral(),
                )
                .unwrap(),
            ),
            updates: Default::default(),
            dns: Default::default(),
            domains: Default::default(),
            names: Default::default(),
            routed: Default::default(),
            sessions: Default::default(),
        },
        issue_store: Arc::new(ingress),
        web: None,
        passkeys: web::passkeys::HubSignIn::new(config.clone(), accounts.clone())
            .map(|hub| hub.with_providers(web::providers::Providers::from_config(&config).unwrap()))
            .map(|hub| {
                // As `run` wires it: the one sender, with the install's server when the config
                // names one, keeping each send in the hub's store.
                hub.with_mail(Arc::new(
                    crate::clients::notify::mail::service::Mail::new(
                        Some(accounts.store().clone()),
                        config.clone(),
                    )
                    .unwrap(),
                ))
            })
            .map(|hub| Arc::new(hub.keeping_claim_in(dir.path()))),
    };
    let hub = state.hub.clone();
    let passkeys = state.passkeys.clone();
    // As `run` does: the install's names on the list (ADR 0011).
    crate::deployment::hosts::service::seed(
        &hub.names,
        accounts.store(),
        &config,
        &[],
        crate::engine::system::now_secs(),
    )
    .await
    .unwrap();
    let served = state.clone();
    let app = serve::http::router(state);
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap()
    });
    Some(Hosted {
        url,
        http: reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap(),
        accounts,
        devices,
        config,
        hub,
        passkeys,
        state: served,
        dir,
    })
}

pub(crate) fn set_cookie(response: &reqwest::Response, name: &str) -> Option<String> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with(&format!("{name}=")))
        .map(|v| v.split(';').next().unwrap().to_string())
}

pub(crate) fn query_param(url: &str, key: &str) -> Option<String> {
    url.split_once('?')?.1.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| {
            percent_encoding::percent_decode_str(v)
                .decode_utf8_lossy()
                .into_owned()
        })
    })
}

impl Hosted {
    /// Who may sign up here from now on: the flag `tenancy.sign_up` set to `word` for everyone
    /// (`invite_only`, `waiting_list`, `open`), as Cloud Admin › Sign-ups sets it.
    pub(crate) async fn sign_up(&self, word: &str) {
        let rules = [crate::ops::flags::model::Rule {
            when: Vec::new(),
            value: crate::ops::flags::model::Value::Text(word.into()),
        }];
        self.config
            .flags()
            .set(
                "server",
                crate::commercial::tenancy::access::model::SIGN_UP.key,
                &rules,
            )
            .await
            .unwrap();
    }

    pub(crate) async fn get(&self, path: &str, cookie: Option<&str>) -> reqwest::Response {
        let mut request = self.http.get(format!("{}{path}", self.url));
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        request.send().await.unwrap()
    }

    pub(crate) async fn form(
        &self,
        path: &str,
        cookie: Option<&str>,
        form: &[(&str, &str)],
    ) -> reqwest::Response {
        let mut request = self
            .http
            .post(format!("{}{path}", self.url))
            .header(header::ORIGIN, &self.url)
            .form(form);
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        request.send().await.unwrap()
    }

    pub(crate) async fn text(response: reqwest::Response) -> (u16, String) {
        let status = response.status().as_u16();
        (status, response.text().await.unwrap())
    }

    /// Someone new connects an AI client: the consent page, one Connect, the code back at
    /// the client, the client's tokens. No sign-in, no form, no claim.
    pub(crate) async fn first_connect(&self, app: &str) -> Person {
        let redirect = "http://127.0.0.1:9/callback";
        let registered: Value = self
            .http
            .post(format!("{}/oauth/register", self.url))
            .json(&json!({ "client_name": app, "redirect_uris": [redirect] }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let client = registered["client_id"].as_str().unwrap().to_string();
        let verifier = "v".repeat(64);
        let challenge = s256(&verifier);
        let mcp = format!("{}/mcp", self.url);
        let query = format!(
            "response_type=code&client_id={client}&redirect_uri={}&code_challenge={challenge}&code_challenge_method=S256&state=s1&resource={}",
            web_encode(redirect),
            web_encode(&mcp)
        );
        let (status, page) =
            Self::text(self.get(&format!("/oauth/authorize?{query}"), None).await).await;
        assert_eq!(status, 200, "{page}");
        assert!(page.contains("<title>Connect an app</title>"), "{page}");
        // What the screen shows: this app, for a new account Connect makes.
        let consent: Value = self
            .get(&format!("/api/v1/identity/consent?{query}"), None)
            .await
            .json()
            .await
            .unwrap();
        assert_eq!(consent["app"], app, "{consent}");
        assert!(consent["account"].is_null(), "{consent}");
        let answer = self
            .form(
                "/oauth/authorize",
                None,
                &crate::identity::web::consent::approval_form(&[
                    ("client_id", client.as_str()),
                    ("redirect_uri", redirect),
                    ("code_challenge", challenge.as_str()),
                    ("resource", mcp.as_str()),
                    ("scope", "mcp offline_access"),
                    ("state", "s1"),
                    ("decision", "approve"),
                ]),
            )
            .await;
        assert_eq!(answer.status(), 303);
        let cookie = set_cookie(&answer, "dg_session").expect("the new account's session");
        let location = crate::ui::web::tests::location(&answer);
        assert!(location.starts_with(redirect), "{location}");
        assert_eq!(query_param(&location, "state").as_deref(), Some("s1"));
        let code = query_param(&location, "code").expect("a code");
        let tokens: Value = self
            .http
            .post(format!("{}/oauth/token", self.url))
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", &code),
                ("redirect_uri", redirect),
                ("client_id", &client),
                ("code_verifier", &verifier),
            ])
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        Person {
            cookie,
            token: tokens["access_token"].as_str().unwrap().to_string(),
            session: None,
        }
    }

    /// An MCP request as `person`'s AI client; the answer's `result` (or the JSON-RPC error).
    pub(crate) async fn mcp(&self, person: &mut Person, method: &str, params: Value) -> Value {
        if person.session.is_none() && method != "initialize" {
            let init = self
                .http
                .post(format!("{}/mcp", self.url))
                .bearer_auth(&person.token)
                .header(header::ACCEPT, "application/json, text/event-stream")
                .json(
                    &json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                    "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "tenant_tests", "version": "1" } } }),
                )
                .send()
                .await
                .unwrap();
            assert_eq!(init.status(), 200);
            let session = init.headers()["mcp-session-id"]
                .to_str()
                .unwrap()
                .to_string();
            self.http
                .post(format!("{}/mcp", self.url))
                .bearer_auth(&person.token)
                .header(header::ACCEPT, "application/json, text/event-stream")
                .header("mcp-session-id", &session)
                .json(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
                .send()
                .await
                .unwrap();
            person.session = Some(session);
        }
        let answer = self
            .http
            .post(format!("{}/mcp", self.url))
            .bearer_auth(&person.token)
            .header(header::ACCEPT, "application/json, text/event-stream")
            .header("mcp-session-id", person.session.as_deref().unwrap())
            .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
            .send()
            .await
            .unwrap();
        assert_eq!(answer.status(), 200, "{method}");
        let text = answer.text().await.unwrap();
        // JSON, or one server-sent event carrying it.
        let json = text
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(str::trim)
            .find(|data| data.starts_with('{'))
            .unwrap_or(text.trim());
        let body: Value = serde_json::from_str(json).unwrap_or_else(|_| panic!("{method}: {text}"));
        body.get("result").cloned().unwrap_or(body)
    }

    /// One tool call. A successful result is held to the tool's declared output schema, as
    /// a client that checks holds it (`mcp/output_schema.rs`): every test that calls a tool
    /// through here checks that too.
    pub(crate) async fn call(&self, person: &mut Person, tool: &str, arguments: Value) -> Value {
        let answer = self
            .mcp(
                person,
                "tools/call",
                json!({ "name": tool, "arguments": arguments }),
            )
            .await;
        crate::clients::mcp::output_schema::assert_result(tool, &answer);
        answer
    }
}

pub(crate) fn web_encode(value: &str) -> String {
    percent_encoding::utf8_percent_encode(value, percent_encoding::NON_ALPHANUMERIC).to_string()
}

/// Whether a tool call came back refused (an error result, or a JSON-RPC error).
pub(crate) fn refused(answer: &Value) -> bool {
    answer["isError"] == true || answer.get("error").is_some() || answer.get("code").is_some()
}
