//! A customer staff add (`welcome/`, POA&M 325), on the test Postgres: made in one transaction on
//! what the invite made for them gives, in a space of their own, the invite listed as used by them;
//! an address that has an account refused with nothing made; the welcome link answering what it
//! gives, setting the first password once and ending when its days do; the profile gate asking the
//! rest; a reset reaching them while the link went unused.

use std::sync::Arc;

use serde_json::json;

use super::super::{Accounts, LinkPurpose};
use crate::commercial::tenancy::access::{ADMITTED, Admission, Basis, WAITING, model::SIGN_UP};
use crate::commercial::tenancy::invites::model::{EarlyGrant, InviteMake, OfferDuration, OfferIn};
use crate::engine::config::{TenancyConfig, TenancyMode};
use crate::engine::store::testing;
use crate::identity::accounts::signup::model::{AgeBand, Person};

const SUFFIX: &str = "hub.example.com";
const PASSWORD: &str = "the harbour lights at dawn";

/// A hosted hub's accounts on `store`, sign-ups `closed`, its spaces under [`SUFFIX`], with a Free
/// plan (the default, a random address only) and a Pro plan with its features and a friendly
/// address, and the site's note on invites.
async fn hosted(store: &testing::TestStore) -> (Accounts, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let site = crate::commercial::tenancy::tests::access::site_dir(dir.path(), "site", |value| {
        value["plans"] = json!([
            { "id": "free", "name": "Free", "price": "Free", "free": true, "default": true,
              "limits": { "usernames": 0 } },
            { "id": "pro", "name": "Pro", "price": "$12 a month", "limits": { "usernames": 1 },
              "features": ["Every machine you run"] }
        ]);
        value["early_access"] = json!({ "invite": { "note": "Welcome aboard." } });
    });
    let site = crate::site::Site::load(&site).unwrap();
    let tenancy = TenancyConfig {
        mode: TenancyMode::Multi,
        domains: vec![SUFFIX.to_string()],
        ..Default::default()
    };
    let accounts = Accounts::open(store.store.clone())
        .await
        .unwrap()
        .with_tenancy(tenancy, Vec::new())
        .with_site(
            Arc::new(crate::site::SiteCell::new(Arc::new(site))),
            "https://hub.example.com",
        );
    let flags = Arc::new(
        crate::ops::flags::service::Flags::open(store.store.clone())
            .await
            .unwrap(),
    );
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(
            Admission::from_word("closed").unwrap().value().into(),
        ),
    }];
    flags.set("server", SIGN_UP.key, &rules).await.unwrap();
    (accounts.with_flags(flags), dir)
}

/// The invite a customer `email` is, as Cloud Admin makes it: on Pro, comped for early adopters,
/// two offers, a friendly address, live `days`.
fn customer(email: &str, days: u32) -> InviteMake {
    InviteMake {
        label: "Grace Hopper".into(),
        uses: Some(1),
        days,
        plan: Some("pro".into()),
        grant: Some(EarlyGrant {
            cohort: "early-adopters".into(),
            ends: String::new(),
        }),
        email: Some(email.into()),
        note: None,
        offers: vec![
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
        ],
        address: Some("grace-hopper".into()),
    }
}

async fn spaces(accounts: &Accounts) -> usize {
    accounts.tenants_in(ADMITTED, 100).await.unwrap().len()
        + accounts.tenants_in(WAITING, 100).await.unwrap().len()
}

