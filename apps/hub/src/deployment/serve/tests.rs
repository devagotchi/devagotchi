//! What `run` builds for each auth mode, short of listening, the router it serves, and how it
//! stops (`service`): the drain, `/readyz`, and a drain past its bound.

use super::*;
use axum::http::StatusCode;

use crate::{engine::config::HubConfig, test_keys};

/// What `run` builds for an `auth` block, short of listening: the accounts and passkeys
/// of `auth.mode hub`, and the verifier.
async fn state_for(
    dir: &std::path::Path,
    auth: serde_json::Value,
    owner: Option<&str>,
) -> Option<AppState> {
    let mut value = serde_json::json!({
        "listen": "127.0.0.1:1",
        "public_url": "http://127.0.0.1:9",
        "auth": auth,
        "brokers": [],
        "grants": []
    });
    if let Some(owner) = owner {
        value["owner"] = owner.into();
    }
    let config = Arc::new(HubConfig::parse(&value.to_string()).unwrap());
    config::prepare_state_dir(dir).unwrap();
    let store = store::testing::postgres().await?.store;
    let accounts = if config.has_accounts() {
        Some(Arc::new(
            identity::accounts::Accounts::open(store.clone())
                .await
                .unwrap()
                .with_tokens(config.token_config()),
        ))
    } else {
        None
    };
    let passkeys = accounts.clone().and_then(|accounts| {
        crate::identity::web::passkeys::HubSignIn::new(config.clone(), accounts).map(Arc::new)
    });
    let verifier = Verifier::from_hub_config(&config, &store, accounts)
        .await
        .unwrap();
    Some(router_state(config, store, verifier, passkeys))
}

fn router_state(
    config: Arc<HubConfig>,
    store: store::Store,
    verifier: Verifier,
    passkeys: Option<Arc<identity::web::passkeys::HubSignIn>>,
) -> AppState {
    let devices = Arc::new(Devices::new(store.clone()));
    let audit = Arc::new(Audit::new(store.clone()));
    let links = Arc::new(Links::new(config.clone(), devices, audit.clone()));
    AppState {
        verifier: Arc::new(verifier),
        hub: Hub {
            boards: Arc::new(agenticff::mcp::Boards::new(&config, store).unwrap()),
            config,
            audit,
            links,
            push: None,
            downloads: None,
            ui: None,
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
        },
        issue_store: Arc::new(crate::agenticff::issue_lifecycle::IssueLifecycleStore::disabled()),
        web: None,
        passkeys,
    }
}

/// Axum checks overlapping methods when the real router is assembled, before any request.
#[tokio::test]
async fn app_builds_without_overlapping_routes() {
    for tenancy in ["single", "multi"] {
        let value = serde_json::json!({
            "listen": "127.0.0.1:1", "public_url": "http://127.0.0.1:9",
            "auth": { "mode": "hub" }, "tenancy": { "mode": tenancy },
            "brokers": [], "grants": []
        });
        let config = HubConfig::parse(&value.to_string()).unwrap();
        let store = devagotchi_store::testing::closed_store().await;
        let _router = http::router(router_state(
            Arc::new(config),
            store,
            Verifier::Closed,
            None,
        ));
    }
}

