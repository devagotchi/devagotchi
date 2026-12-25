use super::*;
use crate::{
    engine::store::testing,
    identity::accounts::{Alg, Ceremony, LinkPurpose, NewCredential},
};

mod mail;

const NOW: u64 = 1_800_000_000;

async fn stores() -> Vec<(testing::TestStore, Accounts)> {
    let mut out = Vec::new();
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        out.push((store, accounts));
    }
    out
}

/// A passkey for `account` as `verify_registration` hands it over, against a challenge
/// made now.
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

async fn issue(accounts: &Accounts, seed: u8, now: u64) -> ClaimCode {
    accounts
        .issue_claim_code_at([seed; CODE_BYTES], now)
        .await
        .unwrap()
        .expect("an unclaimed hub prints a code")
}

/// The built-in account's password every claim here chooses.
const PASSWORD: &str = "correct horse battery staple";

async fn claim(accounts: &Accounts, code: &str, now: u64) -> BridgeResult<Account> {
    accounts.claim_builtin_at(code, PASSWORD, now).await
}

async fn rows(accounts: &Accounts) -> i64 {
    sqlx::query("SELECT COUNT(*) FROM auth_claim_codes")
        .fetch_one(accounts.store().admin())
        .await
        .unwrap()
        .try_get::<i64, _>(0)
        .unwrap()
}

#[test]
fn codes_are_crockford_base32_in_groups_and_read_leniently() {
    let code = encode([0; CODE_BYTES]);
    assert_eq!(code, "0000-0000-0000-0000-0000-0000");
    let code = encode([0xff; CODE_BYTES]);
    assert_eq!(code, "ZZZZ-ZZZZ-ZZZZ-ZZZZ-ZZZZ-ZZZZ");
    let code = encode(*b"devagotchi-hub!");
    assert_eq!(code.len(), 29);
    let plain = code.replace('-', "");
    assert_eq!(normalize(&code).as_deref(), Some(plain.as_str()));
    // Lower case, spaces for dashes, none at all, and the letters people mistake.
    assert_eq!(
        normalize(&code.to_lowercase()).as_deref(),
        Some(plain.as_str())
    );
    assert_eq!(
        normalize(&code.replace('-', " ")).as_deref(),
        Some(plain.as_str())
    );
    assert_eq!(
        normalize("oooo-iiii-llll-0000-1111-2222").as_deref(),
        Some("000011111111000011112222")
    );
    for bad in [
        "",
        "0000-0000-0000-0000-0000-000",
        "0000-0000-0000-0000-0000-00000",
        "UUUU-0000-0000-0000-0000-0000",
        "0000-0000-0000-0000-0000-000é",
        "0000_0000_0000_0000_0000_0000",
    ] {
        assert_eq!(normalize(bad), None, "{bad:?}");
    }
}

#[test]
fn a_claim_code_never_prints_itself() {
    let code = ClaimCode {
        code: "SECRET".into(),
        expires_at: NOW,
    };
    assert!(!format!("{code:?}").contains("SECRET"));
}

