//! Names a hosted hub shows (C13, decision 5), on the test Postgres: an account is never named
//! by its email or a word the site blocks; a display name, a preferred name and an
//! organisation's name are held to the site's word list as the hub serves it now; a person who
//! gave no name is never greeted by their email; and migration 0054 renames an account its
//! email named.

use serde_json::json;

use crate::commercial::tenancy::tests::{
    access::site_dir,
    hosted::{Hosted, hosted_with},
};
use crate::engine::store::transaction;
use crate::identity::{
    Subject,
    accounts::identities::{Proven, UNNAMED},
    preferences::Preferences,
};

/// A hosted hub whose site blocks `badword`.
async fn hub() -> Option<Hosted> {
    hosted_with(None, |dir, _| {
        let site = site_dir(dir, "site", |_| {});
        std::fs::create_dir_all(site.join("content")).unwrap();
        std::fs::write(
            site.join("content/names.json"),
            json!({ "blocked": ["badword"] }).to_string(),
        )
        .unwrap();
        json!({ "site": { "dir": site.to_string_lossy() } })
    })
    .await
}

fn google(subject: &str, name: Option<&str>) -> Proven {
    Proven {
        provider: "google".into(),
        subject: subject.into(),
        verified_email: Some(format!("{subject}@example.org")),
        name: name.map(str::to_string),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_is_never_named_by_its_email_nor_a_blocked_word() {
    let Some(hub) = hub().await else { return };
    for (subject, given, named) in [
        ("g-1", None, UNNAMED),
        ("g-2", Some("g-2@example.org"), UNNAMED),
        ("g-3", Some("B4dw0rd Fan"), UNNAMED),
        ("g-4", Some("  Sam Smith "), "Sam Smith"),
    ] {
        let account = hub
            .accounts
            .sign_in_identity(&google(subject, given))
            .await
            .unwrap();
        assert_eq!(account.name, named, "{subject}");
    }

    // An account given a name is held to the same list.
    let id = crate::identity::accounts::new_account_id([7; 16]);
    for (name, code) in [
        ("Mr B\u{e4}dword", "name_blocked"),
        ("x@y.example", "name_is_email"),
    ] {
        let refused = hub.accounts.create(&id, name, false).await.unwrap_err();
        assert_eq!(refused.code, code, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_preferred_name_is_held_to_the_site_as_it_is_served_now() {
    let Some(hub) = hub().await else { return };
    let account = hub
        .accounts
        .sign_in_identity(&google("p-1", Some("Pat")))
        .await
        .unwrap();
    let preferences = hub.hub.boards.preferences().unwrap();
    let named = |name: &str| Preferences {
        name: Some(name.to_string()),
        ..Preferences::default()
    };
    for (name, code) in [
        ("b@dword", "name_blocked"),
        ("pat@example.org", "name_is_email"),
    ] {
        let refused = preferences
            .save(&account.tenant, &account.id, &named(name))
            .await
            .unwrap_err();
        assert_eq!(refused.code, code, "{name}");
    }
    preferences
        .save(&account.tenant, &account.id, &named("Ada"))
        .await
        .unwrap();

    // The site now blocks the name Pat already has: a new name is refused, while the kept one
    // still saves with another choice on the form.
    let site = site_dir(hub.dir.path(), "later", |_| {});
    std::fs::create_dir_all(site.join("content")).unwrap();
    std::fs::write(
        site.join("content/names.json"),
        json!({ "blocked": ["badword", "ada"] }).to_string(),
    )
    .unwrap();
    let later = crate::site::Site::load(&site).unwrap();
    hub.config.site_cell().set(std::sync::Arc::new(later));
    let mut kept = named("Ada");
    kept.allow_days = 7;
    preferences
        .save(&account.tenant, &account.id, &kept)
        .await
        .unwrap();
    let refused = preferences
        .save(&account.tenant, &account.id, &named("Adah"))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "name_blocked");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_organisation_is_held_to_the_word_list() {
    let Some(hub) = hub().await else { return };
    let account = hub
        .accounts
        .sign_in_identity(&google("o-1", Some("Owen")))
        .await
        .unwrap();
    let orgs = hub.hub.boards.orgs().unwrap();
    for (slug, name) in [("badword-inc", "Fine"), ("fine-inc", "The B4dword Club")] {
        let refused = orgs.create(&account.id, slug, name).await.unwrap_err();
        assert_eq!(refused.code, "name_blocked", "{slug} {name}");
    }
    orgs.create(&account.id, "fine-inc", "Fine Inc")
        .await
        .unwrap();
}

fn subject(name: Option<&str>) -> Subject {
    Subject {
        id: "acct_x".into(),
        via: "hub",
        name: name.map(str::to_string),
        tenant: None,
        org: None,
        provisional_until: None,
        agent: None,
        claim_code: None,
        provisional_warning: false,
        access: None,
        client: None,
    }
}

#[test]
fn someone_who_gave_no_name_is_never_greeted_by_their_email() {
    let given = |name: Option<&str>| crate::identity::web::me::given_name(&subject(name));
    assert_eq!(given(Some("jesse.smith")).as_deref(), Some("Jesse"));
    assert_eq!(given(Some("Ada Lovelace")).as_deref(), Some("Ada"));
    for none in [None, Some(""), Some(UNNAMED), Some("jesse@example.org")] {
        assert_eq!(given(none), None, "{none:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn migration_0054_renames_an_account_its_email_named() {
    let Some(hub) = hub().await else { return };
    let named = hub
        .accounts
        .sign_in_identity(&google("m-1", Some("Mo")))
        .await
        .unwrap();
    let kept = hub
        .accounts
        .sign_in_identity(&google("m-2", Some("Kim")))
        .await
        .unwrap();
    let sql = include_str!("../../../migrations/0054_names.sql");
    let rename = &sql[sql.find("UPDATE").unwrap()..];
    let db = hub.accounts.store();
    for account in [&named, &kept] {
        let tenant = account.tenant.clone();
        let id = account.id.clone();
        // As an account made before C13 was: its email for its name (one in upper case).
        let stood_in = if id == named.id {
            "M-1@Example.org"
        } else {
            "Kim"
        };
        let name: String = transaction!(db, |c| {
            db.scope(c, &tenant).await?;
            sqlx::query("UPDATE auth_accounts SET name = $2 WHERE id = $1")
                .bind(&id)
                .bind(stood_in)
                .execute(&mut *c)
                .await?;
            sqlx::query(rename).execute(&mut *c).await?;
            Ok(
                sqlx::query_scalar("SELECT name FROM auth_accounts WHERE id = $1")
                    .bind(&id)
                    .fetch_one(&mut *c)
                    .await?,
            )
        })
        .unwrap();
        let expected = if id == named.id { UNNAMED } else { "Kim" };
        assert_eq!(name, expected, "{id}");
    }
}
