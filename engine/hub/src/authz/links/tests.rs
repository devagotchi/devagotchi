//! Role links and role holders on the store: a link gives its role to the account that spends
//! it, once; an unknown, spent or expired link is refused and changes nothing; an operator
//! takes a role away.

use super::*;
use crate::config::{TenancyConfig, TenancyMode};
use crate::identity::accounts::{Accounts, LINK_TTL_SECS};
use crate::store::testing;

async fn hosted(store: &testing::TestStore) -> Accounts {
    let hosted = TenancyConfig {
        mode: TenancyMode::Multi,
        ..TenancyConfig::default()
    };
    Accounts::open(store.store.clone())
        .await
        .unwrap()
        .with_tenancy(hosted, Vec::new())
}

#[tokio::test]
async fn a_role_link_gives_its_role_once_to_the_account_that_spends_it() {
    for store in testing::stores().await {
        let accounts = hosted(&store).await;
        let me = accounts
            .sign_up_password("me@example.com", "my own password")
            .await
            .unwrap();
        let other = accounts
            .sign_up_password("other@example.com", "another password")
            .await
            .unwrap();
        assert!(accounts.authz().role_holders().await.unwrap().is_empty());

        let token = accounts
            .authz()
            .issue_role_link(Role::Operator, "server")
            .await
            .unwrap();
        assert!(token.starts_with("dgl_"), "{token}");
        assert_eq!(
            accounts
                .authz()
                .spend_role_link(&token, &me.id)
                .await
                .unwrap(),
            Role::Operator
        );
        let holders = accounts.authz().role_holders().await.unwrap();
        assert_eq!(holders.len(), 1);
        assert_eq!(holders[0].account, me.id);
        assert_eq!(holders[0].role, Role::Operator);
        assert_eq!(holders[0].granted_by, "server");

        let again = accounts
            .authz()
            .spend_role_link(&token, &other.id)
            .await
            .unwrap_err();
        assert_eq!(again.code, "invalid_link", "{again:?}");
        let unknown = accounts
            .authz()
            .spend_role_link("dgl_not-a-link", &other.id)
            .await
            .unwrap_err();
        assert_eq!(unknown.code, "invalid_link", "{unknown:?}");
        assert_eq!(
            accounts.authz().role_holders().await.unwrap().len(),
            1,
            "a refused link gives nothing"
        );

        let staff = accounts
            .authz()
            .issue_role_link(Role::Staff, &me.id)
            .await
            .unwrap();
        accounts
            .authz()
            .spend_role_link(&staff, &other.id)
            .await
            .unwrap();
        let holders = accounts.authz().role_holders().await.unwrap();
        assert!(
            holders
                .iter()
                .any(|h| h.account == other.id && h.role == Role::Staff && h.granted_by == me.id),
            "{holders:?}"
        );
    }
}

#[tokio::test]
async fn an_expired_link_is_refused_and_a_removed_role_is_gone() {
    for store in testing::stores().await {
        let accounts = hosted(&store).await;
        let me = accounts
            .sign_up_password("me@example.com", "my own password")
            .await
            .unwrap();
        let issued = 1_800_000_000;
        let token = accounts
            .authz()
            .issue_role_link_at(Role::Staff, "server", [7; 32], issued)
            .await
            .unwrap();
        let late = accounts
            .authz()
            .spend_role_link_at(&token, &me.id, issued + LINK_TTL_SECS + 1)
            .await
            .unwrap_err();
        assert_eq!(late.code, "invalid_link", "{late:?}");
        assert!(accounts.authz().role_holders().await.unwrap().is_empty());

        let token = accounts
            .authz()
            .issue_role_link(Role::Operator, "server")
            .await
            .unwrap();
        accounts
            .authz()
            .spend_role_link(&token, &me.id)
            .await
            .unwrap();
        assert!(
            accounts
                .authz()
                .revoke(&me.id, Role::Operator.authz_id(), &me.id)
                .await
                .unwrap()
        );
        assert!(
            !accounts
                .authz()
                .revoke(&me.id, Role::Operator.authz_id(), &me.id)
                .await
                .unwrap(),
            "removed once"
        );
        assert!(accounts.authz().role_holders().await.unwrap().is_empty());
    }
}
