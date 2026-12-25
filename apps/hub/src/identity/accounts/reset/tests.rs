//! Password reset by email (`reset/mod.rs`): who a request reaches (never the built-in account),
//! the link's half hour and single use, the new password held to the rules, every session ended.

use super::*;
use crate::engine::store::testing;

const OLD: &str = "a long and unusual passphrase";
const NEW: &str = "the harbour lights at dawn";

async fn with_account(store: &testing::TestStore) -> (Accounts, Account) {
    let accounts = Accounts::open(store.store.clone()).await.unwrap();
    let account = accounts.create("reset-ada", "Ada", false).await.unwrap();
    accounts
        .set_password_for_email(&account.id, "ada@example.com", OLD)
        .await
        .unwrap();
    (accounts, account)
}

#[tokio::test]
async fn a_reset_reaches_the_account_by_its_address_and_sets_a_new_password_once() {
    for store in testing::stores().await {
        let (accounts, account) = with_account(&store).await;
        assert_eq!(
            accounts.reset_target("nobody@example.com").await.unwrap(),
            None
        );
        assert_eq!(accounts.reset_target("not an address").await.unwrap(), None);
        let target = accounts
            .reset_target("ADA@example.com")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(target.account, account.id);
        assert_eq!(target.email, "ada@example.com");
        let session = accounts.open_session(&account.id, None).await.unwrap();

        let first = accounts.issue_reset(&target).await.unwrap();
        let second = accounts.issue_reset(&target).await.unwrap();
        let superseded = accounts.reset_password(&first, None, NEW).await;
        assert_eq!(
            superseded.unwrap_err().code,
            "invalid_link",
            "a newer link supersedes it"
        );
        let weak = accounts.reset_password(&second, None, "password1").await;
        assert_eq!(weak.unwrap_err().code, "password_weak");
        let named = accounts
            .reset_password(&second, None, "ada-and-the-engine")
            .await;
        assert_eq!(
            named.unwrap_err().code,
            "password_weak",
            "not made of the address"
        );

        accounts.reset_password(&second, None, NEW).await.unwrap();
        assert!(
            accounts.session(&session).await.unwrap().is_none(),
            "every session ends"
        );
        let old = accounts.sign_in_password("ada@example.com", OLD).await;
        assert_eq!(old.unwrap_err().code, "password_wrong");
        accounts
            .sign_in_password("ada@example.com", NEW)
            .await
            .unwrap();
        let again = accounts
            .reset_password(&second, None, "another long passphrase")
            .await;
        assert_eq!(again.unwrap_err().code, "invalid_link", "once");
    }
}

#[tokio::test]
async fn a_link_lives_half_an_hour() {
    for store in testing::stores().await {
        let (accounts, _) = with_account(&store).await;
        let target = accounts
            .reset_target("ada@example.com")
            .await
            .unwrap()
            .unwrap();
        let token = accounts.issue_reset(&target).await.unwrap();
        let now = crate::engine::system::now_secs();
        let live = accounts
            .check_link_at(LinkPurpose::PasswordReset, &token, now + RESET_TTL_SECS - 5)
            .await;
        assert!(live.is_ok());
        let gone = accounts
            .check_link_at(LinkPurpose::PasswordReset, &token, now + RESET_TTL_SECS + 1)
            .await;
        assert_eq!(gone.unwrap_err().code, "invalid_link");
        // An owner's link is not a reset link, nor the other way round.
        let wrong = accounts.check_link(LinkPurpose::Owner, &token).await;
        assert_eq!(wrong.unwrap_err().code, "invalid_link");
    }
}

#[tokio::test]
async fn the_built_in_account_is_never_reset_by_email() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        accounts
            .claim_builtin(&code, "correct horse battery staple")
            .await
            .unwrap();
        assert_eq!(accounts.reset_target("admin").await.unwrap(), None);
        assert_eq!(
            accounts
                .reset_target(super::super::builtin::LOGIN)
                .await
                .unwrap(),
            None
        );
    }
}
