//! Usernames on a hosted hub that lists two suffixes (C13), on the test Postgres: a name is one
//! namespace across the suffixes, a reserved or blocked name is refused with its reason, a
//! tenant holds one, a random name never holds a blocked word, and the address page takes one
//! where the tenant's plan gives it.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::super::{model::HostKind, store};
use crate::identity::names::{NamesFile, random_name};
use crate::store::transaction;
use crate::tenancy::tests::{
    access::site_dir,
    hosted::{Hosted, Person, hosted_with},
};

const ONE: &str = "hub.example";
const TWO: &str = "hub.example.org";

fn domains() -> Vec<String> {
    vec![ONE.to_string(), TWO.to_string()]
}

fn names() -> NamesFile {
    NamesFile {
        reserved: vec!["admin".into()],
        blocked: vec!["badword".into()],
        allowed: Vec::new(),
    }
}

/// The tenant `person`'s token is for.
async fn tenant(hub: &Hosted, person: &Person) -> String {
    let grant = hub.accounts.verify_access(&person.token).await;
    grant.unwrap().unwrap().account.tenant
}

/// A hosted hub on both suffixes serving a site with two plans (Free, the default, gives no
/// username; Starter gives one), its Plans section shown, and `names()` as its word list.
async fn hub() -> Option<Hosted> {
    hosted_with(None, |dir, _| {
        let site = site_dir(dir, "site", |value| {
            value["plans"] = json!([
                { "id": "free", "name": "Free", "price": "Free",
                  "limits": { "projects": 1, "usernames": 0 } },
                { "id": "starter", "name": "Starter", "price": "Ask",
                  "limits": { "usernames": 1 } }
            ]);
            for section in value["landing"]["sections"].as_array_mut().unwrap() {
                if section["id"] == "plans" {
                    section["on"] = json!(true);
                }
            }
        });
        std::fs::create_dir_all(site.join("content")).unwrap();
        std::fs::write(
            site.join("content/names.json"),
            json!({ "reserved": ["admin"], "blocked": ["badword"] }).to_string(),
        )
        .unwrap();
        json!({
            "site": { "dir": site.to_string_lossy() },
            "tenancy": { "mode": "multi", "domains": [ONE, TWO], "starts_per_hour": 100,
                         "anonymous_connect": true }
        })
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_username_is_one_namespace_held_to_the_word_list_and_one_a_tenant() {
    let Some(hub) = hub().await else { return };
    let db = hub.accounts.store();
    let alice = tenant(&hub, &hub.first_connect("Claude").await).await;
    let bob = tenant(&hub, &hub.first_connect("Codex").await).await;
    let (domains, names) = (domains(), names());
    let take = |tenant: &str, label: &str, suffix: &str| {
        let (tenant, label, suffix) = (tenant.to_string(), label.to_string(), suffix.to_string());
        let (domains, names) = (domains.clone(), names.clone());
        async move { store::take_username(db, &tenant, &label, &suffix, &domains, &names, 1).await }
    };

    // Taken as written, kept lowercase, and its host is the tenant's.
    let host = take(&alice, " Jesse ", ONE).await.unwrap();
    assert_eq!(host, format!("jesse.{ONE}"));
    assert_eq!(
        store::tenant_of(db, &host).await.unwrap(),
        Some(alice.clone())
    );

    // A name taken on one suffix is taken on both.
    assert_eq!(
        take(&bob, "jesse", TWO).await.unwrap_err().code,
        "name_taken"
    );
    assert_eq!(
        store::tenant_of(db, &format!("jesse.{TWO}")).await.unwrap(),
        None
    );

    // One username a tenant.
    let held = take(&alice, "another", TWO).await.unwrap_err();
    assert_eq!(held.code, "username_held");
    assert!(held.message.contains(&host), "{}", held.message);

    // Reserved and blocked names, look-alikes too, refused with why.
    let reserved = take(&bob, "adm1n", ONE).await.unwrap_err();
    assert_eq!(reserved.code, "name_reserved");
    assert!(
        reserved.message.contains("reads as \"admin\""),
        "{}",
        reserved.message
    );
    let blocked = take(&bob, "my-b4dw0rd", ONE).await.unwrap_err();
    assert_eq!(blocked.code, "name_blocked");
    assert!(!blocked.message.contains("badword"), "{}", blocked.message);
    for (label, suffix) in [("x", ONE), ("bad_name", ONE), ("bob", "elsewhere.example")] {
        let refused = take(&bob, label, suffix).await.unwrap_err();
        assert_eq!(refused.code, "invalid_name", "{label} on {suffix}");
    }

    // Bob takes one of his own on the other suffix, beside his random name.
    let bobs = take(&bob, "bob-builder", TWO).await.unwrap();
    assert_eq!(bobs, format!("bob-builder.{TWO}"));
    let mut kinds: Vec<&str> = store::hosts_of(db, &bob)
        .await
        .unwrap()
        .into_iter()
        .map(|(_, kind)| kind.as_str())
        .collect();
    kinds.sort();
    assert_eq!(
        kinds,
        [HostKind::Random.as_str(), HostKind::Username.as_str()]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_random_name_never_holds_a_blocked_word() {
    let Some(hub) = hub().await else { return };
    let db = hub.accounts.store();
    let alice = tenant(&hub, &hub.first_connect("Claude").await).await;
    // Every adjective blocked: no pick is clean, so none is given.
    let every_adjective = NamesFile {
        blocked: (0..64u8)
            .map(|a| {
                random_name([a, 0, 0])
                    .split('-')
                    .next()
                    .unwrap()
                    .to_string()
            })
            .collect(),
        ..NamesFile::default()
    };
    let given = transaction!(db, |c| {
        db.scope(c, &alice).await?;
        store::assign_random_in(c, &alice, &domains(), &every_adjective, 1).await
    });
    assert_eq!(given.unwrap_err().code, "names_exhausted");
}

/// `GET path` as `person`'s browser: status and body.
async fn page(hub: &Hosted, person: Option<&Person>, path: &str) -> (StatusCode, String) {
    let mut request = hub.http.get(format!("{}{path}", hub.url));
    if let Some(person) = person {
        request = request.header(header::COOKIE, &person.cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status();
    let location = response
        .headers()
        .get(header::LOCATION)
        .map(|value| value.to_str().unwrap().to_string());
    let body = response.text().await.unwrap();
    (status, location.unwrap_or(body))
}

/// The username form posted by `person`'s browser: status, and the page or where it went.
async fn post(hub: &Hosted, person: &Person, label: &str, suffix: &str) -> (StatusCode, String) {
    let form = [("label", label), ("suffix", suffix)];
    let response = hub
        .form("/account/username", Some(&person.cookie), &form)
        .await;
    let status = response.status();
    let location = response
        .headers()
        .get(header::LOCATION)
        .map(|value| value.to_str().unwrap().to_string());
    (status, location.unwrap_or(response.text().await.unwrap()))
}

#[tokio::test(flavor = "multi_thread")]
async fn the_address_page_takes_a_username_where_the_plan_gives_one() {
    let Some(hub) = hub().await else { return };
    let alice = hub.first_connect("Claude").await;
    let tenant = tenant(&hub, &alice).await;
    let random = store::hosts_of(hub.accounts.store(), &tenant)
        .await
        .unwrap()[0]
        .0
        .clone();

    // Signed out, the page sends you to sign in and back.
    let (status, location) = page(&hub, None, "/account/address").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert!(
        location.contains("return_to=/account/address"),
        "{location}"
    );

    // On Free: the address AI apps connect to, and a username is a paid plan's.
    let (status, body) = page(&hub, Some(&alice), "/account/address").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains(&format!("http://{random}/mcp")), "{body}");
    assert!(
        body.contains("id=\"paid\"") && !body.contains("id=\"username\""),
        "{body}"
    );
    let (status, body) = post(&hub, &alice, "alice", ONE).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains("comes with a paid plan"), "{body}");

    // The account page leads here.
    let (_, account) = page(&hub, Some(&alice), "/account").await;
    assert!(account.contains("href=\"/account/address\""), "{account}");

    // A plan card lists what a plan has: Free's none is not said, Starter's one is.
    let (_, landing) = page(&hub, None, "/").await;
    assert!(
        landing.contains("<li>1 username for your hub's address</li>"),
        "{landing}"
    );
    assert!(!landing.contains("0 usernames"), "{landing}");

    // On Starter: the form, its refusals with why, then the username.
    hub.accounts
        .set_plan(&tenant, "starter", "acct_operator")
        .await
        .unwrap();
    let (_, body) = page(&hub, Some(&alice), "/account/address").await;
    assert!(body.contains("id=\"username\""), "{body}");
    assert!(body.contains(&format!("<option>{TWO}</option>")), "{body}");
    let (status, body) = post(&hub, &alice, "adm1n", ONE).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains("reads as"), "{body}");
    let (status, body) = post(&hub, &alice, "b4dword", ONE).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains("does not allow"), "{body}");

    // From another site, nothing changes.
    let crossed = hub
        .http
        .post(format!("{}/account/username", hub.url))
        .header(header::ORIGIN, "https://evil.example")
        .header(header::COOKIE, &alice.cookie)
        .form(&[("label", "alice"), ("suffix", ONE)])
        .send()
        .await
        .unwrap();
    assert_eq!(crossed.status(), StatusCode::FORBIDDEN);

    let (status, location) = post(&hub, &alice, "alice", ONE).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location, "/account/address");
    let (_, body) = page(&hub, Some(&alice), "/account/address").await;
    assert!(body.contains(&format!("http://alice.{ONE}/mcp")), "{body}");
    assert!(body.contains(&format!("http://{random}/mcp")), "{body}");
    assert!(!body.contains("id=\"username\""), "{body}");

    // The username's host is Alice's hub: her AI connects there.
    let metadata: Value = hub
        .http
        .get(format!(
            "{}/.well-known/oauth-protected-resource/mcp",
            hub.url
        ))
        .header(header::HOST, format!("alice.{ONE}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(metadata["resource"], format!("http://alice.{ONE}/mcp"));
}
