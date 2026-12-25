//! Every path that asks a person's fields reads the one rule: a stranger's sign-up and an invite's
//! plan (`sign_up_person`), the profile gate (`missing`, `complete`), Add a customer (`provision`)
//! and the claim's master account (`make_master`). A field not asked is neither required nor kept;
//! one asked is optional and checked when given; a plan's cells reach that plan's customers alone;
//! staff are asked no age.

use super::super::model::{
    AccountField::{Age, FirstName, LastName},
    AccountKind::{Customer, Staff},
    Ask::{Asked, NotAsked},
};
use super::{PASSWORD, cell, hosted};
use crate::commercial::tenancy::invites::model::InviteMake;
use crate::engine::store::testing;
use crate::identity::accounts::signup::model::{AgeBand, Person};

fn person(username: &str, email: &str, first: &str, last: &str, age: Option<AgeBand>) -> Person {
    Person {
        username: username.into(),
        email: email.into(),
        first_name: first.into(),
        last_name: last.into(),
        password: PASSWORD.into(),
        age,
    }
}

/// A single-use invite on `plan`, to `email` when one is named.
fn invite(plan: &str, email: Option<&str>) -> InviteMake {
    InviteMake {
        label: "for a test".into(),
        uses: Some(1),
        days: 7,
        plan: Some(plan.into()),
        grant: None,
        email: email.map(str::to_string),
        note: None,
        offers: Default::default(),
        address: None,
    }
}

#[tokio::test]
async fn a_field_not_asked_of_customers_is_neither_required_at_sign_up_nor_by_the_gate() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        // By default a name is required.
        let refused = accounts
            .sign_up_person(
                &person(
                    "ada",
                    "ada@example.com",
                    "",
                    "",
                    Some(AgeBand::EighteenOrOlder),
                ),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(refused.code, "invalid_name");
        let none = [
            cell(Customer, None, FirstName, Some(NotAsked)),
            cell(Customer, None, LastName, Some(NotAsked)),
        ];
        accounts.set_fields("acct_staff", &none).await.unwrap();
        // Not asked: none is required, and what a form sends anyway is not kept.
        let (ada, _) = accounts
            .sign_up_person(
                &person(
                    "ada",
                    "ada@example.com",
                    "Ada",
                    "",
                    Some(AgeBand::EighteenOrOlder),
                ),
                None,
            )
            .await
            .unwrap();
        assert_eq!(ada.name, "ada", "shown by the username");
        let profile = accounts.profile(&ada.id).await.unwrap().unwrap();
        assert_eq!((profile.first_name, profile.last_name), (None, None));
        assert!(!accounts.missing(&ada.id).await.unwrap().unwrap().any());
        // An older account without names is not asked them at its gate, only what is still required.
        let old = accounts
            .sign_up_password("old@example.com", PASSWORD)
            .await
            .unwrap();
        let missing = accounts.missing(&old.id).await.unwrap().unwrap();
        assert!(
            missing.username && missing.age && !missing.names,
            "{missing:?}"
        );
        let named = accounts
            .complete(&old, "Old", "Timer", AgeBand::EighteenOrOlder)
            .await
            .unwrap();
        assert_eq!(named, None, "names not asked are not kept");
        let profile = accounts.profile(&old.id).await.unwrap().unwrap();
        assert_eq!(profile.first_name, None);
        assert_eq!(profile.age_attested.as_deref(), Some("18_or_older"));
    }
}

#[tokio::test]
async fn a_field_asked_is_optional_and_held_to_its_rule_when_given() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        let asked = [
            cell(Customer, None, LastName, Some(Asked)),
            cell(Customer, None, Age, Some(Asked)),
        ];
        accounts.set_fields("acct_staff", &asked).await.unwrap();
        // Left empty, both are fine and nothing is kept for them.
        let (ada, _) = accounts
            .sign_up_person(&person("ada", "ada@example.com", "Ada", " ", None), None)
            .await
            .unwrap();
        assert_eq!(ada.name, "Ada");
        let profile = accounts.profile(&ada.id).await.unwrap().unwrap();
        assert_eq!((profile.last_name, profile.age_attested), (None, None));
        assert!(!accounts.missing(&ada.id).await.unwrap().unwrap().any());
        // Given, each is held to its rule: an answer under the plan's age is still refused.
        let young = accounts
            .sign_up_person(
                &person(
                    "grace",
                    "grace@example.com",
                    "Grace",
                    "Hopper",
                    Some(AgeBand::UnderSixteen),
                ),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(young.code, "too_young");
        let long = "x".repeat(65);
        let named = accounts
            .sign_up_person(
                &person("grace", "grace@example.com", "Grace", &long, None),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(named.code, "invalid_name");
        // The first name is still required.
        let first = accounts
            .sign_up_person(
                &person("alan", "alan@example.com", "", "Turing", None),
                None,
            )
            .await
            .unwrap_err();
        assert_eq!(first.code, "invalid_name");
    }
}