/// Every auth mode builds the router (axum panics on a path mounted twice) and mounts
/// `/claim`, `/.well-known/oauth-authorization-server` and `/oauth/*` only where the
/// hub has its own accounts. There is one account system: no `/token`, no admin settings.
#[tokio::test]
async fn app_builds_in_every_auth_mode() {
    let dir = tempfile::tempdir().unwrap();
    let private = |name: &str, text: String| -> String {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        path.to_string_lossy().into_owned()
    };
    let tokens = private(
        "tokens.json",
        serde_json::json!({ "dev-token-0123456789": "jesse" }).to_string(),
    );
    let key = test_keys::rsa();
    let key_file = private(
        "nomen-key.json",
        serde_json::json!({
            "type": "application", "keyId": "k", "key": key.pem, "appId": "1", "clientId": "c"
        })
        .to_string(),
    );
    let nomen = serde_json::json!({
        "issuer": "https://id.example.test",
        "audiences": ["project"],
        "clients": ["client"],
        "key_file": key_file
    });
    let mut nomen_mode = nomen.clone();
    nomen_mode["mode"] = "nomen".into();
    let cases = [
        (
            "dev",
            serde_json::json!({ "mode": "dev", "tokens_file": tokens }),
            None,
        ),
        ("nomen", nomen_mode, Some("300000000000000001")),
        ("hub", serde_json::json!({ "mode": "hub" }), None),
        (
            "hub-nomen",
            serde_json::json!({ "mode": "hub", "nomen": nomen }),
            None,
        ),
    ];
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    for (mode, auth, owner) in cases {
        let state = or_skip!(state_for(&dir.path().join(mode), auth, owner));
        let hub_mode = mode.starts_with("hub");
        assert_eq!(state.passkeys.is_some(), hub_mode, "{mode}");
        // Building the router is the check that matters: a path mounted twice panics.
        let app = http::router(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap()
        });

        let health = http.get(format!("{base}/healthz")).send().await.unwrap();
        assert_eq!(health.status(), StatusCode::OK, "{mode}");
        let health: serde_json::Value = health.json().await.unwrap();
        assert!(health.get("auth").is_none(), "{mode}: {health}");

        let metadata = http
            .get(format!("{base}/.well-known/oauth-authorization-server"))
            .send()
            .await
            .unwrap();
        let status = metadata.status();
        let metadata: serde_json::Value = metadata.json().await.unwrap();
        let token_endpoint = metadata["token_endpoint"].as_str().unwrap_or_default();
        if hub_mode {
            assert_eq!(status, StatusCode::OK, "{mode}: {metadata}");
            // On the address it was asked on (ADR 0011), not the configured public URL.
            assert_eq!(token_endpoint, format!("{base}/oauth/token"), "{mode}");
        } else {
            assert_eq!(status, StatusCode::NOT_FOUND, "{mode}: {metadata}");
        }

        // The claim's typed API (ADR 0020; its page is the app's): open on a hub nobody claimed.
        let claim = http
            .get(format!("{base}/api/v1/identity/claim"))
            .send()
            .await
            .unwrap();
        let claim_status = claim.status();
        let claim = claim.text().await.unwrap();
        if hub_mode {
            assert_eq!(claim_status, StatusCode::OK, "{mode}");
            assert!(claim.contains("\"state\":\"open\""), "{mode}: {claim}");
        }

        // The hub's own token endpoint answers only in hub mode (elsewhere it is mounted
        // and says not_found).
        let token = http
            .post(format!("{base}/oauth/token"))
            .form(&[("grant_type", "authorization_code")])
            .send()
            .await
            .unwrap();
        assert_eq!(
            token.status() != StatusCode::NOT_FOUND,
            hub_mode,
            "{mode}: /oauth/token {}",
            token.status()
        );
        let token = http
            .post(format!("{base}/token"))
            .form(&[("grant_type", "authorization_code")])
            .send()
            .await
            .unwrap();
        assert_eq!(token.status(), StatusCode::NOT_FOUND, "{mode}: /token");
        let settings = http
            .get(format!("{base}/api/v1/admin/settings"))
            .send()
            .await
            .unwrap();
        assert_eq!(
            settings.status(),
            StatusCode::NOT_FOUND,
            "{mode}: admin settings"
        );
    }
}

/// A router served as `run` serves the hub (`service::serve_until`): `/slow` says it began and
/// holds its answer until released, `/events` is an event stream that never ends by itself,
/// `/plain` answers at once.
struct Draining {
    base: String,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    entered: tokio::sync::mpsc::Receiver<()>,
    release: Arc<tokio::sync::Notify>,
    served: tokio::task::JoinHandle<BridgeResult<()>>,
}