#[tokio::test]
async fn a_customer_is_made_on_the_plan_in_a_space_of_their_own_and_their_invite_listed_as_used() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        let made = accounts
            .provision(
                &customer("Grace@Example.com", 7),
                " Grace ",
                "Hopper",
                "acct_staff",
            )
            .await
            .unwrap();
        let account = &made.account;
        assert_eq!(account.name, "Grace Hopper");
        assert!(!account.owner);
        assert_ne!(
            account.tenant,
            accounts.home_tenant().await.unwrap(),
            "a space of their own"
        );
        // In at once while sign-ups are closed, on the plan, its grant and its offers.
        let access = accounts.access_of(&account.tenant).await.unwrap().unwrap();
        assert!(!access.waiting);
        assert_eq!(access.plan.as_deref(), Some("pro"));
        assert_eq!(
            (access.basis, access.cohort.as_str()),
            (Basis::Comped, "early-adopters")
        );
        let offers = accounts.offers_of(&account.tenant).await.unwrap().unwrap();
        assert_eq!(offers.invite, made.invite.id);
        assert_eq!(offers.offers.len(), 2);
        let address = made.address.expect("the invite proposed one");
        assert!(address.given, "{}", address.message);
        // Their names and address, and nothing they give themselves: the profile gate asks it.
        let missing = accounts.missing(&account.id).await.unwrap().unwrap();
        assert!(missing.username && missing.age, "{missing:?}");
        assert!(!missing.names && !missing.email, "{missing:?}");
        let profile = accounts.profile(&account.id).await.unwrap().unwrap();
        assert_eq!(profile.username, None);
        // Sign-ups › Invites lists the invite made for them, used once, by them.
        let listed = crate::commercial::tenancy::invites::store::list(accounts.store())
            .await
            .unwrap();
        let (invite, used) = listed
            .iter()
            .find(|(invite, _)| invite.id == made.invite.id)
            .unwrap();
        assert_eq!(invite.email.as_deref(), Some("grace@example.com"));
        assert_eq!((invite.uses, invite.uses_max), (1, Some(1)));
        assert_eq!(used.len(), 1);
        assert_eq!(used[0].username, "Grace Hopper");
        let taken = used[0].made.as_ref().unwrap();
        assert_eq!(
            (taken.account.as_str(), taken.admitted),
            (account.id.as_str(), true)
        );
        assert_eq!(
            taken.addresses.len(),
            2,
            "its random address and its friendly one"
        );
    }
}

#[tokio::test]
async fn an_address_that_has_an_account_is_refused_and_nothing_is_made() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        accounts
            .provision(
                &customer("grace@example.com", 7),
                "Grace",
                "Hopper",
                "acct_staff",
            )
            .await
            .unwrap();
        let before = spaces(&accounts).await;
        let invites = crate::commercial::tenancy::invites::store::list(accounts.store())
            .await
            .unwrap()
            .len();
        let again = InviteMake {
            address: None,
            ..customer("GRACE@example.com", 7)
        };
        let refused = accounts
            .provision(&again, "Grace", "Hopper", "acct_staff")
            .await;
        assert_eq!(refused.unwrap_err().code, "email_taken");
        // A person who signed up themselves is refused the same.
        let anyone = crate::commercial::tenancy::invites::service::make(
            &accounts,
            &InviteMake {
                email: None,
                address: None,
                ..customer("x@example.com", 7)
            },
            "acct_staff",
            "https://hub.example.com",
        )
        .await
        .unwrap();
        let person = Person {
            username: "ada".into(),
            email: "ada@example.com".into(),
            first_name: "Ada".into(),
            last_name: "Lovelace".into(),
            password: PASSWORD.into(),
            age: Some(AgeBand::EighteenOrOlder),
        };
        accounts
            .sign_up_person(&person, Some(&anyone.code))
            .await
            .unwrap();
        let ada = InviteMake {
            address: None,
            ..customer("ada@example.com", 7)
        };
        let refused = accounts
            .provision(&ada, "Ada", "Lovelace", "acct_staff")
            .await;
        assert_eq!(refused.unwrap_err().code, "email_taken");
        assert_eq!(spaces(&accounts).await, before + 1, "Ada's own space alone");
        let listed = crate::commercial::tenancy::invites::store::list(accounts.store())
            .await
            .unwrap();
        assert_eq!(
            listed.len(),
            invites + 1,
            "the code Ada used, and no invite for a refusal"
        );
        // What the person is held to, before anything is made.
        let bad = |email: &str| InviteMake {
            address: None,
            ..customer(email, 7)
        };
        let (grace, lin) = (bad("grace"), bad("lin@example.com"));
        let not_an_address = accounts.provision(&grace, "Grace", "Hopper", "acct_staff");
        assert_eq!(not_an_address.await.unwrap_err().code, "invalid_email");
        let nameless = accounts.provision(&lin, " ", "Lin", "acct_staff");
        assert_eq!(nameless.await.unwrap_err().code, "invalid_name");
        assert_eq!(spaces(&accounts).await, before + 1);
    }
}

