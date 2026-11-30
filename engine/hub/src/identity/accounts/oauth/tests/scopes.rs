//! The scopes a person left on stay with the token family: the code carries them to the first
//! tokens, every refresh keeps them, and each access token says them when it is checked.

use super::*;
use crate::identity::{model::Scope, service::Scopes};

#[tokio::test]
async fn a_narrowed_family_keeps_its_scopes_through_every_refresh() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let narrowed = Scopes::asked(Some("mcp offline_access"))
            .unwrap()
            .narrowed(&[Scope::MachinesRun, Scope::Approvals]);
        let claim = narrowed.claim();
        assert_eq!(claim, "machines.run approvals offline_access");
        let code = accounts
            .issue_code(
                &client.id,
                A,
                REDIRECT,
                &s256(VERIFIER),
                RESOURCE,
                &claim,
                AiSession::default(),
            )
            .await
            .unwrap();
        let first = accounts
            .exchange_code(&code, &client.id, REDIRECT, VERIFIER, Some(RESOURCE))
            .await
            .unwrap();
        assert_eq!(
            first.scope, claim,
            "the token endpoint says what was granted"
        );
        let mut refresh = first.refresh.clone();
        let mut access = first.access.clone();
        for _ in 0..2 {
            let grant = accounts.verify_access(&access).await.unwrap().unwrap();
            assert_eq!(Scopes::held(&grant.scope), narrowed);
            let next = accounts
                .refresh(&refresh, &client.id, Some(RESOURCE))
                .await
                .unwrap();
            assert_eq!(
                next.scope, claim,
                "a refresh never widens nor drops a scope"
            );
            (refresh, access) = (next.refresh, next.access);
        }
        let grant = accounts.verify_access(&access).await.unwrap().unwrap();
        assert!(!Scopes::held(&grant.scope).has(Scope::MachinesFiles));
    }
}

/// Every token issued before the five holds `mcp`: it keeps all five.
#[tokio::test]
async fn a_token_issued_for_mcp_keeps_all_five() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let tokens = connect(&accounts, &client).await;
        assert_eq!(tokens.scope, "mcp offline_access");
        let grant = accounts
            .verify_access(&tokens.access)
            .await
            .unwrap()
            .unwrap();
        assert!(Scopes::held(&grant.scope).is_all(), "{}", grant.scope);
    }
}
