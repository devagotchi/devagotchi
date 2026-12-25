//! Every account says who its person is (`signup/`, ADR 0020): the master account after the claim,
//! a stranger's sign-up with an invite or by the rule, the age each is held to, and the profile
//! gate an older account passes. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

use super::model::{AgeBand, Person};
use super::*;
use crate::commercial::tenancy::invites::model::{EarlyGrant, InviteMake};
use crate::engine::config::{TenancyConfig, TenancyMode};
use crate::engine::store::testing;

const PASSWORD: &str = "a long and unusual passphrase";

fn person(username: &str, email: &str, age: AgeBand) -> Person {
    Person {
        username: username.into(),
        email: email.into(),
        first_name: "Ada".into(),
        last_name: "Lovelace".into(),
        password: PASSWORD.into(),
        age: Some(age),
    }
}

/// The hub's owner as the claim's second step gives them: staff, asked no age.
fn operator(username: &str, email: &str) -> Person {
    Person {
        age: None,
        ..person(username, email, AgeBand::EighteenOrOlder)
    }
}

/// A hosted hub's accounts on `store`, signing up by `rule`, with a free plan (the default) and a
/// paid one.
async fn hosted(store: &testing::TestStore, rule: &str) -> (Accounts, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let site = crate::commercial::tenancy::tests::access::site_dir(dir.path(), "site", |value| {
        value["plans"] = serde_json::json!([
            { "id": "free", "name": "Free", "price": "Free", "free": true, "default": true },
            { "id": "pro", "name": "Pro", "price": "$12 a month" }
        ]);
    });
    let site = crate::site::Site::load(&site).unwrap();
    let accounts = Accounts::open(store.store.clone())
        .await
        .unwrap()
        .with_tenancy(
            TenancyConfig {
                mode: TenancyMode::Multi,
                ..Default::default()
            },
            Vec::new(),
        )
        .with_site(
            std::sync::Arc::new(crate::site::SiteCell::new(std::sync::Arc::new(site))),
            "http://127.0.0.1:1",
        );
    // Who may sign up: the flag, set by the word the pages say it with.
    let flags = std::sync::Arc::new(
        crate::ops::flags::service::Flags::open(store.store.clone())
            .await
            .unwrap(),
    );
    let value = crate::commercial::tenancy::access::Admission::from_word(rule)
        .unwrap()
        .value();
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(value.into()),
    }];
    flags
        .set(
            "server",
            crate::commercial::tenancy::access::model::SIGN_UP.key,
            &rules,
        )
        .await
        .unwrap();
    (accounts.with_flags(flags), dir)
}

async fn invite(accounts: &Accounts, make: InviteMake) -> String {
    crate::commercial::tenancy::invites::service::make(
        accounts,
        &make,
        "acct_test",
        "http://127.0.0.1:1",
    )
    .await
    .unwrap()
    .code
}

fn single(plan: Option<&str>) -> InviteMake {
    InviteMake {
        label: "for Ada".into(),
        uses: Some(1),
        days: 7,
        plan: plan.map(str::to_string),
        grant: None,
        email: None,
        note: None,
        offers: Default::default(),
        address: None,
    }
}

#[test]
fn the_age_is_attested_never_born_and_held_to_its_threshold() {
    let adult = model::attest(AgeBand::EighteenOrOlder, 18).unwrap();
    assert_eq!((adult.attested, adult.threshold), ("18_or_older", 18));
    let teen = model::attest(AgeBand::SixteenOrSeventeen, 16).unwrap();
    assert_eq!((teen.attested, teen.threshold), ("16_or_older", 16));
    let adult_on_free = model::attest(AgeBand::EighteenOrOlder, 16).unwrap();
    assert_eq!(adult_on_free.attested, "18_or_older");
    let teen_on_paid = model::attest(AgeBand::SixteenOrSeventeen, 18).unwrap_err();
    assert_eq!(teen_on_paid.code, "too_young");
    assert!(
        teen_on_paid.message.contains("18 or older"),
        "{}",
        teen_on_paid.message
    );
    let child = model::attest(AgeBand::UnderSixteen, 16).unwrap_err();
    assert_eq!(child.code, "too_young");
    assert!(child.message.contains("16 or older"), "{}", child.message);
}

