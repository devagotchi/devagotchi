//! The rule as data: its defaults are today's rule, a plan's cells apply to that plan alone, the
//! locked fields hold whatever is kept, and a change is kept, read back and recorded on the home
//! tenant's chain with who made it, or refused whole in plain words.

use super::super::model::{
    AccountField::{Age, Email, FirstName, LastName, Username},
    AccountKind::{Customer, Staff},
    Ask::{Asked, NotAsked, Required},
    CHANGED_EVENT, FieldAsks, Kept, LockReason, change_of, detail_of, locked, resolve,
};
use super::{cell, hosted};
use crate::engine::store::testing;

const EVERYTHING: FieldAsks = FieldAsks {
    first_name: Required,
    last_name: Required,
    username: Required,
    email: Required,
    age: Required,
};

fn kept(
    kind: super::AccountKind,
    plan: Option<&str>,
    field: super::AccountField,
    ask: super::Ask,
) -> Kept {
    Kept {
        kind,
        plan: plan.map(str::to_string),
        field,
        ask,
    }
}

#[test]
fn the_defaults_are_todays_rule() {
    // Every customer is asked everything; staff their names, username and email, and no age.
    assert_eq!(FieldAsks::default_for(Customer), EVERYTHING);
    assert_eq!(
        FieldAsks::default_for(Staff),
        FieldAsks {
            age: NotAsked,
            ..EVERYTHING
        }
    );
    // Nothing kept: what each path asks is the default, on any plan.
    assert_eq!(resolve(&[], Customer, None), EVERYTHING);
    assert_eq!(resolve(&[], Customer, Some("pro")), EVERYTHING);
    assert_eq!(resolve(&[], Staff, None).age, NotAsked);
}

#[test]
fn a_plans_cells_apply_to_that_plan_alone_over_every_customers() {
    let set = [
        kept(Customer, None, FirstName, Asked),
        kept(Customer, Some("pro"), Age, NotAsked),
        kept(Customer, Some("pro"), FirstName, Required),
    ];
    let every = resolve(&set, Customer, None);
    assert_eq!((every.first_name, every.age), (Asked, Required));
    let free = resolve(&set, Customer, Some("free"));
    assert_eq!((free.first_name, free.age), (Asked, Required));
    let pro = resolve(&set, Customer, Some("pro"));
    assert_eq!((pro.first_name, pro.age), (Required, NotAsked));
    assert_eq!(resolve(&set, Staff, None), FieldAsks::default_for(Staff));
}

#[test]
fn the_locked_fields_hold_whatever_is_kept() {
    assert_eq!(
        locked(Customer, Email),
        Some((Required, LockReason::SignIn))
    );
    assert_eq!(locked(Staff, Email), Some((Required, LockReason::SignIn)));
    assert_eq!(
        locked(Customer, Username),
        Some((Required, LockReason::BothSignIn))
    );
    assert_eq!(locked(Staff, Age), Some((NotAsked, LockReason::StaffNoAge)));
    assert_eq!(locked(Customer, Age), None);
    assert_eq!(locked(Staff, LastName), None);
    let set = [
        kept(Customer, None, Email, NotAsked),
        kept(Customer, Some("pro"), Username, Asked),
        kept(Staff, None, Age, Required),
    ];
    assert_eq!(resolve(&set, Customer, Some("pro")), EVERYTHING);
    assert_eq!(resolve(&set, Staff, None).age, NotAsked);
}

#[test]
fn a_change_reads_back_from_the_chain_as_it_was_made() {
    let changes = [
        cell(Customer, None, FirstName, Some(NotAsked)),
        cell(Customer, Some("pro"), Age, None),
        cell(Staff, None, LastName, Some(Asked)),
    ];
    for change in changes {
        let detail = detail_of(&change);
        assert_eq!(change_of(&detail), Some(change), "{detail}");
    }
    assert_eq!(
        detail_of(&cell(Customer, Some("pro"), Age, None)),
        "customer:pro age = as_customers"
    );
    assert_eq!(change_of("nobody age = required"), None);
}

