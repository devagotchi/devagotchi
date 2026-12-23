//! A fresh claim link by email (ADR 0020, amended 2026-12-23): only to the install's owner address;
//! added beside the live codes, so the link the installing AI pasted keeps working when a stranger
//! asks; each code its own hour, at most three live, claiming with one spends them all, and only the
//! server's `claim-link --new` revokes them; a few an hour from one address and from everyone, each
//! on the home tenant's chain; none once the hub is claimed.

use std::net::IpAddr;

use super::{NOW, claim, issue, rows, stores};
use crate::identity::accounts::{
    Accounts,
    claim::{
        CODE_BYTES, KEPT_FILE,
        service::{LIVE_MAX, MAILED, MAILS_PER_ADDRESS, MAILS_PER_HUB},
    },
    tenants::home_in,
};

const OWNER: &str = "Owner@Example.com";

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

/// `accounts` as an install that named its owner's address.
fn owned_by(accounts: &Accounts, email: &str) {
    let mut live = accounts.live.get();
    live.owner_email = email.to_string();
    accounts.live.replace(live);
}

/// The home tenant.
async fn home(accounts: &Accounts) -> String {
    let mut connection = accounts.store().admin().acquire().await.unwrap();
    match home_in(&mut connection).await {
        Ok(home) => home,
        Err(_) => panic!("the home tenant"),
    }
}

/// The home tenant's chain rows of mailed claim links: their actor and detail.
async fn mailed_rows(accounts: &Accounts) -> Vec<(String, String)> {
    let home = home(accounts).await;
    let mut connection = accounts.store().admin().acquire().await.unwrap();
    sqlx::query_as::<_, (String, String)>(
        "SELECT actor, detail FROM tenancy_events WHERE tenant_id = $1 AND event = $2 ORDER BY seq",
    )
    .bind(home)
    .bind(MAILED)
    .fetch_all(&mut *connection)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_stranger_asking_leaves_the_pasted_link_working() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        owned_by(&accounts, OWNER);
        let pasted = accounts
            .live_claim_code_at(&kept, [1; CODE_BYTES], NOW)
            .await
            .unwrap()
            .unwrap()
            .claim;

        let mailed = accounts
            .mail_claim_code_at(&kept, ip("203.0.113.7"), [2; CODE_BYTES], NOW + 600)
            .await
            .unwrap();
        assert_eq!(
            mailed.to, "owner@example.com",
            "the install's address, as kept"
        );
        assert_eq!(mailed.claim.expires_at, NOW + 600 + 3600, "its own hour");
        assert_ne!(mailed.claim.code, pasted.code);
        assert_eq!(
            rows(&accounts).await,
            2,
            "added, not in place of the pasted one"
        );
        // The server prints the newest link, the one the email carries.
        let printed = accounts
            .live_claim_code_at(&kept, [3; CODE_BYTES], NOW + 601)
            .await
            .unwrap()
            .unwrap();
        assert!(!printed.new, "the mailed code is the kept one");
        assert_eq!(printed.claim.code, mailed.claim.code);

        let rows_now = mailed_rows(&accounts).await;
        assert_eq!(rows_now.len(), 1, "on the home tenant's chain");
        assert_eq!(rows_now[0].0, "claim_page");
        assert!(
            !rows_now[0].1.contains("203.0.113.7") && rows_now[0].1.len() == 32,
            "a keyed tag of the address, never the address: {}",
            rows_now[0].1
        );
        assert!(accounts.chain_intact(&home(&accounts).await).await.unwrap());

        // The pasted link still claims; doing so spends the mailed one too.
        claim(&accounts, &pasted.code, NOW + 700).await.unwrap();
        assert_eq!(rows(&accounts).await, 0, "claiming spends every code");
        assert_eq!(
            claim(&accounts, &mailed.claim.code, NOW + 701)
                .await
                .unwrap_err()
                .code,
            "claimed"
        );
    }
}

#[tokio::test]
async fn each_code_keeps_its_own_hour() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        owned_by(&accounts, OWNER);
        let pasted = issue(&accounts, 1, NOW).await;
        let mailed = accounts
            .mail_claim_code_at(&kept, ip("203.0.113.7"), [2; CODE_BYTES], NOW + 1800)
            .await
            .unwrap();
        // The pasted link's hour is up; the mailed one's is not.
        assert_eq!(
            claim(&accounts, &pasted.code, NOW + 3601)
                .await
                .unwrap_err()
                .code,
            "wrong_code"
        );
        claim(&accounts, &mailed.claim.code, NOW + 3601)
            .await
            .expect("the mailed link works in its own hour");
    }
}

#[tokio::test]
async fn at_most_three_live_then_one_is_already_on_its_way() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        owned_by(&accounts, OWNER);
        // The link the AI pasted expired: nothing is live.
        let mut codes = Vec::new();
        for (n, address) in ["198.51.100.1", "198.51.100.2", "198.51.100.3"]
            .into_iter()
            .enumerate()
        {
            let mailed = accounts
                .mail_claim_code_at(
                    &kept,
                    ip(address),
                    [10 + n as u8; CODE_BYTES],
                    NOW + n as u64,
                )
                .await
                .unwrap();
            codes.push(mailed.claim.code);
        }
        assert_eq!(rows(&accounts).await, LIVE_MAX);
        let newest = std::fs::read_to_string(&kept).unwrap();
        let refused = accounts
            .mail_claim_code_at(&kept, ip("192.0.2.9"), [20; CODE_BYTES], NOW + 10)
            .await
            .err()
            .unwrap();
        assert_eq!(refused.code, "already_sent");
        assert_eq!(rows(&accounts).await, LIVE_MAX, "nothing added");
        assert_eq!(
            std::fs::read_to_string(&kept).unwrap(),
            newest,
            "nothing kept"
        );
        assert_eq!(
            mailed_rows(&accounts).await.len() as i64,
            LIVE_MAX,
            "a refused one is not recorded"
        );
        // Once the first one's hour is up, there is room for another.
        accounts
            .mail_claim_code_at(&kept, ip("192.0.2.9"), [21; CODE_BYTES], NOW + 3600)
            .await
            .expect("the first one expired");
        // Claiming with one of them spends them all.
        claim(&accounts, &codes[2], NOW + 3601).await.unwrap();
        assert_eq!(rows(&accounts).await, 0);
        assert_eq!(
            claim(&accounts, &codes[1], NOW + 3602)
                .await
                .unwrap_err()
                .code,
            "claimed"
        );
    }
}

