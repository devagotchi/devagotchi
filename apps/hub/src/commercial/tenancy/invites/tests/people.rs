//! An invite sent to one person (POA&M 316): what it says, written by the engine from its plan,
//! grant, the site's note and its offers; a sign-up with it takes its plan, grant and offers once,
//! and only by the address it was sent to; the owner takes one sent to their own address into
//! their own space; how it went out, its opening and what accepting it made read back. Nothing is
//! made for anyone until an invite is accepted. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

use std::sync::Arc;

use serde_json::json;

use super::super::model::{EarlyGrant, InviteMake, OfferDuration, OfferIn};
use super::super::{service, store};
use crate::commercial::tenancy::access::{ADMITTED, Admission, Basis, WAITING, model::SIGN_UP};
use crate::engine::config::{TenancyConfig, TenancyMode};
use crate::engine::store::testing;
use crate::identity::accounts::Accounts;
use crate::identity::accounts::signup::model::{AgeBand, Person};

const PASSWORD: &str = "a long and unusual passphrase";

/// A hosted hub's accounts on `store`, signing up by `rule`, with a free plan (the default) and a
/// paid one with its features, and the site's note on invites.
async fn hosted(store: &testing::TestStore, rule: &str) -> (Accounts, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let site = crate::commercial::tenancy::tests::access::site_dir(dir.path(), "site", |value| {
        value["plans"] = json!([
            { "id": "free", "name": "Free", "price": "Free", "free": true, "default": true },
            { "id": "pro", "name": "Pro", "price": "$12 a month",
              "features": ["Every machine you run", "Approvals on your phone"] }
        ]);
        value["early_access"] = json!({ "invite": {
            "note": "If you choose to accept this early access, you will receive full access during early release and testing."
        } });
    });
    let site = crate::site::Site::load(&site).unwrap();
    let tenancy = TenancyConfig {
        mode: TenancyMode::Multi,
        ..Default::default()
    };
    let accounts = Accounts::open(store.store.clone())
        .await
        .unwrap()
        .with_tenancy(tenancy, Vec::new())
        .with_site(
            Arc::new(crate::site::SiteCell::new(Arc::new(site))),
            "http://127.0.0.1:1",
        );
    let flags = Arc::new(
        crate::ops::flags::service::Flags::open(store.store.clone())
            .await
            .unwrap(),
    );
    let value = Admission::from_word(rule).unwrap().value();
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(value.into()),
    }];
    flags.set("server", SIGN_UP.key, &rules).await.unwrap();
    (accounts.with_flags(flags), dir)
}

/// 50% off for three months, then 20% off for life: the operator's early-access offers, as coupons.
fn offers() -> Vec<OfferIn> {
    vec![
        OfferIn {
            percent_off: 50,
            duration: OfferDuration::Repeating,
            months: Some(3),
        },
        OfferIn {
            percent_off: 20,
            duration: OfferDuration::Forever,
            months: None,
        },
    ]
}

/// An invite to `email` on Pro, comped for early adopters until 2099, with [`offers`].
fn to(email: &str) -> InviteMake {
    InviteMake {
        label: "Grace".into(),
        uses: Some(1),
        days: 14,
        plan: Some("pro".into()),
        grant: Some(EarlyGrant {
            cohort: "early-adopters".into(),
            ends: "2099-03-31".into(),
        }),
        email: Some(email.into()),
        note: None,
        offers: offers(),
        address: None,
    }
}

fn person(username: &str, email: &str) -> Person {
    Person {
        username: username.into(),
        email: email.into(),
        first_name: "Grace".into(),
        last_name: "Hopper".into(),
        password: PASSWORD.into(),
        age: Some(AgeBand::EighteenOrOlder),
    }
}

async fn tenants(accounts: &Accounts) -> usize {
    accounts.tenants_in(ADMITTED, 100).await.unwrap().len()
        + accounts.tenants_in(WAITING, 100).await.unwrap().len()
}

#[tokio::test]
async fn an_invite_to_a_person_says_what_they_receive_from_its_plan_grant_note_and_offers() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test, "closed").await;
        let before = tenants(&accounts).await;
        let made = service::make(
            &accounts,
            &to("Grace@Example.com"),
            "acct_x",
            "https://a.test",
        )
        .await
        .unwrap();
        let message = made.message.unwrap();
        assert_eq!(message.to.as_deref(), Some("grace@example.com"));
        assert_eq!(
            message.receives,
            [
                "The Pro plan ($12 a month)",
                "Every machine you run",
                "Approvals on your phone",
                "Free for early-adopters until 2099-03-31"
            ]
        );
        assert!(
            message
                .note
                .starts_with("If you choose to accept this early access")
        );
        assert_eq!(
            message.offers,
            ["50% off for your first 3 months", "20% off for life"]
        );
        assert!(message.body.contains(&made.link), "{}", message.body);
        assert!(message.body.contains("within 14 days"), "{}", message.body);
        // The note is the owner's to edit per invite; an empty one says nothing.
        let edited = InviteMake {
            note: Some(" Grace, this one is for you. ".into()),
            ..to("ada@example.com")
        };
        let preview = service::preview(&accounts, &edited, "acct_x")
            .await
            .unwrap();
        assert_eq!(preview.note, "Grace, this one is for you.");
        let quiet = InviteMake {
            note: Some(String::new()),
            ..to("ada@example.com")
        };
        let quiet = service::preview(&accounts, &quiet, "acct_x").await.unwrap();
        assert!(quiet.note.is_empty() && !quiet.body.contains("early access"));
        // Nothing is made for anyone by an invite until it is accepted.
        assert_eq!(tenants(&accounts).await, before);
    }
}

