//! Every space's automatic address, as M1's journey walks it: the owner's own space answers at
//! their username's address the moment their master account is made (and at the next start, for a
//! master account made before the hub listed a suffix), everyone else's at its random name; no
//! space takes a part's name or a label of the suffix; and the edge gets a certificate for a live
//! space's address under the suffix, and for no other name there. Over HTTP on the test Postgres.

use axum::http::{StatusCode, header};
use serde_json::json;

use super::super::{model::HostKind, store};
use crate::identity::accounts::signup::model::{AgeBand, Person};
use crate::store::transaction;
use crate::tenancy::tests::hosted::{Hosted, hosted_with};

const SUFFIX: &str = "hub.example";

fn tenancy(domains: &[&str]) -> serde_json::Value {
    json!({ "mode": "multi", "domains": domains, "starts_per_hour": 100,
        "anonymous_connect": true })
}

async fn hub_on(store: Option<&str>, domains: &[&str]) -> Option<Hosted> {
    let tenancy = tenancy(domains);
    hosted_with(store, move |_, _| json!({ "tenancy": tenancy })).await
}

/// The claim, as its page makes it: the built-in account's password, then the master account
/// `username`. The master account's id.
async fn claimed(hub: &Hosted, username: &str) -> String {
    let accounts = &hub.accounts;
    let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
    accounts
        .claim_builtin(&code, "correct horse battery staple")
        .await
        .unwrap();
    accounts
        .make_master(&Person {
            username: username.into(),
            email: format!("{username}@example.com"),
            first_name: "Ada".into(),
            last_name: "Lovelace".into(),
            password: "a quiet lantern by the orchard".into(),
            age: AgeBand::EighteenOrOlder,
        })
        .await
        .unwrap()
        .id
}