#[tokio::test]
async fn staff_set_the_rule_and_each_change_is_on_the_chain_with_who_made_it() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        assert!(accounts.field_cells().await.unwrap().is_empty());
        let changed = accounts
            .set_fields(
                "acct_staff",
                &[
                    cell(Customer, None, FirstName, Some(Asked)),
                    cell(Customer, Some("pro"), Age, Some(NotAsked)),
                    cell(Staff, None, LastName, Some(NotAsked)),
                ],
            )
            .await
            .unwrap();
        assert_eq!(changed, 3);
        let pro = accounts.fields_for(Customer, Some("pro")).await.unwrap();
        assert_eq!((pro.first_name, pro.age), (Asked, NotAsked));
        assert_eq!(accounts.customer_fields(None).await.unwrap().age, Required);
        assert_eq!(
            accounts.fields_for(Staff, None).await.unwrap().last_name,
            NotAsked
        );
        let home = accounts.home_tenant().await.unwrap();
        let events = accounts.events_of(&home, CHANGED_EVENT, 10).await.unwrap();
        let mut said: Vec<_> = events.iter().map(|event| event.detail.as_str()).collect();
        said.sort_unstable();
        assert_eq!(
            said,
            [
                "customer first_name = asked",
                "customer:pro age = not_asked",
                "staff last_name = not_asked",
            ]
        );
        assert!(events.iter().all(|event| event.actor == "acct_staff"));

        // The same again changes nothing and records nothing; back to the default, or a plan's
        // cell back to every customer's, keeps no row.
        let same = [cell(Customer, None, FirstName, Some(Asked))];
        assert_eq!(accounts.set_fields("acct_staff", &same).await.unwrap(), 0);
        let back = [
            cell(Customer, None, FirstName, Some(Required)),
            cell(Customer, Some("pro"), Age, None),
            cell(Staff, None, LastName, Some(Required)),
        ];
        assert_eq!(accounts.set_fields("acct_other", &back).await.unwrap(), 3);
        assert!(accounts.field_cells().await.unwrap().is_empty());
        let events = accounts.events_of(&home, CHANGED_EVENT, 10).await.unwrap();
        assert_eq!(events.len(), 6);
        assert_eq!(events[0].actor, "acct_other");
    }
}

#[tokio::test]
async fn a_locked_or_unknown_cell_is_refused_in_plain_words_and_nothing_is_kept() {
    for store in testing::stores().await {
        let (accounts, _dir) = hosted(&store, "open").await;
        let fine = cell(Customer, None, LastName, Some(NotAsked));
        let cases = [
            (
                cell(Customer, None, Email, Some(Asked)),
                "field_locked",
                "always required",
            ),
            (
                cell(Staff, None, Username, Some(NotAsked)),
                "field_locked",
                "sign in",
            ),
            (
                cell(Staff, None, Age, Some(Required)),
                "field_locked",
                "never asked of staff",
            ),
            (
                cell(Customer, Some("pro"), Email, None),
                "field_locked",
                "password resets",
            ),
            (
                cell(Staff, Some("pro"), FirstName, Some(Asked)),
                "invalid_request",
                "no plan",
            ),
            (
                cell(Customer, Some("gold"), FirstName, Some(Asked)),
                "unknown_plan",
                "gold",
            ),
            (
                cell(Customer, None, FirstName, None),
                "invalid_request",
                "Required, Asked or Not asked",
            ),
            (fine.clone(), "invalid_request", "once per row"),
        ];
        for (bad, code, says) in cases {
            let refused = accounts
                .set_fields("acct_staff", &[fine.clone(), bad.clone()])
                .await
                .unwrap_err();
            assert_eq!(refused.code, code, "{bad:?}: {}", refused.message);
            assert!(refused.message.contains(says), "{}", refused.message);
            assert!(
                refused.message.contains("Nothing was changed"),
                "{}",
                refused.message
            );
        }
        assert!(
            accounts.field_cells().await.unwrap().is_empty(),
            "all or none"
        );
        let home = accounts.home_tenant().await.unwrap();
        assert!(
            accounts
                .events_of(&home, CHANGED_EVENT, 10)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