#[test]
fn a_persons_invite_and_its_offers_are_held_to_their_rules() {
    let site = crate::site::builtin();
    let refused = |make: InviteMake| {
        service::checked(&site, &make, "acct_x", 1_800_000_000)
            .unwrap_err()
            .code
    };
    let many = InviteMake {
        uses: None,
        ..to("grace@example.com")
    };
    assert_eq!(refused(many), "invalid_invite", "one person, one use");
    let bad = |offers: Vec<OfferIn>| InviteMake {
        offers,
        ..to("grace@example.com")
    };
    let offer = |percent_off: u8, duration: OfferDuration, months: Option<u8>| OfferIn {
        percent_off,
        duration,
        months,
    };
    for offers in [
        vec![offer(0, OfferDuration::Forever, None)],
        vec![offer(101, OfferDuration::Once, None)],
        vec![offer(50, OfferDuration::Repeating, None)],
        vec![offer(50, OfferDuration::Repeating, Some(121))],
        vec![offer(50, OfferDuration::Once, Some(3))],
        vec![offer(10, OfferDuration::Forever, None); 4],
    ] {
        assert_eq!(refused(bad(offers.clone())), "invalid_invite", "{offers:?}");
    }
    let labelled = service::checked(
        &site,
        &InviteMake {
            offers: vec![
                offer(50, OfferDuration::Repeating, Some(1)),
                offer(15, OfferDuration::Once, None),
            ],
            plan: None,
            ..to("grace@example.com")
        },
        "acct_x",
        1_800_000_000,
    )
    .unwrap();
    let labels: Vec<&str> = labelled.offers.iter().map(|o| o.label.as_str()).collect();
    assert_eq!(
        labels,
        ["50% off your first month", "15% off your first payment"]
    );
    let not_an_address = InviteMake {
        email: Some("grace".into()),
        ..to("grace@example.com")
    };
    assert_eq!(refused(not_an_address), "invalid_invite");
}

#[tokio::test]
async fn a_sign_up_with_a_persons_invite_takes_its_plan_grant_and_offers_once_by_their_address() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test, "closed").await;
        let made = service::make(
            &accounts,
            &to("grace@example.com"),
            "acct_x",
            "https://a.test",
        )
        .await
        .unwrap();
        // Only the address it was sent to takes it.
        let other = accounts
            .sign_up_person(&person("mallory", "mallory@example.com"), Some(&made.code))
            .await;
        assert_eq!(other.unwrap_err().code, "invite_for_another");
        let (grace, address) = accounts
            .sign_up_person(&person("grace", "grace@example.com"), Some(&made.code))
            .await
            .unwrap();
        assert_eq!(address, None, "it proposed no friendly address");
        let access = accounts.access_of(&grace.tenant).await.unwrap().unwrap();
        assert!(!access.waiting, "in at once while sign-ups are closed");
        assert_eq!(access.plan.as_deref(), Some("pro"));
        assert_eq!(
            (access.basis, access.cohort.as_str()),
            (Basis::Comped, "early-adopters")
        );
        let taken = accounts.offers_of(&grace.tenant).await.unwrap().unwrap();
        assert_eq!(taken.invite, made.invite.id);
        let terms: Vec<_> = taken
            .offers
            .iter()
            .map(|offer| (offer.percent_off, offer.duration, offer.months))
            .collect();
        assert_eq!(
            terms,
            [
                (50, OfferDuration::Repeating, Some(3)),
                (20, OfferDuration::Forever, None)
            ]
        );
        // Once: spent, whoever brings it next.
        let again = accounts
            .sign_up_person(&person("grace2", "grace2@example.com"), Some(&made.code))
            .await;
        assert_eq!(again.unwrap_err().code, "invite_invalid");
        // Cloud Admin reads back what it made.
        let listed = store::list(accounts.store()).await.unwrap();
        let (_, used) = listed
            .iter()
            .find(|(invite, _)| invite.id == made.invite.id)
            .unwrap();
        let taken = used[0].made.as_ref().unwrap();
        assert_eq!(
            (taken.account.as_str(), taken.home, taken.admitted),
            (grace.id.as_str(), false, true)
        );
        assert_eq!(taken.plan.as_deref(), Some("pro"));
        assert_eq!(taken.offers[1].label, "20% off for life");
    }
}