#[tokio::test]
async fn the_master_account_owns_the_hub_is_asked_no_age_and_signs_in_by_username_or_email() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        accounts
            .claim_builtin(&code, "correct horse battery staple")
            .await
            .unwrap();
        // The master account is staff, not a customer: it is asked no age (ADR 0020, amended
        // 2026-12-25).
        let master = accounts
            .make_master(&operator("Ada", "Ada@Example.com"))
            .await
            .unwrap();
        assert!(master.owner);
        assert_eq!(master.name, "Ada Lovelace");
        let by_name = accounts.sign_in_password("ada", PASSWORD).await.unwrap();
        let by_email = accounts
            .sign_in_password("ada@example.com", PASSWORD)
            .await
            .unwrap();
        assert_eq!(
            (by_name.id.as_str(), by_email.id.as_str()),
            (master.id.as_str(), master.id.as_str())
        );
        let profile = accounts.profile(&master.id).await.unwrap().unwrap();
        assert_eq!(profile.first_name.as_deref(), Some("Ada"));
        assert_eq!(profile.last_name.as_deref(), Some("Lovelace"));
        assert_eq!(profile.age_attested, None, "the owner attests no age");
        assert_eq!(profile.email.as_deref(), Some("ada@example.com"));
        assert!(
            !accounts.missing(&master.id).await.unwrap().unwrap().any(),
            "the profile gate asks the owner for nothing, age included"
        );

        // Once: a second master account is refused.
        let again = accounts
            .make_master(&operator("grace", "grace@example.com"))
            .await;
        assert_eq!(again.unwrap_err().code, "owner_exists");
    }
}

#[tokio::test]
async fn every_field_is_required_and_held_to_its_rule() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        let cases = [
            (
                person("a", "ada@example.com", AgeBand::EighteenOrOlder),
                "invalid_username",
            ),
            (
                person("admin", "ada@example.com", AgeBand::EighteenOrOlder),
                "username_reserved",
            ),
            (
                person("ada", "not an address", AgeBand::EighteenOrOlder),
                "invalid_email",
            ),
            (
                Person {
                    first_name: "  ".into(),
                    ..person("ada", "ada@example.com", AgeBand::EighteenOrOlder)
                },
                "invalid_name",
            ),
            (
                Person {
                    last_name: String::new(),
                    ..person("ada", "ada@example.com", AgeBand::EighteenOrOlder)
                },
                "invalid_name",
            ),
            (
                Person {
                    password: "ada-lovelace-1815".into(),
                    ..person("ada", "ada@example.com", AgeBand::EighteenOrOlder)
                },
                "password_weak",
            ),
            (
                person("ada", "ada@example.com", AgeBand::UnderSixteen),
                "too_young",
            ),
        ];
        for (one, code) in cases {
            let refused = accounts.sign_up_person(&one, None).await.unwrap_err();
            assert_eq!(refused.code, code, "{one}: {}", refused.message);
        }
        // A sixteen-year-old may sign up to the free plan, the default.
        let teen = accounts
            .sign_up_person(
                &person("ada", "ada@example.com", AgeBand::SixteenOrSeventeen),
                None,
            )
            .await
            .unwrap()
            .0;
        let profile = accounts.profile(&teen.id).await.unwrap().unwrap();
        assert_eq!(profile.age_attested.as_deref(), Some("16_or_older"));
        // The same username or address again is taken.
        let name = accounts
            .sign_up_person(
                &person("ada", "other@example.com", AgeBand::EighteenOrOlder),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(name.code, "username_taken");
        let email = accounts
            .sign_up_person(
                &person("other", "ADA@example.com", AgeBand::EighteenOrOlder),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(email.code, "email_taken");
    }
}

