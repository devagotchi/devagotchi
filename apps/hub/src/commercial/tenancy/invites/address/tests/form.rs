//! What Cloud Admin's invite form is told as staff type (`Accounts::invite_address`), and the rules
//! an invite is made with its address by (`Accounts::invite_address_checked`), on the test
//! Postgres: proposed from who it is for and free now, changed by staff, taken by a space, kept by
//! the hub, not an address, on a plan with a random address only.

use super::super::model::{AddressState, InviteAddressIn};
use super::{SUFFIX, hosted, person, to, url};
use crate::commercial::tenancy::hosts::store as hosts;
use crate::commercial::tenancy::invites::model::InviteMake;
use crate::commercial::tenancy::invites::{service, store};
use crate::engine::store::testing;
use crate::identity::accounts::Accounts;

fn asked(label: &str, name: &str, plan: Option<&str>) -> InviteAddressIn {
    InviteAddressIn {
        label: label.into(),
        name: name.into(),
        email: "grace@example.com".into(),
        plan: plan.map(str::to_string),
    }
}

/// A space of its own for Lin (by an invite with no address), holding `label` as its username.
async fn held_by_another(accounts: &Accounts, label: &str) {
    let plain = InviteMake {
        label: "Lin".into(),
        ..to("lin@example.com", None)
    };
    let plain = service::make(accounts, &plain, "acct_x", "https://hub.example.com")
        .await
        .unwrap();
    let (lin, _) = accounts
        .sign_up_person(&person("lin", "lin@example.com"), Some(&plain.code))
        .await
        .unwrap();
    let names = accounts.site().names.clone();
    hosts::take_username(
        accounts.store(),
        &lin.tenant,
        label,
        SUFFIX,
        &[SUFFIX.to_string()],
        &names,
        1,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn the_form_proposes_a_free_address_from_who_it_is_for_and_checks_one_typed() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        let ask = |label: &str, name: &str, plan: Option<&str>| {
            let asked = asked(label, name, plan);
            let accounts = &accounts;
            async move { accounts.invite_address(&asked).await.unwrap() }
        };
        // Proposed from the person's name, free now, said whole.
        let proposed = ask("", "Grace Hopper", Some("pro")).await;
        assert_eq!(
            (proposed.label.as_str(), proposed.state, proposed.proposed),
            ("grace-hopper", AddressState::Free, true)
        );
        assert_eq!(proposed.address, Some(url("grace-hopper")));
        assert!(
            proposed.message.contains(&url("grace-hopper")),
            "{}",
            proposed.message
        );
        // Changed by staff: their label, kept lowercase, checked as they type it.
        let changed = ask("Hopper-Labs", "Grace Hopper", Some("pro")).await;
        assert_eq!(
            (changed.label.as_str(), changed.state, changed.proposed),
            ("hopper-labs", AddressState::Free, false)
        );
        assert_eq!(changed.address, Some(url("hopper-labs")));
        for bad in ["ab", "-grace", "grace_hopper", "grace hopper"] {
            let said = ask(bad, "Grace Hopper", Some("pro")).await;
            assert_eq!(said.state, AddressState::Invalid, "{bad}: {}", said.message);
        }
        // Refused when reserved: a name the site keeps, a part's name, a label of the suffix.
        for kept in ["support", "admin", "app", "hub", "example"] {
            let said = ask(kept, "Grace Hopper", Some("pro")).await;
            assert_eq!(
                said.state,
                AddressState::Reserved,
                "{kept}: {}",
                said.message
            );
        }
        // Taken by another space: said so, and the proposal moves to the next number.
        held_by_another(&accounts, "grace-hopper").await;
        let taken = ask("grace-hopper", "Grace Hopper", Some("pro")).await;
        assert_eq!(taken.state, AddressState::Taken, "{}", taken.message);
        let next = ask("", "Grace Hopper", Some("pro")).await;
        assert_eq!(
            (next.label.as_str(), next.state, next.proposed),
            ("grace-hopper-2", AddressState::Free, true)
        );
        // A plan with a random address only proposes none, the default plan here included.
        for plan in [Some("free"), None] {
            let said = ask("", "Grace Hopper", plan).await;
            assert_eq!(
                (said.state, said.label.as_str()),
                (AddressState::NotInPlan, "")
            );
            assert!(
                said.message.contains("random address only"),
                "{}",
                said.message
            );
        }
        // Nothing to propose from yet.
        let empty = accounts
            .invite_address(&InviteAddressIn {
                email: String::new(),
                ..asked("", "", Some("pro"))
            })
            .await
            .unwrap();
        assert_eq!(empty.state, AddressState::Empty);
        assert_eq!(empty.address, None);
    }
}

