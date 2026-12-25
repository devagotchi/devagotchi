//! A new sign-in whose verified address another account already has joins that account only
//! with its person's consent (the identity pattern's P5), for every provider: the offer, the
//! confirm (with that account's password, or signed in to it), the decline, and that it signs
//! in to nothing until then. Against the stand-in providers of `providers.rs`, on the test
//! Postgres.

use reqwest::header;

use super::providers::{Person, World, google, world};
use crate::commercial::tenancy::tests::tenants::{Hosted, set_cookie};
use crate::identity::{accounts::identities::Proven, model::CONFIRM_LINK};

const ADDRESS: &str = "sam@example.com";

/// The stand-in proves `sub` with the shared address, verified.
fn proving(sub: &str) -> Person {
    google(sub, Some(ADDRESS))
}

fn proven(provider: &str, sub: &str) -> Proven {
    Proven {
        provider: provider.into(),
        subject: sub.into(),
        verified_email: Some(ADDRESS.into()),
        name: None,
    }
}

/// The account a first Google sign-in made for the shared address, and its session.
async fn made_with_google(world: &World) -> (String, String) {
    let done = world.sign_in("google", None, false).await;
    assert_eq!(done.status(), 303);
    let session = set_cookie(&done, "dg_session").expect("signed in");
    let account = world
        .hub
        .accounts
        .linked_to(&proven("google", "g-1"))
        .await
        .unwrap()
        .expect("Google made the account");
    (account.id, session)
}

