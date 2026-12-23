//! Step-up for a person's own passkeys (`stepup/mod.rs`, ADR 0020 point 6): a secured account adds
//! a passkey only from a session that signed in or confirmed its password within the last few
//! minutes; the password confirmed must be its own; a passkey is removed but never the last way
//! the account signs in; each change is on the account's chain; the built-in account does
//! neither. On the test Postgres.

use super::*;
use crate::identity::accounts::{
    Ceremony,
    passkey::{Alg, NewCredential},
};
use crate::store::testing::{self, TestStore};

const ADA: &str = "acct_adaaaaaaaaaaaaaaaaaaaaaaaa";
const BEA: &str = "acct_beaaaaaaaaaaaaaaaaaaaaaaaa";
const PASSWORD: &str = "a long enough password for ada";

async fn stores() -> Vec<(TestStore, Accounts)> {
    let mut out = Vec::new();
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        accounts.create(ADA, "Ada", false).await.unwrap();
        accounts.create(BEA, "Bea", false).await.unwrap();
        out.push((store, accounts));
    }
    out
}

/// A credential as `verify_registration` returns it, for a register challenge made now.
fn credential(accounts: &Accounts, account: &str, id: u8) -> NewCredential {
    NewCredential {
        id: vec![id; 16],
        public_key: vec![0x30, id],
        alg: Alg::Es256,
        sign_count: 0,
        backup_eligible: true,
        challenge: accounts.challenge(Ceremony::Register, Some(account)),
    }
}

/// `account`'s tenant's latest steps, as `(event, detail)`.
async fn chain(accounts: &Accounts, account: &str) -> Vec<(String, String)> {
    let tenant = accounts.get(account).await.unwrap().unwrap().tenant;
    accounts
        .events(&tenant, 50)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.event, event.detail))
        .collect()
}

#[tokio::test]
async fn a_secured_account_adds_a_passkey_only_from_a_session_that_stepped_up() {
    for (_store, accounts) in stores().await {
        accounts
            .set_password_for_email(ADA, "ada@example.com", PASSWORD)
            .await
            .unwrap();
        // A session opened a while ago, never confirmed since.
        let then = now_secs() - STEP_UP_SECS - 60;
        let old = accounts
            .open_session_at(ADA, None, [1; 32], then)
            .await
            .unwrap();
        assert!(!accounts.stepped_up(ADA, &old).await.unwrap());
        let refused = accounts
            .add_passkey_signed_in(ADA, &credential(&accounts, ADA, 1), "phone", &old)
            .await
            .unwrap_err();
        assert_eq!(refused.code, "step_up_required");
        assert!(accounts.passkeys_seen(ADA).await.unwrap().is_empty());

        // Only its own password confirms it, and only in a session of its own.
        let wrong = accounts
            .confirm_password(ADA, &old, "not ada's password")
            .await;
        assert_eq!(wrong.unwrap_err().code, "wrong_password");
        assert!(!accounts.stepped_up(ADA, &old).await.unwrap());
        let bea = accounts.open_session(BEA, None).await.unwrap();
        let elsewhere = accounts.confirm_password(ADA, &bea, PASSWORD).await;
        assert_eq!(elsewhere.unwrap_err().code, "sign_in_required");

        accounts
            .confirm_password(ADA, &old, PASSWORD)
            .await
            .unwrap();
        assert!(accounts.stepped_up(ADA, &old).await.unwrap());
        accounts
            .add_passkey_signed_in(ADA, &credential(&accounts, ADA, 1), "phone", &old)
            .await
            .unwrap();
        let seen = accounts.passkeys_seen(ADA).await.unwrap();
        assert_eq!(seen.len(), 1);
        assert_eq!(
            (seen[0].id.as_slice(), seen[0].label.as_str()),
            (&[1u8; 16][..], "phone")
        );
        assert!(
            chain(&accounts, ADA)
                .await
                .contains(&("passkey.added".into(), "phone".into())),
            "on the account's chain"
        );

        // A sign-in just now counts as a credential just proved.
        let fresh = accounts.open_session(ADA, None).await.unwrap();
        assert!(accounts.stepped_up(ADA, &fresh).await.unwrap());
        // Another account's session is never Ada's.
        assert!(!accounts.stepped_up(ADA, &bea).await.unwrap());
    }
}

#[tokio::test]
async fn an_account_without_a_password_signs_in_again_to_step_up() {
    for (_store, accounts) in stores().await {
        let then = now_secs() - STEP_UP_SECS - 60;
        let old = accounts
            .open_session_at(BEA, None, [2; 32], then)
            .await
            .unwrap();
        let refused = accounts
            .confirm_password(BEA, &old, "anything at all")
            .await;
        assert_eq!(refused.unwrap_err().code, "no_password");
        assert!(!accounts.stepped_up(BEA, &old).await.unwrap());
    }
}

#[tokio::test]
async fn a_passkey_is_removed_but_never_the_last_way_the_account_signs_in() {
    for (_store, accounts) in stores().await {
        for (id, label) in [(1, "phone"), (2, "laptop")] {
            accounts
                .store_passkey(
                    BEA,
                    &credential(&accounts, BEA, id),
                    label,
                    None,
                    now_secs(),
                )
                .await
                .unwrap();
        }
        assert!(
            !accounts.remove_passkey(ADA, &[1; 16]).await.unwrap(),
            "not Ada's"
        );
        assert!(accounts.remove_passkey(BEA, &[1; 16]).await.unwrap());
        assert!(
            chain(&accounts, BEA)
                .await
                .contains(&("passkey.removed".into(), "phone".into()))
        );
        // The laptop's passkey is all that signs Bea in: it stays.
        let last = accounts.remove_passkey(BEA, &[2; 16]).await.unwrap_err();
        assert_eq!(last.code, "last_sign_in");
        assert_eq!(accounts.passkeys_seen(BEA).await.unwrap().len(), 1);
        // With a password beside it, it may go.
        accounts
            .set_password_for_email(BEA, "bea@example.com", PASSWORD)
            .await
            .unwrap();
        assert!(accounts.remove_passkey(BEA, &[2; 16]).await.unwrap());
        assert!(accounts.passkeys_seen(BEA).await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn the_built_in_account_neither_confirms_nor_adds_a_passkey() {
    for (_store, accounts) in stores().await {
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        let builtin = accounts
            .claim_builtin(&code, "correct horse battery staple")
            .await
            .unwrap();
        let session = accounts.open_session(&builtin.id, None).await.unwrap();
        let confirm = accounts
            .confirm_password(&builtin.id, &session, "correct horse battery staple")
            .await;
        assert_eq!(confirm.unwrap_err().code, "builtin_account");
        let add = accounts
            .add_passkey_signed_in(
                &builtin.id,
                &credential(&accounts, &builtin.id, 9),
                "phone",
                &session,
            )
            .await;
        assert_eq!(add.unwrap_err().code, "builtin_account");
        assert!(
            accounts
                .passkeys_seen(&builtin.id)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