async fn ask(hub: &Hosted, name: &str) -> StatusCode {
    hub.http
        .get(format!("{}/tls/ask?domain={name}", hub.url))
        .header(header::HOST, "hub:8787")
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_owners_space_answers_at_their_username_and_everyone_elses_at_a_random_name() {
    let Some(hub) = hub_on(None, &[SUFFIX]).await else {
        return;
    };
    let db = hub.accounts.store();
    let home = hub.accounts.home_tenant().await.unwrap();
    // The home tenant has its random name from the store's opening.
    let before = store::hosts_of(db, &home).await.unwrap();
    assert_eq!(before.len(), 1, "{before:?}");
    assert_eq!(before[0].1, HostKind::Random);

    claimed(&hub, "Ada").await;
    let mut after = store::hosts_of(db, &home).await.unwrap();
    after.sort_by_key(|(_, kind)| *kind == HostKind::Username);
    assert_eq!(
        after,
        [
            before[0].clone(),
            (format!("ada.{SUFFIX}"), HostKind::Username)
        ]
    );

    // A second person's space: its random name alone (their plan's username is ADR 0027's
    // entitlement, not yet).
    let grace = hub.first_connect("Codex").await;
    let tenant = hub
        .accounts
        .verify_access(&grace.token)
        .await
        .unwrap()
        .unwrap()
        .account
        .tenant;
    let theirs = store::hosts_of(db, &tenant).await.unwrap();
    assert_eq!(theirs.len(), 1, "{theirs:?}");
    assert_eq!(theirs[0].1, HostKind::Random);

    // Both answer for certificates; a name nobody holds under the suffix does not.
    for host in [&after[0].0, &after[1].0, &theirs[0].0] {
        assert_eq!(ask(&hub, host).await, StatusCode::OK, "{host}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_owner_made_before_the_hub_listed_a_suffix_gets_their_address_at_the_next_start() {
    let Some(url) = crate::store::testing::empty_postgres().await else {
        return;
    };
    let first = hub_on(Some(&url), &[]).await.unwrap();
    claimed(&first, "ada").await;
    let home = first.accounts.home_tenant().await.unwrap();
    assert!(
        store::hosts_of(first.accounts.store(), &home)
            .await
            .unwrap()
            .is_empty()
    );
    drop(first);

    let again = hub_on(Some(&url), &[SUFFIX]).await.unwrap();
    let mut hosts = store::hosts_of(again.accounts.store(), &home)
        .await
        .unwrap();
    hosts.sort_by_key(|(_, kind)| *kind == HostKind::Username);
    let kinds: Vec<HostKind> = hosts.iter().map(|(_, kind)| *kind).collect();
    assert_eq!(kinds, [HostKind::Random, HostKind::Username], "{hosts:?}");
    assert_eq!(hosts[1].0, format!("ada.{SUFFIX}"));
    // A third start changes nothing.
    drop(again);
    let third = hub_on(Some(&url), &[SUFFIX]).await.unwrap();
    let mut held = store::hosts_of(third.accounts.store(), &home)
        .await
        .unwrap();
    held.sort_by_key(|(_, kind)| *kind == HostKind::Username);
    assert_eq!(held, hosts);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_space_takes_a_parts_name_or_a_label_of_the_suffix() {
    let Some(hub) = hub_on(None, &["hub.example.com"]).await else {
        return;
    };
    let alice = hub.first_connect("Claude").await;
    let tenant = hub
        .accounts
        .verify_access(&alice.token)
        .await
        .unwrap()
        .unwrap()
        .account
        .tenant;
    let domains = ["hub.example.com".to_string()];
    let names = hub.config.site().names.clone();
    let take = |label: &'static str| {
        let (db, tenant, domains, names) = (hub.accounts.store(), &tenant, &domains, &names);
        async move {
            store::take_username(db, tenant, label, "hub.example.com", domains, names, 1).await
        }
    };
    for kept in [
        "site", "app", "auth", "mcp", "api", "ops", "www", "admin", "mail", "status", "docs",
        "blog", "help", "hub", "example", "com", "0ps",
    ] {
        let refused = take(kept).await.unwrap_err();
        assert_eq!(refused.code, "name_reserved", "{kept}: {}", refused.message);
    }
    assert_eq!(
        take("alice-space").await.unwrap(),
        "alice-space.hub.example.com"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_edge_gets_a_certificate_for_a_live_spaces_address_and_no_other_name_under_the_suffix()
{
    let Some(hub) = hub_on(None, &[SUFFIX]).await else {
        return;
    };
    let alice = hub.first_connect("Claude").await;
    let tenant = hub
        .accounts
        .verify_access(&alice.token)
        .await
        .unwrap()
        .unwrap()
        .account
        .tenant;
    let db = hub.accounts.store();
    let random = store::hosts_of(db, &tenant).await.unwrap()[0].0.clone();
    let username = store::take_username(
        db,
        &tenant,
        "alice-space",
        SUFFIX,
        &[SUFFIX.to_string()],
        &Default::default(),
        1,
    )
    .await
    .unwrap();
    for name in [random.as_str(), username.as_str(), &random.to_uppercase()] {
        assert_eq!(ask(&hub, name).await, StatusCode::OK, "{name}");
    }
    // Wildcard DNS sends every name under the suffix here: none but a space's gets a certificate.
    for name in [
        format!("nobody-here-11.{SUFFIX}"),
        SUFFIX.to_string(),
        format!("deeper.{random}"),
        "stranger.example.sh".to_string(),
    ] {
        assert_eq!(ask(&hub, &name).await, StatusCode::NOT_FOUND, "{name}");
    }
    // A space that is disabled has no live address.
    transaction!(db, |c| {
        sqlx::query("UPDATE tenancy_tenants SET disabled_at = 1 WHERE id = $1")
            .bind(&tenant)
            .execute(&mut *c)
            .await?;
        Ok(())
    })
    .unwrap();
    assert_eq!(ask(&hub, &random).await, StatusCode::NOT_FOUND);
    assert_eq!(ask(&hub, &username).await, StatusCode::NOT_FOUND);
}
