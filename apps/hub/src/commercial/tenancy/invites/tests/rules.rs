//! What an invite may be (`service::checked`), how its code reads back (`service::kept`), where it
//! stands (`Stored::state`), and that its last use goes to one person (`store::redeem_in`).

use super::super::model::{EarlyGrant, InviteMake, InviteState};
use super::super::{service, store};
use crate::engine::store::{testing, transaction};
use crate::identity::accounts::Accounts;

const NOW: u64 = 1_800_000_000;

fn make() -> InviteMake {
    InviteMake {
        label: "friends".into(),
        uses: Some(1),
        days: 7,
        plan: None,
        grant: None,
        email: None,
        note: None,
        offers: Default::default(),
        address: None,
    }
}

#[test]
fn an_invite_is_held_to_its_rules_before_anything_is_kept() {
    let site = crate::site::builtin();
    let ok = service::checked(&site, &make(), "acct_x", NOW).unwrap();
    assert_eq!(ok.expires_at, NOW + 7 * 24 * 3600);
    assert_eq!(ok.state(NOW), InviteState::Live);
    let refused = |make: InviteMake| service::checked(&site, &make, "acct_x", NOW).unwrap_err();
    assert_eq!(
        refused(InviteMake {
            uses: Some(0),
            ..make()
        })
        .code,
        "invalid_invite"
    );
    assert_eq!(
        refused(InviteMake { days: 0, ..make() }).code,
        "invalid_invite"
    );
    assert_eq!(
        refused(InviteMake {
            days: 366,
            ..make()
        })
        .code,
        "invalid_invite"
    );
    assert_eq!(
        refused(InviteMake {
            label: "x".repeat(81),
            ..make()
        })
        .code,
        "invalid_invite"
    );
    assert_eq!(
        refused(InviteMake {
            plan: Some("gold".into()),
            ..make()
        })
        .code,
        "unknown_plan"
    );
    let grant = |cohort: &str, ends: &str| InviteMake {
        grant: Some(EarlyGrant {
            cohort: cohort.into(),
            ends: ends.into(),
        }),
        ..make()
    };
    assert_eq!(refused(grant("", "")).code, "invalid_invite");
    assert_eq!(refused(grant("Early Adopters", "")).code, "invalid_invite");
    assert_eq!(refused(grant("early", "someday")).code, "invalid_invite");
    assert_eq!(refused(grant("early", "2020-01-01")).code, "invalid_invite");
    let comped = service::checked(&site, &grant("early", "2099-01-01"), "acct_x", NOW).unwrap();
    assert_eq!(
        comped.basis,
        crate::commercial::tenancy::access::Basis::Comped
    );
    assert!(comped.grant_ends_at.is_some());
}

#[test]
fn an_invite_stands_live_until_it_is_used_up_expires_or_is_revoked() {
    let site = crate::site::builtin();
    let mut invite = service::checked(&site, &make(), "acct_x", NOW).unwrap();
    assert_eq!(invite.state(invite.expires_at), InviteState::Expired);
    invite.uses = 1;
    assert_eq!(invite.state(NOW), InviteState::UsedUp);
    invite.uses_max = None;
    assert_eq!(
        invite.state(NOW),
        InviteState::Live,
        "multi use: as many as come"
    );
    invite.revoked_at = Some(NOW);
    assert_eq!(invite.state(NOW), InviteState::Revoked);
}

#[tokio::test]
async fn a_code_reads_back_leniently_and_its_last_use_goes_to_one_person() {
    for test in testing::stores().await {
        let accounts = Accounts::open(test.store.clone()).await.unwrap();
        let made = service::make(&accounts, &make(), "acct_x", "https://app.example.test/")
            .await
            .unwrap();
        assert_eq!(made.code.len(), 19, "four groups of four");
        assert_eq!(made.invite.hint, made.code.replace('-', "")[12..]);
        assert!(
            made.link
                .starts_with("https://app.example.test/signup#invite=")
        );
        let lenient = made.code.to_lowercase().replace('-', " ");
        assert_eq!(service::kept(&lenient), service::kept(&made.code));
        assert!(service::kept("not a code").is_none());
        assert!(service::live(&accounts, &lenient).await.unwrap().is_some());

        let hash = service::kept(&made.code).unwrap();
        let store = accounts.store();
        let first = transaction!(store, |connection| {
            Ok(store::redeem_in(connection, &hash, crate::engine::system::now_secs()).await?)
        });
        assert!(first.is_ok());
        let second = transaction!(store, |connection| {
            Ok(store::redeem_in(connection, &hash, crate::engine::system::now_secs()).await?)
        });
        assert_eq!(second.unwrap_err().code, "invite_invalid");
        assert!(
            service::live(&accounts, &made.code)
                .await
                .unwrap()
                .is_none()
        );
    }
}
