//! Usernames on a hosted hub that lists two suffixes (C13), on the test Postgres: a name is one
//! namespace across the suffixes, a reserved or blocked name is refused with its reason, a
//! tenant holds one, a random name never holds a blocked word, and the address page takes one
//! where the tenant's plan gives it.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::super::{model::HostKind, store};
use crate::commercial::tenancy::tests::{
    access::site_dir,
    hosted::{Hosted, Person, hosted_with},
};
use crate::engine::store::transaction;
use crate::identity::names::{NamesFile, random_name};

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

/// `GET path` as `person`'s browser: status, and the page or where it went.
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

/// The address page's answer for `person`.
async fn address(hub: &Hosted, person: &Person) -> Value {
    let (status, body) = page(hub, Some(person), "/api/v1/tenancy/address").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}

/// `person` takes `label` on `suffix` from the address page: status and answer.
async fn take(hub: &Hosted, person: &Person, label: &str, suffix: &str) -> (StatusCode, Value) {
    let response = hub
        .http
        .post(format!("{}/api/v1/tenancy/address/username", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header(header::COOKIE, &person.cookie)
        .json(&json!({ "label": label, "suffix": suffix }))
        .send()
        .await
        .unwrap();
    let status = response.status();
    (status, response.json().await.unwrap())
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

    // Signed out, the page's answer says to sign in and come back.
    let (status, body) = page(&hub, None, "/api/v1/tenancy/address").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("return_to=%2Faccount%2Faddress"), "{body}");

    // On Free: the address AI apps connect to (on the hub's own port), and a username is a paid
    // plan's.
    let answer = address(&hub, &alice).await;
    let port = hub.url.rsplit_once(':').unwrap().1;
    assert_eq!(
        answer["addresses"][0]["mcp"],
        format!("http://{random}:{port}/mcp")
    );
    assert_eq!(answer["username"]["state"], "paid", "{answer}");
    assert!(answer["username"]["plans"].is_string(), "{answer}");
    let (status, refused) = take(&hub, &alice, "alice", ONE).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(refused["error"]["code"], "plan_limit");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("comes with a paid plan"),
        "{refused}"
    );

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

    // On Starter: both suffixes, the refusals with why, then the username.
    hub.accounts
        .set_plan(&tenant, "starter", "acct_operator")
        .await
        .unwrap();
    let answer = address(&hub, &alice).await;
    assert_eq!(answer["username"]["state"], "open", "{answer}");
    assert_eq!(answer["username"]["suffixes"], json!([ONE, TWO]));
    let (status, refused) = take(&hub, &alice, "adm1n", ONE).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("reads as"),
        "{refused}"
    );
    let (status, refused) = take(&hub, &alice, "b4dword", ONE).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("does not allow"),
        "{refused}"
    );

    // From another site, nothing changes.
    let crossed = hub
        .http
        .post(format!("{}/api/v1/tenancy/address/username", hub.url))
        .header(header::ORIGIN, "https://evil.example")
        .header(header::COOKIE, &alice.cookie)
        .json(&json!({ "label": "alice", "suffix": ONE }))
        .send()
        .await
        .unwrap();
    assert_eq!(crossed.status(), StatusCode::FORBIDDEN);

    let (status, taken) = take(&hub, &alice, "alice", ONE).await;
    assert_eq!(status, StatusCode::OK, "{taken}");
    assert_eq!(taken["recorded"], format!("alice.{ONE}: taken"));
    let answer = &taken["address"];
    let mcps: Vec<&str> = (answer["addresses"].as_array().unwrap().iter())
        .map(|row| row["mcp"].as_str().unwrap())
        .collect();
    assert!(
        mcps.contains(&format!("http://alice.{ONE}:{port}/mcp").as_str()),
        "{answer}"
    );
    assert!(
        mcps.contains(&format!("http://{random}:{port}/mcp").as_str()),
        "{answer}"
    );
    assert_eq!(answer["username"]["state"], "full");
    assert_eq!(answer["username"]["held"], format!("alice.{ONE}"));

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
