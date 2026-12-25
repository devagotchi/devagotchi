use super::*;
use crate::engine::{
    config::TokenConfig,
    store::testing::{self, TestStore},
};

const A: &str = "acct_aaaaaaaaaaaaaaaaaaaaaaaaaa";
const RESOURCE: &str = "https://hub.example.com/mcp";
const REDIRECT: &str = "https://ai.example.net/oauth/callback";
/// RFC 7636 appendix B's verifier.
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

/// The owner account on the test Postgres, with the default token lifetimes.
async fn stores() -> Vec<(TestStore, Accounts)> {
    let mut out = Vec::new();
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        accounts.create(A, "Jesse", true).await.unwrap();
        out.push((store, accounts));
    }
    out
}

async fn client(accounts: &Accounts) -> Client {
    accounts
        .register_client("An AI", &[REDIRECT.to_string()])
        .await
        .unwrap()
}

async fn code(accounts: &Accounts, client: &Client) -> String {
    accounts
        .issue_code(
            &client.id,
            A,
            REDIRECT,
            &s256(VERIFIER),
            RESOURCE,
            "mcp offline_access",
            AiSession::default(),
        )
        .await
        .unwrap()
}

async fn connect(accounts: &Accounts, client: &Client) -> Tokens {
    accounts
        .exchange_code(
            &code(accounts, client).await,
            &client.id,
            REDIRECT,
            VERIFIER,
            Some(RESOURCE),
        )
        .await
        .unwrap()
}

#[test]
fn pkce_is_rfc_7636s_example() {
    assert_eq!(
        s256(VERIFIER),
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn redirect_uris_are_https_or_loopback() {
    for good in [
        REDIRECT,
        "https://other.example.org/cb?x=1",
        "http://localhost:33418/callback",
        "http://127.0.0.1:5173/cb",
        "http://[::1]:8080/cb",
    ] {
        assert!(valid_redirect_uri(good), "{good}");
    }
    for bad in [
        "http://evil.example/cb",
        "https://ai.example.net/cb#frag",
        "javascript:alert(1)",
        "app://callback",
        "/relative",
        "https://ai.example.net/a b",
        "",
    ] {
        assert!(!valid_redirect_uri(bad), "{bad}");
    }
}

#[tokio::test]
async fn clients_register_with_valid_redirects_and_the_oldest_unused_make_room() {
    for (_store, accounts) in stores().await {
        assert_eq!(
            accounts
                .register_client("x", &["http://evil.example/cb".into()])
                .await
                .unwrap_err()
                .code,
            "invalid_redirect_uri"
        );
        assert!(accounts.register_client("x", &[]).await.is_err());
        let first = client(&accounts).await;
        assert!(first.id.starts_with("dgc_"));
        assert_eq!(accounts.client(&first.id).await.unwrap().unwrap(), first);
        assert!(accounts.client("dgc_nobody").await.unwrap().is_none());

        // A hub that keeps two clients: a third pushes out the oldest one never used.
        let accounts = accounts.with_tokens(TokenConfig {
            max_clients: 2,
            ..TokenConfig::default()
        });
        let used = client(&accounts).await;
        connect(&accounts, &used).await;
        let third = client(&accounts).await;
        assert!(
            accounts.client(&first.id).await.unwrap().is_none(),
            "never used, oldest"
        );
        assert!(accounts.client(&used.id).await.unwrap().is_some());
        assert!(accounts.client(&third.id).await.unwrap().is_some());
    }
}

#[tokio::test]
async fn a_code_becomes_tokens_once_for_its_client_redirect_verifier_and_resource() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let other = accounts
            .register_client("Other", &[REDIRECT.to_string()])
            .await
            .unwrap();
        let refused =
            async |code: &str, client: &str, redirect: &str, verifier: &str, resource: &str| {
                accounts
                    .exchange_code(code, client, redirect, verifier, Some(resource))
                    .await
                    .unwrap_err()
                    .code
            };
        let short = "x".repeat(42);
        let wrong = "x".repeat(43);
        // Each wrong part refuses, and the code is gone with the first try.
        for (who, redirect, verifier, resource) in [
            (other.id.as_str(), REDIRECT, VERIFIER, RESOURCE),
            (
                client.id.as_str(),
                "https://ai.example.net/other",
                VERIFIER,
                RESOURCE,
            ),
            (client.id.as_str(), REDIRECT, wrong.as_str(), RESOURCE),
            (client.id.as_str(), REDIRECT, short.as_str(), RESOURCE),
            (
                client.id.as_str(),
                REDIRECT,
                VERIFIER,
                "https://evil.example/mcp",
            ),
        ] {
            let c = code(&accounts, &client).await;
            assert_eq!(
                refused(&c, who, redirect, verifier, resource).await,
                "invalid_grant"
            );
            assert_eq!(
                refused(&c, &client.id, REDIRECT, VERIFIER, RESOURCE).await,
                "invalid_grant",
                "a refused code is spent"
            );
        }
        let c = code(&accounts, &client).await;
        let tokens = accounts
            .exchange_code(&c, &client.id, REDIRECT, VERIFIER, Some(RESOURCE))
            .await
            .unwrap();
        assert!(tokens.access.starts_with("dgh_") && tokens.refresh.starts_with("dgr_"));
        assert_eq!(tokens.expires_in, TokenConfig::default().access_secs);
        assert_eq!(tokens.scope, "mcp offline_access");
        let grant = accounts
            .verify_access(&tokens.access)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            (grant.account.id.as_str(), grant.client.as_str()),
            (A, client.id.as_str())
        );
        assert_eq!(
            refused(&c, &client.id, REDIRECT, VERIFIER, RESOURCE).await,
            "invalid_grant",
            "once"
        );
        // A code past its lifetime.
        let limits = TokenConfig::default();
        let late = code(&accounts, &client).await;
        assert_eq!(
            accounts
                .exchange_code_at(
                    &late,
                    &client.id,
                    REDIRECT,
                    VERIFIER,
                    Some(RESOURCE),
                    now_secs() + limits.code_secs
                )
                .await
                .unwrap_err()
                .code,
            "invalid_grant"
        );
    }
}

mod device;
mod scopes;
mod session;
mod tokens;