#[tokio::test]
async fn the_welcome_link_gives_what_it_says_sets_the_first_password_once_and_ends_with_its_days() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        let made = accounts
            .provision(
                &customer("grace@example.com", 7),
                "Grace",
                "Hopper",
                "acct_staff",
            )
            .await
            .unwrap();
        assert!(made.token.starts_with("dgl_"));
        let welcome = accounts.welcome(&made.token).await.unwrap();
        assert_eq!(
            (welcome.email.as_str(), welcome.first_name.as_str()),
            ("grace@example.com", "Grace")
        );
        let invite = welcome.invite.unwrap();
        assert_eq!(
            (invite.plan.as_deref(), invite.note.as_str()),
            (Some("pro"), "Welcome aboard.")
        );
        let unknown = accounts.welcome("dgl_not-a-link").await;
        assert_eq!(unknown.unwrap_err().code, "invalid_link");

        let weak = accounts.welcome_set(&made.token, "password1").await;
        assert_eq!(weak.unwrap_err().code, "password_weak");
        let short = accounts.welcome_set(&made.token, "short").await;
        assert_eq!(short.unwrap_err().code, "password_short");
        let set = accounts.welcome_set(&made.token, PASSWORD).await.unwrap();
        assert_eq!(set.id, made.account.id);
        let signed_in = accounts
            .sign_in_password("grace@example.com", PASSWORD)
            .await
            .unwrap();
        assert_eq!(signed_in.id, made.account.id);
        // Once: spent, and the gate still asks their username and age.
        let again = accounts
            .welcome_set(&made.token, "another long passphrase")
            .await;
        assert_eq!(again.unwrap_err().code, "invalid_link");
        assert_eq!(
            accounts.welcome(&made.token).await.unwrap_err().code,
            "invalid_link"
        );
        let missing = accounts.missing(&made.account.id).await.unwrap().unwrap();
        assert!(
            missing.username && missing.age && !missing.email,
            "{missing:?}"
        );

        // A link lives the days staff chose, and not a moment longer.
        let ada = InviteMake {
            address: None,
            ..customer("ada@example.com", 1)
        };
        let ada = accounts
            .provision(&ada, "Ada", "Lovelace", "acct_staff")
            .await
            .unwrap();
        let now = crate::engine::system::now_secs();
        assert_eq!(ada.expires_at, ada.invite.expires_at);
        assert!(
            ada.expires_at > now && ada.expires_at <= now + 24 * 3600,
            "one day"
        );
        let live = accounts.check_link_at(LinkPurpose::Welcome, &ada.token, ada.expires_at - 1);
        assert_eq!(live.await.unwrap(), ada.account.id);
        let ended = accounts.check_link_at(LinkPurpose::Welcome, &ada.token, ada.expires_at);
        assert_eq!(ended.await.unwrap_err().code, "invalid_link");
        // Not a link of another purpose.
        let reset = accounts
            .check_link(LinkPurpose::PasswordReset, &ada.token)
            .await;
        assert_eq!(reset.unwrap_err().code, "invalid_link");
    }
}

#[tokio::test]
async fn a_reset_reaches_a_customer_whose_welcome_went_unused_and_ends_the_link() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        let made = accounts
            .provision(
                &customer("grace@example.com", 30),
                "Grace",
                "Hopper",
                "acct_staff",
            )
            .await
            .unwrap();
        let target = accounts
            .reset_target("grace@example.com")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(target.account, made.account.id);
        let link = accounts.issue_reset(&target).await.unwrap();
        accounts
            .reset_password(&link, None, PASSWORD)
            .await
            .unwrap();
        accounts
            .sign_in_password("grace@example.com", PASSWORD)
            .await
            .unwrap();
        // Their password is set: the welcome link no longer works.
        assert_eq!(
            accounts.welcome(&made.token).await.unwrap_err().code,
            "invalid_link"
        );
        let late = accounts
            .welcome_set(&made.token, "another long passphrase")
            .await;
        assert_eq!(late.unwrap_err().code, "invalid_link");
    }
}