#[tokio::test]
async fn an_invite_is_made_with_its_address_only_where_its_space_may_be_given_it() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        // Kept on the invite, said whole among what they receive, listed whole.
        let made = service::make(
            &accounts,
            &to("grace@example.com", Some(" Grace-Hopper ")),
            "acct_x",
            "https://hub.example.com",
        )
        .await
        .unwrap();
        assert_eq!(made.invite.address, Some(url("grace-hopper")));
        let message = made.message.unwrap();
        let line = format!("Your own address: {}", url("grace-hopper"));
        assert!(message.receives.contains(&line), "{:?}", message.receives);
        assert!(message.body.contains(&line), "{}", message.body);
        let preview = service::preview(
            &accounts,
            &to("ada@example.com", Some("ada-works")),
            "acct_x",
        )
        .await
        .unwrap();
        assert!(preview.body.contains(&url("ada-works")), "{}", preview.body);
        let listed = store::list(accounts.store()).await.unwrap();
        assert_eq!(listed[0].0.address.as_deref(), Some("grace-hopper"));
        // The accept page shows it, and says whether the space gets it now.
        let now = accounts.invite_address_now(&listed[0].0).await.unwrap();
        assert_eq!(now, Some((url("grace-hopper"), true)));

        // Refused, and nothing kept: a plan with a random address only, a code for many, a name
        // the hub keeps, a label taken by another space.
        let before = store::list(accounts.store()).await.unwrap().len();
        let refused = |make: InviteMake| {
            let accounts = &accounts;
            async move {
                service::make(accounts, &make, "acct_x", "https://hub.example.com")
                    .await
                    .unwrap_err()
            }
        };
        let on_free = InviteMake {
            plan: Some("free".into()),
            ..to("grace@example.com", Some("grace-labs"))
        };
        let why = refused(on_free).await;
        assert_eq!(why.code, "invalid_address");
        assert!(why.message.contains("Free plan"), "{}", why.message);
        let for_many = InviteMake {
            email: None,
            uses: None,
            ..to("grace@example.com", Some("grace-labs"))
        };
        assert_eq!(refused(for_many).await.code, "invalid_address");
        assert_eq!(
            refused(to("grace@example.com", Some("support"))).await.code,
            "invalid_address"
        );
        held_by_another(&accounts, "grace-labs").await;
        let after_lin = store::list(accounts.store()).await.unwrap().len();
        let why = refused(to("grace@example.com", Some("grace-labs"))).await;
        assert_eq!(why.code, "invalid_address");
        assert!(why.message.contains("is taken"), "{}", why.message);
        assert_eq!(
            store::list(accounts.store()).await.unwrap().len(),
            after_lin
        );
        assert_eq!(after_lin, before + 1, "only Lin's own invite was kept");
        // Without one, as before: no address, no line about it.
        let plain = service::make(&accounts, &to("alan@example.com", Some("")), "acct_x", "x")
            .await
            .unwrap();
        assert_eq!(plain.invite.address, None);
        let said = plain.message.unwrap();
        assert!(!said.body.contains("Your own address"), "{}", said.body);
    }
}
