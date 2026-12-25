//! Connected accounts on Postgres, against a stand-in for Cloudflare's token check: a refused
//! credential keeps nothing, a kept one is sealed and shown only as a hint, the first of a kind
//! is the one in use, and every refusal says what to do.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::{Json, Router, http::HeaderMap, routing::get};
use devagotchi_providers::Kind;
use serde_json::json;

use crate::engine::store::testing;
use crate::identity::Sealer;
use crate::identity::accounts::Accounts;
use crate::ops::providers::model::ProviderConnect;
use crate::ops::providers::service::Providers;

const GOOD: &str = "cf-token-that-works-1234";

/// Cloudflare's `GET /user/tokens/verify`, as a stand-in: the good token is active.
async fn stand_in() -> String {
    let app = Router::new().route(
        "/user/tokens/verify",
        get(|headers: HeaderMap| async move {
            let bearer = headers
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default();
            if bearer == format!("Bearer {GOOD}") {
                (
                    axum::http::StatusCode::OK,
                    Json(json!({ "success": true, "result": { "status": "active" } })),
                )
            } else {
                (
                    axum::http::StatusCode::UNAUTHORIZED,
                    Json(json!({ "success": false })),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

fn cloudflare(label: Option<&str>, token: &str) -> ProviderConnect {
    ProviderConnect {
        kind: Kind::Dns,
        provider: "cloudflare".into(),
        label: label.map(str::to_string),
        credentials: BTreeMap::from([("api_token".to_string(), token.to_string())]),
    }
}

async fn providers() -> Vec<(testing::TestStore, Arc<Providers>)> {
    let mut out = Vec::new();
    for store in testing::stores().await {
        // Opening the accounts runs the hub's migrations.
        Accounts::open(store.store.clone()).await.unwrap();
        let providers = Providers::new(store.store.clone(), Sealer::ephemeral()).unwrap();
        out.push((store, providers));
    }
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_provider_s_account_is_kept_only_when_it_accepts_the_credentials() {
    let stand_in = stand_in().await;
    for (_store, providers) in providers().await {
        providers.send_checks_to(&stand_in);

        let refused = providers
            .connect("operator", &cloudflare(None, "wrong-token"))
            .await
            .unwrap_err();
        assert_eq!(refused.code, "credentials_refused");
        assert!(
            refused.message.contains("dash.cloudflare.com"),
            "{}",
            refused.message
        );
        assert!(
            !refused.message.contains("wrong-token"),
            "a refusal never repeats it"
        );
        assert!(providers.list().await.unwrap().is_empty(), "nothing kept");

        let (account, check) = providers
            .connect("operator", &cloudflare(None, GOOD))
            .await
            .unwrap();
        assert!(check.ok, "{}", check.message);
        assert_eq!(account.label, "Cloudflare");
        assert!(account.in_use, "the first of its kind is the one in use");
        assert!(account.settings.is_empty());
        assert_eq!(account.secrets.len(), 1);
        assert_eq!(account.secrets[0].credential, "api_token");
        assert_eq!(account.secrets[0].hint, "…1234");
        let shown = serde_json::to_string(&providers.list().await.unwrap()).unwrap();
        assert!(!shown.contains(GOOD), "the token is never shown again");

        // Kept sealed, it still proves itself when asked again.
        let again = providers.check(&account.id).await.unwrap();
        assert!(again.ok, "{}", again.message);
        let opened = providers.in_use(Kind::Dns).await.unwrap().unwrap();
        assert_eq!(opened.account.id, account.id);
        assert_eq!(
            opened.credentials.get("api_token").map(String::as_str),
            Some(GOOD)
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_account_of_a_kind_is_in_use_and_labels_are_unique() {
    let stand_in = stand_in().await;
    for (_store, providers) in providers().await {
        providers.send_checks_to(&stand_in);
        let (first, _) = providers
            .connect("operator", &cloudflare(None, GOOD))
            .await
            .unwrap();
        let taken = providers
            .connect("operator", &cloudflare(Some(" Cloudflare "), GOOD))
            .await
            .unwrap_err();
        assert_eq!(taken.code, "label_taken");

        let (second, _) = providers
            .connect("operator", &cloudflare(Some("Second zone"), GOOD))
            .await
            .unwrap();
        assert!(!second.in_use, "a second account waits to be chosen");
        let chosen = providers.put_in_use(&second.id).await.unwrap();
        assert!(chosen.in_use);
        let accounts = providers.list().await.unwrap();
        let in_use: Vec<&str> = accounts
            .iter()
            .filter(|account| account.in_use)
            .map(|account| account.id.as_str())
            .collect();
        assert_eq!(in_use, [second.id.as_str()]);

        let gone = providers.disconnect(&first.id).await.unwrap();
        assert_eq!(gone.id, first.id);
        assert_eq!(providers.list().await.unwrap().len(), 1);
        let missing = providers.check(&first.id).await.unwrap_err();
        assert_eq!(missing.code, "account_not_found");
        let malformed = providers.check("not-an-id").await.unwrap_err();
        assert_eq!(malformed.code, "account_not_found");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connection_names_what_is_wrong_with_what_was_given() {
    for (_store, providers) in providers().await {
        let unknown = ProviderConnect {
            provider: "nobody".into(),
            ..cloudflare(None, GOOD)
        };
        let refused = providers.connect("operator", &unknown).await.unwrap_err();
        assert_eq!(refused.code, "unknown_provider");
        assert!(
            refused.message.contains("cloudflare"),
            "{}",
            refused.message
        );

        let missing = providers
            .connect("operator", &cloudflare(None, "  "))
            .await
            .unwrap_err();
        assert_eq!(missing.code, "invalid_credentials");

        let mut extra = cloudflare(None, GOOD);
        extra.credentials.insert("password".into(), "x".into());
        let refused = providers.connect("operator", &extra).await.unwrap_err();
        assert_eq!(refused.code, "invalid_credentials");
        assert!(refused.message.contains("password"), "{}", refused.message);
        assert!(providers.list().await.unwrap().is_empty());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_smtp_account_is_kept_and_says_it_is_proven_by_its_first_mail() {
    for (_store, providers) in providers().await {
        // A mailbox over SMTP: nothing to ask before a mail goes (Settings › Email proves the
        // server itself before it connects one, `notify::mail::tests::http`).
        let fastmail = ProviderConnect {
            kind: Kind::Email,
            provider: "fastmail".into(),
            label: None,
            credentials: devagotchi_providers::find(Kind::Email, "fastmail")
                .unwrap()
                .credentials
                .iter()
                .map(|credential| (credential.id.clone(), "ada@fastmail.test".to_string()))
                .collect(),
        };
        let (account, check) = providers.connect("operator", &fastmail).await.unwrap();
        assert!(check.ok);
        assert!(check.message.contains("first mail"), "{}", check.message);
        assert!(account.in_use);
        assert_eq!(account.kind, Kind::Email);
    }
}