#[tokio::test]
async fn the_servers_new_link_revokes_every_mailed_one() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        owned_by(&accounts, OWNER);
        let mailed = accounts
            .mail_claim_code_at(&kept, ip("203.0.113.7"), [2; CODE_BYTES], NOW)
            .await
            .unwrap();
        let fresh = accounts
            .new_claim_code_at(&kept, [3; CODE_BYTES], NOW + 1)
            .await
            .unwrap()
            .unwrap()
            .claim;
        assert_eq!(rows(&accounts).await, 1, "only the server's new one");
        assert_eq!(
            claim(&accounts, &mailed.claim.code, NOW + 2)
                .await
                .unwrap_err()
                .code,
            "wrong_code"
        );
        claim(&accounts, &fresh.code, NOW + 2).await.unwrap();
    }
}

#[tokio::test]
async fn without_an_owner_address_nothing_is_mailed_or_added() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        let live = issue(&accounts, 1, NOW).await;
        for none in ["", "not an address", "two@example.com, three@example.com"] {
            owned_by(&accounts, none);
            let refused = accounts
                .mail_claim_code_at(&kept, ip("203.0.113.7"), [2; CODE_BYTES], NOW)
                .await
                .err()
                .unwrap_or_else(|| panic!("{none:?} is no owner address"));
            assert_eq!(refused.code, "no_owner_email");
        }
        assert!(mailed_rows(&accounts).await.is_empty());
        assert!(!kept.exists());
        assert_eq!(rows(&accounts).await, 1);
        claim(&accounts, &live.code, NOW + 1)
            .await
            .expect("the live code still works");
    }
}

#[tokio::test]
async fn a_few_an_hour_from_one_address_and_from_everyone() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        owned_by(&accounts, OWNER);
        let mail = |address: &'static str, seed: u8, at: u64| {
            let (accounts, kept) = (&accounts, kept.clone());
            async move {
                accounts
                    .mail_claim_code_at(&kept, ip(address), [seed; CODE_BYTES], at)
                    .await
            }
        };
        // The server revoking them all (`claim-link --new`) makes room under the live cap; the
        // hourly limits still hold.
        let revoke = |seed: u8, at: u64| {
            let (accounts, kept) = (&accounts, kept.clone());
            async move {
                accounts
                    .new_claim_code_at(&kept, [seed; CODE_BYTES], at)
                    .await
                    .unwrap();
                sqlx::query("DELETE FROM auth_claim_codes")
                    .execute(accounts.store().admin())
                    .await
                    .unwrap();
            }
        };
        let mut seed = 10u8;
        for _ in 0..MAILS_PER_ADDRESS {
            seed += 1;
            mail("198.51.100.1", seed, NOW).await.unwrap();
        }
        revoke(90, NOW + 1).await;
        let refused = mail("198.51.100.1", 99, NOW + 1).await.err().unwrap();
        assert_eq!(refused.code, "rate_limited", "per address");
        // The same address as an IPv4-mapped IPv6 one counts as itself.
        assert_eq!(
            mail("::ffff:198.51.100.1", 98, NOW + 1)
                .await
                .err()
                .unwrap()
                .code,
            "rate_limited"
        );
        // Other addresses until the hub's own limit.
        for n in MAILS_PER_ADDRESS..MAILS_PER_HUB {
            seed += 1;
            let other = if n % 2 == 0 { "192.0.2.1" } else { "192.0.2.2" };
            mail(other, seed, NOW + 2).await.unwrap();
        }
        revoke(91, NOW + 3).await;
        let refused = mail("192.0.2.3", 97, NOW + 3).await.err().unwrap();
        assert_eq!(refused.code, "rate_limited", "per hub");
        assert_eq!(
            mailed_rows(&accounts).await.len() as i64,
            MAILS_PER_HUB,
            "a refused one is not recorded"
        );
        // An hour on, the first address asks again.
        mail("198.51.100.1", 96, NOW + 3601).await.unwrap();
    }
}

#[tokio::test]
async fn a_claimed_hub_mails_no_link() {
    for (_store, accounts) in stores().await {
        let dir = tempfile::tempdir().unwrap();
        let kept = dir.path().join(KEPT_FILE);
        owned_by(&accounts, OWNER);
        let live = issue(&accounts, 1, NOW).await;
        claim(&accounts, &live.code, NOW).await.unwrap();
        let refused = accounts
            .mail_claim_code_at(&kept, ip("203.0.113.7"), [2; CODE_BYTES], NOW + 1)
            .await
            .err()
            .unwrap();
        assert_eq!(refused.code, "claimed");
        assert!(mailed_rows(&accounts).await.is_empty());
        assert!(!kept.exists());
        assert_eq!(rows(&accounts).await, 0, "no code made");
    }
}