#[tokio::test]
async fn a_plans_cells_reach_that_plans_customers_alone() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "closed").await;
        let pro = [cell(Customer, Some("pro"), Age, Some(NotAsked))];
        accounts.set_fields("acct_staff", &pro).await.unwrap();
        let code = |plan: &'static str| {
            let accounts = &accounts;
            async move {
                crate::commercial::tenancy::invites::service::make(
                    accounts,
                    &invite(plan, None),
                    "acct_staff",
                    "http://127.0.0.1:1",
                )
                .await
                .unwrap()
                .code
            }
        };
        // On Pro no age is asked; on Free, every customer's rule asks it still.
        let on_pro = code("pro").await;
        let (ada, _) = accounts
            .sign_up_person(
                &person("ada", "ada@example.com", "Ada", "Lovelace", None),
                Some(&on_pro),
            )
            .await
            .unwrap();
        assert!(!accounts.missing(&ada.id).await.unwrap().unwrap().any());
        let on_free = code("free").await;
        let refused = accounts
            .sign_up_person(
                &person("grace", "grace@example.com", "Grace", "Hopper", None),
                Some(&on_free),
            )
            .await
            .unwrap_err();
        assert_eq!(refused.code, "invalid_request", "{}", refused.message);
        let (grace, _) = accounts
            .sign_up_person(
                &person(
                    "grace",
                    "grace@example.com",
                    "Grace",
                    "Hopper",
                    Some(AgeBand::SixteenOrSeventeen),
                ),
                Some(&on_free),
            )
            .await
            .unwrap();
        let profile = accounts.profile(&grace.id).await.unwrap().unwrap();
        assert_eq!(profile.age_attested.as_deref(), Some("16_or_older"));
    }
}

#[tokio::test]
async fn staff_are_asked_no_age_and_their_names_as_staffs_rule_says() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        let none = [
            cell(Staff, None, FirstName, Some(NotAsked)),
            cell(Staff, None, LastName, Some(NotAsked)),
        ];
        accounts.set_fields("acct_staff", &none).await.unwrap();
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        accounts
            .claim_builtin(&code, "correct horse battery staple")
            .await
            .unwrap();
        let master = accounts
            .make_master(&person("jesse", "jesse@example.com", "", "", None))
            .await
            .unwrap();
        assert_eq!(master.name, "jesse");
        assert!(!accounts.missing(&master.id).await.unwrap().unwrap().any());
        // A customer given a staff role is staff: their gate asks no age.
        let carol = accounts
            .sign_up_password("carol@example.com", PASSWORD)
            .await
            .unwrap();
        assert!(accounts.missing(&carol.id).await.unwrap().unwrap().age);
        accounts
            .authz()
            .grant(&carol.id, "read-only", "server", None)
            .await
            .unwrap();
        let missing = accounts.missing(&carol.id).await.unwrap().unwrap();
        assert!(
            missing.username && !missing.age && !missing.names,
            "{missing:?}"
        );
    }
}

#[tokio::test]
async fn add_a_customer_asks_their_names_as_their_plans_customers_are_asked() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "closed").await;
        let grace = invite("pro", Some("grace@example.com"));
        // By default staff type both names.
        let refused = accounts
            .provision(&grace, "Grace", "", "acct_staff")
            .await
            .unwrap_err();
        assert_eq!(refused.code, "invalid_name");
        let pro = [
            cell(Customer, Some("pro"), FirstName, Some(Asked)),
            cell(Customer, Some("pro"), LastName, Some(NotAsked)),
        ];
        accounts.set_fields("acct_staff", &pro).await.unwrap();
        let made = accounts
            .provision(&grace, "", "Hopper", "acct_staff")
            .await
            .unwrap();
        let profile = accounts.profile(&made.account.id).await.unwrap().unwrap();
        assert_eq!((profile.first_name, profile.last_name), (None, None));
        // Their welcome still opens, with no first name to greet them by.
        let welcome = accounts.welcome(&made.token).await.unwrap();
        assert_eq!(
            (welcome.email.as_str(), welcome.first_name.as_str()),
            ("grace@example.com", "")
        );
        let missing = accounts.missing(&made.account.id).await.unwrap().unwrap();
        assert!(
            missing.username && missing.age && !missing.names,
            "{missing:?}"
        );
    }
}
