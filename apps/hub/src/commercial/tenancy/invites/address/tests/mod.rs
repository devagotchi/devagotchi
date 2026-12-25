//! The friendly address an invite proposes (POA&M 322): the labels proposed from who it is for
//! (here); on the test Postgres, what the invite form is told as staff type and what an invite is
//! made with (`form`), and what accepting it gives the space, in the same transaction (`accept`).

mod accept;
mod form;

use std::sync::Arc;

use serde_json::json;

use super::model::{label_from, proposals};
use crate::commercial::tenancy::access::{Admission, model::SIGN_UP};
use crate::commercial::tenancy::invites::model::InviteMake;
use crate::engine::config::{TenancyConfig, TenancyMode};
use crate::engine::store::testing;
use crate::identity::accounts::Accounts;
use crate::identity::accounts::signup::model::{AgeBand, Person};

/// The name spaces' addresses go on in these tests.
const SUFFIX: &str = "hub.example.com";
const PASSWORD: &str = "a long and unusual passphrase";

/// A hosted hub's accounts on `store`, invite only, its spaces under [`SUFFIX`], at
/// `https://hub.example.com`, with a Free plan (the default) that gives a random address only and a
/// Pro plan that includes a friendly one; the built-in word list.
async fn hosted(store: &testing::TestStore) -> (Accounts, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let site = crate::commercial::tenancy::tests::access::site_dir(dir.path(), "site", |value| {
        value["plans"] = json!([
            { "id": "free", "name": "Free", "price": "Free", "free": true, "default": true,
              "limits": { "usernames": 0 } },
            { "id": "pro", "name": "Pro", "price": "$12 a month", "limits": { "usernames": 1 } }
        ]);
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
    let value = Admission::from_word("closed").unwrap().value();
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(value.into()),
    }];
    flags.set("server", SIGN_UP.key, &rules).await.unwrap();
    (accounts.with_flags(flags), dir)
}

/// An invite to `email` on Pro, used once, giving the space `address`.
fn to(email: &str, address: Option<&str>) -> InviteMake {
    InviteMake {
        label: "Grace Hopper".into(),
        uses: Some(1),
        days: 14,
        plan: Some("pro".into()),
        grant: None,
        email: Some(email.into()),
        note: None,
        offers: Vec::new(),
        address: address.map(str::to_string),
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

/// The whole address `label` makes on these tests' hub.
fn url(label: &str) -> String {
    format!("https://{label}.{SUFFIX}")
}

#[test]
fn a_label_is_made_from_a_name_lowercase_without_accents_one_hyphen_between_words() {
    assert_eq!(label_from("Grace Hopper"), "grace-hopper");
    assert_eq!(label_from("  Zoë's Café, Ltd. "), "zoes-cafe-ltd");
    assert_eq!(label_from("ACME — Rockets & Co"), "acme-rockets-co");
    assert_eq!(label_from("Al"), "", "fewer than three letters is no label");
    assert_eq!(label_from("李"), "", "nothing it can spell is no label");
    let long = label_from(&"a".repeat(80));
    assert_eq!(long.len(), 40, "room is left for a number");
}

#[test]
fn proposals_come_from_the_name_else_the_email_then_numbered() {
    let from_name = proposals("Grace Hopper", "grace@example.com");
    assert_eq!(from_name.len(), 9);
    assert_eq!(from_name[0], "grace-hopper");
    assert_eq!(from_name[1], "grace-hopper-2");
    assert_eq!(from_name[8], "grace-hopper-9");
    assert_eq!(proposals("", "Ada.Lovelace@example.com")[0], "ada-lovelace");
    assert_eq!(
        proposals("ada@example.com", "")[0],
        "ada",
        "an address in the name counts by its part before the @"
    );
    assert!(proposals("", "").is_empty());
    assert!(proposals("Al", "").is_empty());
}
