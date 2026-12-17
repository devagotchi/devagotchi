//! The built-in account (`builtin/mod.rs`): a hosted hub's claim makes it once, beside the
//! founder's own account, with the username `admin`, the operator role and a password that
//! signs in by that username.

use super::*;
use crate::store::testing;

const PASSWORD: &str = "correct horse battery";

#[tokio::test]
async fn a_claim_with_its_password_makes_the_built_in_account_once_beside_the_owner() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        let claimed = accounts
            .claim(&code, Some("Jesse"), Some(PASSWORD))
            .await
            .unwrap();
        let builtin = claimed.builtin.expect("the claim made it");
        assert!(
            claimed.owner.owner,
            "the founder's own account owns the hub"
        );
        assert_ne!(builtin, claimed.owner.id);
        assert!(accounts.is_builtin(&builtin).await.unwrap());
        assert!(!accounts.is_builtin(&claimed.owner.id).await.unwrap());

        // It signs in by its username and its password, and nothing else.
        let signed = accounts.sign_in_password("Admin", PASSWORD).await.unwrap();
        assert_eq!(signed.id, builtin);
        assert_eq!(signed.name, NAME);
        let wrong = accounts
            .sign_in_password(USERNAME, "not its password")
            .await;
        assert_eq!(wrong.unwrap_err().code, "password_wrong");

        // It holds the operator role, given by the claim.
        let holders = accounts.role_holders().await.unwrap();
        assert!(
            holders.iter().any(|holder| holder.account == builtin
                && holder.role == super::super::roles::Role::Operator
                && holder.granted_by == "claim"),
            "{holders:?}"
        );

        // The same code claims again (a closed tab): still one, with its first password.
        let again = accounts
            .claim(&code, None, Some("another password"))
            .await
            .unwrap();
        assert_eq!(again.builtin, None, "one per hub");
        let first = accounts.sign_in_password(USERNAME, PASSWORD).await.unwrap();
        assert_eq!(first.id, builtin);
    }
}

#[tokio::test]
async fn a_claim_without_its_password_makes_none_and_a_short_one_makes_nothing() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        let short = accounts.claim(&code, None, Some("short")).await;
        assert_eq!(short.unwrap_err().code, "password_short");
        assert!(
            accounts.owner().await.unwrap().is_none(),
            "a refused claim makes nothing"
        );

        let claimed = accounts.claim(&code, None, None).await.unwrap();
        assert_eq!(claimed.builtin, None);
        let nobody = accounts.sign_in_password(USERNAME, PASSWORD).await;
        assert_eq!(nobody.unwrap_err().code, "password_wrong");
    }
}