impl Draining {
    async fn start(store: Option<store::Store>, drain: Duration) -> Self {
        use axum::response::sse::{Event, Sse};
        let release = Arc::new(tokio::sync::Notify::new());
        let (entered_tx, entered) = tokio::sync::mpsc::channel(4);
        let held = release.clone();
        let app = Router::new()
            .route(
                "/slow",
                get(move || {
                    let (held, entered_tx) = (held.clone(), entered_tx.clone());
                    async move {
                        let _ = entered_tx.send(()).await;
                        held.notified().await;
                        "done"
                    }
                }),
            )
            .route("/plain", get(|| async { "plain" }))
            .route(
                "/events",
                get(|| async {
                    Sse::new(futures_util::stream::pending::<
                        Result<Event, std::convert::Infallible>,
                    >())
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let life = service::Lifecycle::new(store);
        let served = tokio::spawn(service::serve_until(
            listener,
            app,
            life,
            async move {
                let _ = stopped.await;
                "the test"
            },
            drain,
        ));
        Self {
            base,
            stop: Some(stop),
            entered,
            release,
            served,
        }
    }

    fn stop(&mut self) {
        let _ = self.stop.take().unwrap().send(());
    }

    async fn status(&self, path: &str) -> StatusCode {
        reqwest::get(format!("{}{path}", self.base))
            .await
            .unwrap()
            .status()
    }

    /// `/readyz`'s answer once it is `status`, within a deadline.
    async fn ready_turns(&self, status: StatusCode) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while self.status(service::READY_PATH).await != status {
            assert!(
                tokio::time::Instant::now() < deadline,
                "readyz never {status}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

/// On a request to stop, `/readyz` turns 503 at once, a new request is refused with 503 and
/// its connection closed, the request already in flight is answered in full, and the hub
/// stops within its drain.
#[tokio::test]
async fn a_stop_turns_readyz_503_refuses_new_requests_and_finishes_the_one_in_flight() {
    let mut hub = Draining::start(None, service::DRAIN).await;
    let ready = reqwest::get(format!("{}{}", hub.base, service::READY_PATH))
        .await
        .unwrap();
    assert_eq!(ready.status(), StatusCode::OK);
    assert_eq!(ready.text().await.unwrap(), r#"{"ok":true}"#);
    let slow = tokio::spawn(reqwest::get(format!("{}/slow", hub.base)));
    hub.entered.recv().await.expect("the slow request began");

    let asked = tokio::time::Instant::now();
    hub.stop();
    hub.ready_turns(StatusCode::SERVICE_UNAVAILABLE).await;
    let refused = reqwest::get(format!("{}/plain", hub.base)).await.unwrap();
    assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(refused.headers()["retry-after"], "1");
    assert!(
        !hub.served.is_finished(),
        "it waits for the request in flight"
    );

    hub.release.notify_one();
    let answered = slow.await.unwrap().unwrap();
    assert_eq!(answered.status(), StatusCode::OK);
    assert_eq!(answered.text().await.unwrap(), "done");
    let served = tokio::time::timeout(service::DRAIN, hub.served)
        .await
        .expect("it stops within its drain");
    assert!(served.unwrap().is_ok(), "a drain that finished is no error");
    assert!(asked.elapsed() < service::DRAIN);
}

/// A request still open when the drain's time is up ends the serve with `drain_timeout`, so
/// the process exits non-zero.
#[tokio::test]
async fn a_request_still_open_past_the_drain_ends_it_with_an_error() {
    let drain = Duration::from_millis(300);
    let mut hub = Draining::start(None, drain).await;
    let _slow = tokio::spawn(reqwest::get(format!("{}/slow", hub.base)));
    hub.entered.recv().await.expect("the slow request began");
    hub.stop();
    let served = tokio::time::timeout(Duration::from_secs(5), hub.served)
        .await
        .expect("it stops at the end of its drain")
        .unwrap();
    assert_eq!(served.unwrap_err().code, "drain_timeout");
}

/// An event stream stays open until a stop, and ends when the drain begins: it holds the
/// drain back for none of its time.
#[tokio::test]
async fn an_event_stream_ends_when_the_drain_begins() {
    let mut hub = Draining::start(None, service::DRAIN).await;
    let events = reqwest::get(format!("{}/events", hub.base)).await.unwrap();
    assert_eq!(events.status(), StatusCode::OK);
    let body = tokio::spawn(events.bytes());
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!body.is_finished(), "the stream is open before the stop");
    hub.stop();
    tokio::time::timeout(Duration::from_secs(2), body)
        .await
        .expect("the stream ended at the drain")
        .unwrap()
        .unwrap();
    let served = tokio::time::timeout(service::DRAIN, hub.served)
        .await
        .expect("it stops within its drain");
    assert!(served.unwrap().is_ok());
}

/// `/readyz` is 503 `{"ok":false}` while the store does not answer, and says nothing else.
#[tokio::test]
async fn readyz_is_503_while_the_store_does_not_answer() {
    let closed = devagotchi_store::testing::closed_store().await;
    let hub = Draining::start(Some(closed), service::DRAIN).await;
    let ready = reqwest::get(format!("{}{}", hub.base, service::READY_PATH))
        .await
        .unwrap();
    assert_eq!(ready.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ready.headers()["cache-control"], "no-store");
    assert_eq!(ready.text().await.unwrap(), r#"{"ok":false}"#);
}

/// With the store answering, `/readyz` is 200, and `devagotchi hub ready` says so from the
/// hub's config; once the hub stops listening it says not ready.
#[tokio::test]
async fn hub_ready_asks_readyz_on_the_address_the_config_listens_on() {
    let store = or_skip!(store::testing::postgres()).store;
    let mut hub = Draining::start(Some(store), service::DRAIN).await;
    assert_eq!(hub.status(service::READY_PATH).await, StatusCode::OK);
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("hub.json");
    let listen = hub.base.trim_start_matches("http://").to_string();
    std::fs::write(
        &config,
        serde_json::json!({
            "listen": listen, "public_url": "http://127.0.0.1:9",
            "auth": { "mode": "hub" }, "brokers": [], "grants": []
        })
        .to_string(),
    )
    .unwrap();
    let asked = config.clone();
    tokio::task::spawn_blocking(move || cli::ready(&asked))
        .await
        .unwrap()
        .unwrap();
    hub.stop();
    let _ = hub.served.await;
    let refused = tokio::task::spawn_blocking(move || cli::ready(&config))
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(refused.code, "not_ready");
}