#[tokio::test]
async fn while_sign_ups_are_closed_only_an_invite_lets_someone_in_on_what_it_gives() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "closed").await;
        let closed = accounts
            .sign_up_person(
                &person("ada", "ada@example.com", AgeBand::EighteenOrOlder),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(closed.code, "sign_up_closed");

        // A single-use invite to the paid plan, with an early-adopter grant.
        let code = invite(
            &accounts,
            InviteMake {
                grant: Some(EarlyGrant {
                    cohort: "early-adopters".into(),
                    ends: String::new(),
                }),
                ..single(Some("pro"))
            },
        )
        .await;
        // The paid plan asks 18: a sixteen-year-old is refused, and the invite is not spent.
        let teen = accounts
            .sign_up_person(
                &person("ada", "ada@example.com", AgeBand::SixteenOrSeventeen),
                Some(&code),
            )
            .await
            .unwrap_err();
        assert_eq!(teen.code, "too_young");
        let ada = accounts
            .sign_up_person(
                &person("ada", "ada@example.com", AgeBand::EighteenOrOlder),
                Some(&code.to_lowercase()),
            )
            .await
            .unwrap()
            .0;
        let access = accounts.account_access(&ada.id).await.unwrap().unwrap();
        assert!(!access.waiting, "an invite lets them in at once");
        assert_eq!(access.plan.as_deref(), Some("pro"));
        assert_eq!(
            access.basis,
            crate::commercial::tenancy::access::Basis::Comped
        );
        assert_eq!(access.cohort, "early-adopters");

        // Used up: the next person with it is refused, and nothing is made for them.
        let spent = accounts
            .sign_up_person(
                &person("grace", "grace@example.com", AgeBand::EighteenOrOlder),
                Some(&code),
            )
            .await
            .unwrap_err();
        assert_eq!(spent.code, "invite_invalid");
        let listed = crate::commercial::tenancy::invites::store::list(accounts.store())
            .await
            .unwrap();
        let (one, used) = &listed[0];
        assert_eq!(one.uses, 1);
        assert_eq!(used.len(), 1);
        assert_eq!(used[0].username, "ada");
    }
}

#[tokio::test]
async fn early_access_waits_without_an_invite_and_lets_in_with_one() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "early_access").await;
        let waiting = accounts
            .sign_up_person(
                &person("ada", "ada@example.com", AgeBand::EighteenOrOlder),
                None,
            )
            .await
            .unwrap()
            .0;
        assert!(
            accounts
                .account_access(&waiting.id)
                .await
                .unwrap()
                .unwrap()
                .waiting
        );
        let code = invite(
            &accounts,
            InviteMake {
                uses: None,
                ..single(None)
            },
        )
        .await;
        for (name, email) in [("grace", "grace@example.com"), ("alan", "alan@example.com")] {
            let (account, _) = accounts
                .sign_up_person(&person(name, email, AgeBand::EighteenOrOlder), Some(&code))
                .await
                .unwrap();
            let access = accounts.account_access(&account.id).await.unwrap().unwrap();
            assert!(
                !access.waiting,
                "{name}: a multi-use invite lets each one in"
            );
            assert_eq!(access.plan.as_deref(), Some("free"));
        }
    }
}

#[tokio::test]
async fn an_older_account_is_asked_what_it_lacks_and_completes_it() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        let old = accounts
            .sign_up_password("old@example.com", PASSWORD)
            .await
            .unwrap();
        let missing = accounts.missing(&old.id).await.unwrap().unwrap();
        assert!(missing.username && missing.names && missing.age && !missing.email);
        // On the free plan it is asked 16.
        assert_eq!(accounts.age_for_account(&old).await.unwrap(), 16);
        let child = accounts
            .complete(&old, "Old", "Timer", AgeBand::UnderSixteen)
            .await
            .unwrap_err();
        assert_eq!(child.code, "too_young");
        accounts
            .complete(&old, "Old", "Timer", AgeBand::SixteenOrSeventeen)
            .await
            .unwrap();
        accounts
            .set_profile(&old.id, "old-timer", "Old Timer", None)
            .await
            .unwrap();
        assert!(!accounts.missing(&old.id).await.unwrap().unwrap().any());
    }
}