/// The sign-ins linked to `account`, by name (in name order: several may share a second).
async fn sign_ins_of(world: &World, account: &str) -> Vec<String> {
    let mut names: Vec<String> = world
        .hub
        .accounts
        .identities_of(account)
        .await
        .unwrap()
        .into_iter()
        .map(|linked| linked.provider)
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn a_sign_in_whose_address_another_account_has_is_offered_to_it_and_signs_in_nowhere() {
    let world = or_skip!(world(proving("g-1")));
    let (account, _) = made_with_google(&world).await;
    for (provider, sub, label) in [("github", "4242", "GitHub"), ("nomen", "n-1", "Shippin")] {
        world.person(proving(sub));
        let offered = world.sign_in(provider, None, false).await;
        assert!(
            set_cookie(&offered, "dg_session").is_none(),
            "{provider}: no session"
        );
        assert!(
            set_cookie(&offered, "dg_link").is_some(),
            "{provider}: it waits"
        );
        let (status, page) = Hosted::text(offered).await;
        assert_eq!(status, 200, "{provider}: {page}");
        let title = format!("{ADDRESS} already has an account here. Add {label} to it?");
        assert!(page.contains(&title), "{provider}: {page}");
        // That account has no password: its person adds the sign-in from it, signed in.
        let first = format!("Sign in to it first, then add {label} on your account page.");
        assert!(page.contains(&first), "{provider}: {page}");
        assert!(!page.contains("name=\"password\""), "{provider}: {page}");
        assert!(page.contains(">Keep separate<"), "{provider}: {page}");
        let waiting = proven(provider, sub);
        assert_eq!(world.hub.accounts.linked_to(&waiting).await.unwrap(), None);
    }
    assert_eq!(sign_ins_of(&world, &account).await, ["google"]);
}

#[tokio::test]
async fn its_person_adds_it_signed_in_to_that_account_and_it_signs_in_there_after() {
    let world = or_skip!(world(proving("g-1")));
    let (account, session) = made_with_google(&world).await;
    world.person(proving("4242"));
    // Unconfirmed, it is refused at the service too: it reaches no account.
    let refused = world
        .hub
        .accounts
        .sign_in_identity(&proven("github", "4242"))
        .await
        .unwrap_err();
    assert_eq!(refused.code, CONFIRM_LINK);
    // Signed in to the account, its person adds GitHub from the account page.
    let added = world.sign_in("github", Some(&session), true).await;
    assert_eq!(added.status(), 303);
    assert_eq!(sign_ins_of(&world, &account).await, ["github", "google"]);
    // From then on GitHub signs in to that account, with no question.
    let back = world.sign_in("github", None, false).await;
    assert!(set_cookie(&back, "dg_link").is_none(), "no question twice");
    let back = set_cookie(&back, "dg_session").expect("signed in");
    assert!(world.account_page(&back).await.contains(&account));
}

#[tokio::test]
async fn that_accounts_password_confirms_it_for_github_and_openid_connect() {
    let world = or_skip!(world(proving("4242")));
    let password = world
        .hub
        .accounts
        .sign_up_password(ADDRESS, "sams password")
        .await
        .unwrap();
    for (provider, sub, label) in [("github", "4242", "GitHub"), ("nomen", "n-1", "Shippin")] {
        world.person(proving(sub));
        let asked = world.sign_in(provider, None, false).await;
        let waiting = set_cookie(&asked, "dg_link").expect("asked");
        let (_, page) = Hosted::text(asked).await;
        let explain = format!("Enter that account&#39;s password to add {label} to it.");
        assert!(page.contains(&explain), "{provider}: {page}");
        assert!(page.contains("name=\"password\""), "{provider}: {page}");
        let wrong = world
            .hub
            .form(
                "/auth/provider/link",
                Some(&waiting),
                &[("decision", "link"), ("password", "a guess")],
            )
            .await;
        assert!(set_cookie(&wrong, "dg_session").is_none(), "{provider}");
        assert_eq!(wrong.status(), 400, "{provider}");
        let linked = world
            .hub
            .form(
                "/auth/provider/link",
                Some(&waiting),
                &[("decision", "link"), ("password", "sams password")],
            )
            .await;
        assert_eq!(linked.status(), 303, "{provider}");
        assert_eq!(linked.headers()[header::LOCATION], "/account");
        let session = set_cookie(&linked, "dg_session").expect("signed in");
        assert!(world.account_page(&session).await.contains(&password.id));
    }
    assert_eq!(
        sign_ins_of(&world, &password.id).await,
        ["email", "github", "nomen"]
    );
}

#[tokio::test]
async fn keep_separate_declines_and_the_account_its_address_has_gains_nothing() {
    let world = or_skip!(world(proving("g-1")));
    let (account, _) = made_with_google(&world).await;
    world.person(proving("n-1"));
    let asked = world.sign_in("nomen", None, false).await;
    let waiting = set_cookie(&asked, "dg_link").expect("asked");
    // With no password to give, Link is refused here and links nothing.
    let link = world
        .hub
        .form(
            "/auth/provider/link",
            Some(&waiting),
            &[("decision", "link")],
        )
        .await;
    assert!(set_cookie(&link, "dg_session").is_none());
    let (status, page) = Hosted::text(link).await;
    assert_eq!(status, 400, "{page}");
    assert!(page.contains("Sign in to it first"), "{page}");
    let kept = world
        .hub
        .form(
            "/auth/provider/link",
            Some(&waiting),
            &[("decision", "separate")],
        )
        .await;
    assert_eq!(kept.status(), 303);
    let session = set_cookie(&kept, "dg_session").expect("signed in, apart");
    assert!(!world.account_page(&session).await.contains(&account));
    assert_eq!(sign_ins_of(&world, &account).await, ["google"]);
    // The sign-in kept apart goes on reaching its own account, never that one.
    let apart = world
        .hub
        .accounts
        .linked_to(&proven("nomen", "n-1"))
        .await
        .unwrap()
        .expect("its own account");
    assert_ne!(apart.id, account);
}

#[tokio::test]
async fn on_a_one_owner_hub_the_owners_address_from_another_provider_reaches_nothing_unconfirmed() {
    let store = or_skip!(crate::engine::store::testing::postgres()).store;
    let accounts = crate::identity::accounts::Accounts::open(store)
        .await
        .unwrap();
    let owner = accounts.create("owner-1", "Owner", true).await.unwrap();
    accounts
        .link_identity(&owner.id, &proven("google", "g-1"))
        .await
        .unwrap();
    for (provider, sub) in [("nomen", "n-1"), ("github", "4242"), ("email", ADDRESS)] {
        let refused = accounts
            .sign_in_identity(&proven(provider, sub))
            .await
            .unwrap_err();
        assert_eq!(refused.code, CONFIRM_LINK, "{provider}");
        // Kept apart, a one-owner hub makes no account for it either.
        let apart = accounts
            .sign_in_identity_apart(&proven(provider, sub))
            .await
            .unwrap_err();
        assert_eq!(apart.code, "no_account", "{provider}");
        assert_eq!(
            accounts.linked_to(&proven(provider, sub)).await.unwrap(),
            None
        );
    }
    // Once the owner adds it, it is the owner's.
    accounts
        .link_identity(&owner.id, &proven("nomen", "n-1"))
        .await
        .unwrap();
    let back = accounts
        .sign_in_identity(&proven("nomen", "n-1"))
        .await
        .unwrap();
    assert_eq!(back.id, owner.id);
}
