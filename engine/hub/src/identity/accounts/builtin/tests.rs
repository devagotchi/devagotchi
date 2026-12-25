//! The built-in account (`builtin/mod.rs`, ADR 0020): the claim makes it once with the password
//! chosen on the claim page, with the username `admin` and the Admin role; it signs in by that
//! username; its password is reset only from the server; each sign-in to it is recorded.

use super::*;
use crate::store::testing;

const PASSWORD: &str = "correct horse battery staple";

async fn fresh(store: &testing::TestStore) -> (Accounts, String) {
    let accounts = Accounts::open(store.store.clone()).await.unwrap();
    let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
    (accounts, code)
}

#[tokio::test]
async fn the_claim_makes_the_built_in_account_once_and_spends_the_code() {
    for store in testing::stores().await {
        let (accounts, code) = fresh(&store).await;
        assert!(!accounts.claimed().await.unwrap());
        let made = accounts.claim_builtin(&code, PASSWORD).await.unwrap();
        assert!(
            !made.owner,
            "the person's own master account owns the hub, not this one"
        );
        assert_eq!(made.name, NAME);
        assert!(accounts.is_builtin(&made.id).await.unwrap());
        assert!(
            accounts.claimed().await.unwrap(),
            "made, the hub is claimed"
        );

        // It signs in by its username, any case, and its password, and by nothing else.
        let signed = accounts.sign_in_password("Admin", PASSWORD).await.unwrap();
        assert_eq!(signed.id, made.id);
        let wrong = accounts
            .sign_in_password(USERNAME, "not its password")
            .await;
        assert_eq!(wrong.unwrap_err().code, "password_wrong");

        // It holds the Admin role, given by the claim.
        let holders = accounts.authz().role_holders().await.unwrap();
        assert!(
            holders.iter().any(|holder| holder.account == made.id
                && holder.role == crate::authz::links::Role::Operator
                && holder.granted_by == "claim"),
            "{holders:?}"
        );

        // The code worked once: the same code claims nothing more, and no new code is issued.
        let again = accounts
            .claim_builtin(&code, "another long password here")
            .await;
        assert_eq!(again.unwrap_err().code, "claimed");
        assert!(accounts.issue_claim_code().await.unwrap().is_none());
    }
}

#[tokio::test]
async fn a_weak_or_short_password_or_a_wrong_code_makes_nothing() {
    for store in testing::stores().await {
        let (accounts, code) = fresh(&store).await;
        let short = accounts.claim_builtin(&code, "short").await;
        assert_eq!(short.unwrap_err().code, "password_short");
        let common = accounts.claim_builtin(&code, "password123").await;
        assert_eq!(common.unwrap_err().code, "password_weak");
        let named = accounts.claim_builtin(&code, "admin-is-my-password").await;
        assert_eq!(named.unwrap_err().code, "password_weak");
        let wrong = accounts
            .claim_builtin("0000-0000-0000-0000-0000-0000", PASSWORD)
            .await;
        assert_eq!(wrong.unwrap_err().code, "wrong_code");
        assert_eq!(accounts.builtin_id().await.unwrap(), None);
        assert!(!accounts.claimed().await.unwrap(), "nothing was claimed");
        // The live code still works after all of that.
        accounts.claim_builtin(&code, PASSWORD).await.unwrap();
    }
}

#[tokio::test]
async fn its_password_is_reset_from_the_server_and_its_sessions_end() {
    for store in testing::stores().await {
        let (accounts, code) = fresh(&store).await;
        let none = accounts.reset_builtin("a brand new long password").await;
        assert_eq!(none.unwrap_err().code, "no_builtin");
        let made = accounts.claim_builtin(&code, PASSWORD).await.unwrap();
        let session = accounts.open_session(&made.id, None).await.unwrap();
        assert!(accounts.session(&session).await.unwrap().is_some());

        let weak = accounts.reset_builtin("password1").await;
        assert_eq!(weak.unwrap_err().code, "password_weak");
        let id = accounts
            .reset_builtin("a brand new long password")
            .await
            .unwrap();
        assert_eq!(id, made.id);
        assert!(
            accounts.session(&session).await.unwrap().is_none(),
            "its sessions end"
        );
        let old = accounts.sign_in_password(USERNAME, PASSWORD).await;
        assert_eq!(old.unwrap_err().code, "password_wrong");
        accounts
            .sign_in_password(USERNAME, "a brand new long password")
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn each_sign_in_to_it_is_recorded_for_cloud_admin_newest_first() {
    for store in testing::stores().await {
        let (accounts, code) = fresh(&store).await;
        assert_eq!(accounts.builtin_view(10).await.unwrap(), None);
        let made = accounts.claim_builtin(&code, PASSWORD).await.unwrap();
        accounts
            .note_builtin_sign_in(&made.id, "claim")
            .await
            .unwrap();
        accounts
            .note_builtin_sign_in(&made.id, "sign-in page")
            .await
            .unwrap();
        let view = accounts.builtin_view(10).await.unwrap().unwrap();
        assert_eq!(view.id, made.id);
        assert_eq!(view.sign_ins.len(), 2);
        assert!(view.sign_ins[0] >= view.sign_ins[1]);
        let one = accounts.builtin_view(1).await.unwrap().unwrap();
        assert_eq!(one.sign_ins.len(), 1);
    }
}

#[tokio::test]
async fn nobody_else_takes_its_username() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let refused = super::super::profile::check_username("admin").unwrap_err();
        assert_eq!(refused.code, "username_reserved");
        // A sign-in by it on a hub with no built-in account reaches nobody.
        let nobody = accounts.sign_in_password(USERNAME, PASSWORD).await;
        assert_eq!(nobody.unwrap_err().code, "password_wrong");
    }
}