#[tokio::test]
async fn the_owner_takes_an_invite_to_their_own_address_into_their_own_space() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test, "closed").await;
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        accounts
            .claim_builtin(&code, "correct horse battery staple")
            .await
            .unwrap();
        let owner = accounts
            .make_master(&person("ada", "ada@example.com"))
            .await
            .unwrap();
        let home = accounts.home_tenant().await.unwrap();
        assert_eq!(
            owner.tenant, home,
            "nothing made for the owner by the claim"
        );
        let before = tenants(&accounts).await;
        let made = service::make(
            &accounts,
            &to("ada@example.com"),
            &owner.id,
            "https://a.test",
        )
        .await
        .unwrap();
        // Not the built-in account's, nor another account's, to take.
        let builtin = accounts.builtin_id().await.unwrap().unwrap();
        let refused = accounts.accept_invite(&builtin, &made.code).await;
        assert_eq!(refused.unwrap_err().code, "invite_for_another");
        let anyone = InviteMake {
            email: None,
            ..to("lin@example.com")
        };
        let anyone = service::make(&accounts, &anyone, &owner.id, "https://a.test")
            .await
            .unwrap();
        let (stranger, _) = accounts
            .sign_up_person(&person("lin", "lin@example.com"), Some(&anyone.code))
            .await
            .unwrap();
        let refused = accounts.accept_invite(&stranger.id, &made.code).await;
        assert_eq!(refused.unwrap_err().code, "invite_for_another");
        let (space, _) = accounts.accept_invite(&owner.id, &made.code).await.unwrap();
        assert_eq!(space, home, "the owner's own space");
        let access = accounts.access_of(&home).await.unwrap().unwrap();
        assert_eq!(access.plan.as_deref(), Some("pro"));
        assert_eq!(access.basis, Basis::Comped);
        assert!(accounts.offers_of(&home).await.unwrap().is_some());
        // Once; and no space was made for it.
        let again = accounts.accept_invite(&owner.id, &made.code).await;
        assert_eq!(again.unwrap_err().code, "invite_invalid");
        assert_eq!(
            tenants(&accounts).await,
            before + 1,
            "the stranger's own alone"
        );
        let listed = store::list(accounts.store()).await.unwrap();
        let (_, used) = listed
            .iter()
            .find(|(invite, _)| invite.id == made.invite.id)
            .unwrap();
        let taken = used[0].made.as_ref().unwrap();
        assert_eq!(
            (taken.account.as_str(), taken.home),
            (owner.id.as_str(), true)
        );
    }
}

#[tokio::test]
async fn how_an_invite_went_out_and_its_opening_are_kept() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test, "closed").await;
        let made = service::make(
            &accounts,
            &to("grace@example.com"),
            "acct_x",
            "https://a.test",
        )
        .await
        .unwrap();
        store::sent(
            accounts.store(),
            &made.invite.id,
            "link",
            "acct_x",
            1_800_000_000,
        )
        .await
        .unwrap();
        let hash = service::kept(&made.code).unwrap();
        store::opened(accounts.store(), &hash, 1_800_000_100)
            .await
            .unwrap();
        store::opened(accounts.store(), &hash, 1_800_000_200)
            .await
            .unwrap();
        let listed = store::list(accounts.store()).await.unwrap();
        let (invite, _) = listed
            .iter()
            .find(|(invite, _)| invite.id == made.invite.id)
            .unwrap();
        assert_eq!(invite.sent_via.as_deref(), Some("link"));
        assert_eq!(invite.sent_at, Some(1_800_000_000));
        assert_eq!(invite.opened_at, Some(1_800_000_100), "the first opening");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_edition_reads_a_tenants_offers_through_its_handle_and_none_for_one_without() {
    let Some(hub) = crate::commercial::tenancy::web::tests::operator::hub_on(None, None).await
    else {
        return;
    };
    let made = service::make(
        &hub.accounts,
        &to("grace@example.com"),
        "acct_x",
        "https://a.test",
    )
    .await
    .unwrap();
    let (grace, _) = hub
        .accounts
        .sign_up_person(&person("grace", "grace@example.com"), Some(&made.code))
        .await
        .unwrap();
    let edition = crate::commercial::extensions::HubHandle::new(hub.state.clone());
    let taken = edition.offers(&grace.tenant).await.unwrap().unwrap();
    assert_eq!(taken.invite, made.invite.id);
    assert_eq!(taken.offers.len(), 2);
    assert_eq!(
        (
            taken.offers[0].percent_off,
            taken.offers[0].duration,
            taken.offers[0].months,
            taken.offers[0].label.as_str()
        ),
        (
            50,
            OfferDuration::Repeating,
            Some(3),
            "50% off for your first 3 months"
        )
    );
    // A tenant that took no invite has none.
    let plain = InviteMake {
        email: None,
        offers: Vec::new(),
        ..to("lin@example.com")
    };
    let plain = service::make(&hub.accounts, &plain, "acct_x", "https://a.test")
        .await
        .unwrap();
    let (lin, _) = hub
        .accounts
        .sign_up_person(&person("lin", "lin@example.com"), Some(&plain.code))
        .await
        .unwrap();
    assert_eq!(edition.offers(&lin.tenant).await.unwrap(), None);
}
