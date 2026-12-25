//! Step-up for a person's own passkeys (`stepup/mod.rs`, ADR 0020 point 6): a secured account adds
//! a passkey only from a session that signed in or confirmed its password within the last few
//! minutes; the password confirmed must be its own; a passkey is removed but never the last way
//! the account signs in; each change is on the account's chain; the built-in account steps up and
//! adds one as every account does; and a confirm is held to the password sign-in's limit, per
//! account and per address, a refused one opening nothing. On the test Postgres.

use super::*;
use crate::engine::store::testing::{self, TestStore};
use crate::identity::accounts::{
    Ceremony,
    passkey::{Alg, NewCredential},
};

const ADA: &str = "acct_adaaaaaaaaaaaaaaaaaaaaaaaa";
const BEA: &str = "acct_beaaaaaaaaaaaaaaaaaaaaaaaa";
const PASSWORD: &str = "a long enough password for ada";
/// Where the tries come from, as the confirm's handler reads it (`client_address`).
const HERE: std::net::IpAddr = std::net::IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 7));
const THERE: std::net::IpAddr = std::net::IpAddr::V4(std::net::Ipv4Addr::new(198, 51, 100, 9));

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
            .confirm_password(ADA, &old, "not ada's password", HERE)
            .await;
        assert_eq!(wrong.unwrap_err().code, "wrong_password");
        assert!(!accounts.stepped_up(ADA, &old).await.unwrap());
        let bea = accounts.open_session(BEA, None).await.unwrap();
        let elsewhere = accounts.confirm_password(ADA, &bea, PASSWORD, HERE).await;
        assert_eq!(elsewhere.unwrap_err().code, "sign_in_required");

        accounts
            .confirm_password(ADA, &old, PASSWORD, HERE)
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
            .confirm_password(BEA, &old, "anything at all", HERE)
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
async fn the_built_in_account_steps_up_and_adds_a_passkey_as_every_account_does() {
    for (_store, accounts) in stores().await {
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        let password = "correct horse battery staple";
        let builtin = accounts.claim_builtin(&code, password).await.unwrap();
        let then = now_secs() - STEP_UP_SECS - 60;
        let old = accounts
            .open_session_at(&builtin.id, None, [3; 32], then)
            .await
            .unwrap();
        let add = |id: u8, session: String| {
            let accounts = &accounts;
            let builtin = builtin.id.clone();
            async move {
                accounts
                    .add_passkey_signed_in(
                        &builtin,
                        &credential(accounts, &builtin, id),
                        "phone",
                        &session,
                    )
                    .await
            }
        };
        assert_eq!(
            add(9, old.clone()).await.unwrap_err().code,
            "step_up_required"
        );
        accounts
            .confirm_password(&builtin.id, &old, password, HERE)
            .await
            .unwrap();
        add(9, old.clone()).await.unwrap();
        assert_eq!(accounts.passkeys_seen(&builtin.id).await.unwrap().len(), 1);
        // Its password is still another way in, so the passkey may go again.
        assert!(
            accounts
                .remove_passkey(&builtin.id, &[9; 16])
                .await
                .unwrap()
        );
    }
}

#[tokio::test]
async fn a_confirm_is_held_to_the_sign_in_limit_per_account_and_per_address() {
    for (_store, accounts) in stores().await {
        accounts
            .set_password_for_email(ADA, "ada@example.com", PASSWORD)
            .await
            .unwrap();
        accounts
            .set_password_for_email(BEA, "bea@example.com", PASSWORD)
            .await
            .unwrap();
        let then = now_secs() - STEP_UP_SECS - 60;
        let ada = accounts
            .open_session_at(ADA, None, [4; 32], then)
            .await
            .unwrap();
        let bea = accounts
            .open_session_at(BEA, None, [5; 32], then)
            .await
            .unwrap();
        // A wrong confirm counts against the account's login and the address, as a sign-in does.
        let wrong = accounts.confirm_password(ADA, &ada, "not it", HERE).await;
        assert_eq!(wrong.unwrap_err().code, "wrong_password");
        let counted = |key: &str| {
            accounts
                .password_failures
                .lock()
                .unwrap()
                .get(key)
                .map_or(0, Vec::len)
        };
        assert_eq!(counted("ada@example.com"), 1);
        assert_eq!(counted(&confirm_address(HERE)), 1);
        // The sign-in's limit reached for Ada's login: even her right password from elsewhere is
        // refused unchecked, the session stays as it was, and a sign-in is refused alike.
        let now = now_secs();
        accounts
            .password_failures
            .lock()
            .unwrap()
            .insert("ada@example.com".into(), vec![now; 10]);
        let refused = accounts.confirm_password(ADA, &ada, PASSWORD, THERE).await;
        assert_eq!(refused.unwrap_err().code, "slow_down");
        assert!(
            !accounts.stepped_up(ADA, &ada).await.unwrap(),
            "nothing opened"
        );
        assert_eq!(
            accounts
                .sign_in_password("ada@example.com", PASSWORD)
                .await
                .unwrap_err()
                .code,
            "slow_down"
        );
        // The limit reached for an address: another account confirming from it waits too, and
        // from another address it confirms.
        accounts
            .password_failures
            .lock()
            .unwrap()
            .insert(confirm_address(HERE), vec![now; 10]);
        let from_here = accounts.confirm_password(BEA, &bea, PASSWORD, HERE).await;
        assert_eq!(from_here.unwrap_err().code, "slow_down");
        assert!(
            !accounts.stepped_up(BEA, &bea).await.unwrap(),
            "nothing opened"
        );
        accounts
            .confirm_password(BEA, &bea, PASSWORD, THERE)
            .await
            .unwrap();
        assert!(accounts.stepped_up(BEA, &bea).await.unwrap());
    }
}