#[tokio::test]
async fn the_code_lives_one_hour_and_claims_the_hub_once() {
    for (_store, accounts) in stores().await {
        assert!(!accounts.claimed().await.unwrap());
        let printed = issue(&accounts, 1, NOW).await;
        assert_eq!(printed.expires_at, NOW + 3600, "one hour (ADR 0020)");
        assert_eq!(rows(&accounts).await, 1);

        assert_eq!(
            claim(&accounts, &encode([2; CODE_BYTES]), NOW)
                .await
                .unwrap_err()
                .code,
            "wrong_code"
        );
        assert_eq!(
            claim(&accounts, "not a code", NOW).await.unwrap_err().code,
            "wrong_code"
        );
        assert!(
            accounts.builtin_id().await.unwrap().is_none(),
            "a wrong code makes nothing"
        );

        // Typed back in lower case with spaces: still the code. It is spent at once.
        let typed = printed.code.to_lowercase().replace('-', " ");
        let made = claim(&accounts, &typed, NOW).await.unwrap();
        assert!(accounts.is_builtin(&made.id).await.unwrap());
        assert!(accounts.claimed().await.unwrap());
        assert_eq!(rows(&accounts).await, 0);
        assert!(
            accounts
                .issue_claim_code_at([3; CODE_BYTES], NOW)
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(
            claim(&accounts, &printed.code, NOW + 120)
                .await
                .unwrap_err()
                .code,
            "claimed"
        );
    }
}

#[tokio::test]
async fn only_the_newest_unexpired_code_works() {
    for (_store, accounts) in stores().await {
        let old = issue(&accounts, 1, NOW).await;
        let new = issue(&accounts, 2, NOW + 10).await;
        assert_eq!(rows(&accounts).await, 1);
        assert_eq!(
            claim(&accounts, &old.code, NOW + 20)
                .await
                .unwrap_err()
                .code,
            "wrong_code"
        );
        assert_eq!(
            claim(&accounts, &new.code, new.expires_at)
                .await
                .unwrap_err()
                .code,
            "wrong_code",
            "a code stops working when it expires"
        );
        assert!(
            claim(&accounts, &new.code, new.expires_at - 1)
                .await
                .is_ok()
        );
    }
}

#[tokio::test]
async fn the_lifetime_is_the_configs() {
    for (store, _) in stores().await {
        let accounts = Accounts::open(store.store.clone())
            .await
            .unwrap()
            .with_tokens(crate::engine::config::TokenConfig {
                claim_secs: 600,
                ..Default::default()
            });
        assert_eq!(issue(&accounts, 1, NOW).await.expires_at, NOW + 600);
    }
}

#[tokio::test]
async fn an_owner_made_on_the_host_without_a_sign_in_leaves_the_hub_claimable() {
    // `devagotchi hub owner` made the owner, and nobody used its link: the hub is still
    // claimed with its code, and the master account fills that owner in (`signup`).
    for (_store, accounts) in stores().await {
        let made = accounts.ensure_owner(None, "Jesse", [5; 16]).await.unwrap();
        assert!(!accounts.claimed().await.unwrap());
        let code = issue(&accounts, 1, NOW).await.code;
        claim(&accounts, &code, NOW).await.unwrap();
        assert_eq!(accounts.owner().await.unwrap().unwrap().id, made.id);
    }
}

#[tokio::test]
async fn what_cannot_be_a_code_is_refused_before_any_write() {
    for (_store, accounts) in stores().await {
        issue(&accounts, 1, NOW).await;
        for bad in ["", "x", "0000-0000"] {
            let refused = claim(&accounts, bad, NOW).await.unwrap_err();
            assert_eq!(refused.code, "wrong_code", "{bad:?}");
        }
    }
}

#[tokio::test]
async fn a_passkey_through_the_owner_command_also_ends_the_code() {
    // `devagotchi hub owner` on the host is the other way to make the first passkey.
    for (_store, accounts) in stores().await {
        let code = issue(&accounts, 1, NOW).await.code;
        let owner = accounts.ensure_owner(None, "Owner", [5; 16]).await.unwrap();
        let link = accounts
            .issue_link(LinkPurpose::Owner, &owner.id)
            .await
            .unwrap();
        let key = credential(&accounts, &owner.id, 1);
        accounts
            .register_with_link(&owner.id, &key, "laptop", LinkPurpose::Owner, &link)
            .await
            .unwrap();
        assert_eq!(rows(&accounts).await, 0);
        assert_eq!(
            claim(&accounts, &code, NOW).await.unwrap_err().code,
            "claimed"
        );
    }
}

/// The link the installer handed over still works after a restart or a redeploy: each start
/// prints the kept code while it is the live one, a new one only when it is missing, past its
/// time or replaced, `--new` replaces it, and a claimed hub keeps none (POA&M 86).
#[tokio::test]
async fn a_restart_prints_the_same_live_link_until_it_is_used_or_expires() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);

        let first = accounts
            .live_claim_code_at(&kept, [1; CODE_BYTES], NOW)
            .await
            .unwrap()
            .unwrap();
        assert!(first.new, "the first start makes a code");
        assert!(kept.exists());
        let again = accounts
            .live_claim_code_at(&kept, [2; CODE_BYTES], NOW + 60)
            .await
            .unwrap()
            .unwrap();
        assert!(!again.new, "a restart prints the same code");
        assert_eq!(again.claim.code, first.claim.code);
        assert_eq!(again.claim.expires_at, first.claim.expires_at);

        // Past its time, a new one; a file someone replaced the live code behind, a new one.
        let later = first.claim.expires_at + 1;
        let expired = accounts
            .live_claim_code_at(&kept, [3; CODE_BYTES], later)
            .await
            .unwrap()
            .unwrap();
        assert!(expired.new);
        assert_ne!(expired.claim.code, first.claim.code);
        let replaced = issue(&accounts, 4, later).await;
        let after = accounts
            .live_claim_code_at(&kept, [5; CODE_BYTES], later + 1)
            .await
            .unwrap()
            .unwrap();
        assert!(after.new, "the kept code is no longer the live one");
        assert_ne!(after.claim.code, replaced.code);
        assert!(
            claim(&accounts, &replaced.code, later + 1).await.is_err(),
            "only the newest code works"
        );

        // --new replaces the live one.
        let renewed = accounts
            .new_claim_code_at(&kept, [6; CODE_BYTES], later + 2)
            .await
            .unwrap()
            .unwrap();
        assert!(renewed.new);
        assert!(
            claim(&accounts, &after.claim.code, later + 2)
                .await
                .is_err()
        );

        // A file that does not read as a code is replaced.
        std::fs::remove_file(&kept).unwrap();
        crate::engine::store::write_private(&kept, b"not a code\nsoon\n").unwrap();
        let fixed = accounts
            .live_claim_code_at(&kept, [7; CODE_BYTES], later + 3)
            .await
            .unwrap()
            .unwrap();
        assert!(fixed.new);

        // Claimed: the hub keeps no code.
        claim(&accounts, &fixed.claim.code, later + 3)
            .await
            .unwrap();
        assert!(
            accounts
                .live_claim_code_at(&kept, [8; CODE_BYTES], later + 4)
                .await
                .unwrap()
                .is_none()
        );
        assert!(!kept.exists(), "a claimed hub keeps no code");
    }
}
