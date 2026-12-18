//! Recovery codes on Postgres (`recovery/mod.rs`): the claim gives the built-in account ten;
//! each signs in once, read back leniently; a new set voids the old; a wrong code and an unknown
//! account answer alike, and too many failures make it wait.

use super::*;
use crate::store::testing;

const PASSWORD: &str = "correct horse battery";

async fn claimed(accounts: &Accounts) -> Vec<String> {
    let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
    let claimed = accounts
        .claim(&code, Some("Jesse"), Some(PASSWORD))
        .await
        .unwrap();
    claimed.recovery_codes
}

#[tokio::test]
async fn the_claim_gives_the_built_in_account_ten_codes_each_signing_in_once() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let codes = claimed(&accounts).await;
        assert_eq!(codes.len(), COUNT);
        let distinct: std::collections::BTreeSet<&String> = codes.iter().collect();
        assert_eq!(distinct.len(), COUNT);
        for code in &codes {
            assert_eq!(code.len(), 19, "{code}: XXXX-XXXX-XXXX-XXXX");
            assert!(crockford_normalized(code, CODE_CHARS).is_some(), "{code}");
        }
        let builtin = accounts.sign_in_password("admin", PASSWORD).await.unwrap();
        assert_eq!(
            accounts.recovery_codes_left(&builtin.id).await.unwrap(),
            COUNT
        );

        let signed = accounts.sign_in_recovery("admin", &codes[0]).await.unwrap();
        assert_eq!(signed.id, builtin.id);
        let again = accounts.sign_in_recovery("admin", &codes[0]).await;
        assert_eq!(again.unwrap_err().code, "recovery_wrong", "used once");

        // Typed back in lower case without dashes: the same code.
        let typed = codes[1].to_lowercase().replace('-', "");
        assert_eq!(
            accounts.sign_in_recovery("admin", &typed).await.unwrap().id,
            builtin.id
        );
        assert_eq!(
            accounts.recovery_codes_left(&builtin.id).await.unwrap(),
            COUNT - 2
        );

        // A new set voids every code of the old one.
        let fresh = accounts.issue_recovery_codes(&builtin.id).await.unwrap();
        assert_eq!(fresh.len(), COUNT);
        let old = accounts.sign_in_recovery("admin", &codes[2]).await;
        assert_eq!(old.unwrap_err().code, "recovery_wrong");
        assert_eq!(
            accounts
                .sign_in_recovery("admin", &fresh[0])
                .await
                .unwrap()
                .id,
            builtin.id
        );
    }
}

#[tokio::test]
async fn a_wrong_code_and_an_unknown_account_answer_alike_and_too_many_wait() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let codes = claimed(&accounts).await;
        let nobody = accounts.sign_in_recovery("nobody", &codes[0]).await;
        assert_eq!(nobody.unwrap_err().code, "recovery_wrong");
        let garbled = accounts.sign_in_recovery("admin", "not a code").await;
        assert_eq!(garbled.unwrap_err().code, "recovery_wrong");
        for _ in 0..10 {
            let wrong = accounts
                .sign_in_recovery("admin", "0000-0000-0000-0000")
                .await;
            assert!(wrong.is_err());
        }
        let waiting = accounts.sign_in_recovery("admin", &codes[0]).await;
        assert_eq!(
            waiting.unwrap_err().code,
            "slow_down",
            "even a right code waits now"
        );
    }
}
