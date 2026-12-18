//! The operations panel's first run (commercial-launch 1.7): a hosted hub on an IP address and
//! port is claimed with the built-in account's password before the founder's own account, and
//! the built-in account signs in only at the panel's own address.

use axum::http::header;
use serde_json::{Value, json};

use super::passkey_world::{cookie, world_hosted};

const BUILTIN_PASSWORD: &str = "correct horse battery";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_panel_is_claimed_with_the_built_in_password_and_it_signs_in_only_there() {
    let world = or_skip!(world_hosted());
    assert_eq!(world.config.panel_url(), Some(world.url.as_str()));

    // The claim page asks for the built-in account's password and offers no passkey.
    let page = world.get("/claim", None).await.text().await.unwrap();
    assert!(page.contains("id=\"claim-builtin\""), "{page}");
    assert!(page.contains("autocomplete=\"username\" value=\"admin\""));
    assert!(
        !page.contains("passkey-claim"),
        "no passkey on an IP address"
    );

    let code = world
        .accounts
        .issue_claim_code()
        .await
        .unwrap()
        .unwrap()
        .code;
    let without = world.post("/claim", None, json!({ "code": code })).await;
    assert_eq!(without.status(), 400);
    let without: Value = without.json().await.unwrap();
    assert_eq!(without["error"], "builtin_password", "{without}");
    assert!(
        world.accounts.owner().await.unwrap().is_none(),
        "a claim without it makes nothing"
    );

    let claimed = world
        .post(
            "/claim",
            None,
            json!({ "code": code, "name": "Jesse", "builtin_password": BUILTIN_PASSWORD }),
        )
        .await;
    assert_eq!(claimed.status(), 200);
    let claimed: Value = claimed.json().await.unwrap();
    let codes: Vec<String> = claimed["recovery_codes"]
        .as_array()
        .expect("the built-in account's recovery codes, shown once")
        .iter()
        .map(|code| code.as_str().unwrap().to_string())
        .collect();
    assert_eq!(codes.len(), 10);
    assert!(
        claimed["link"]
            .as_str()
            .is_some_and(|link| !link.is_empty())
    );
    let owner = world
        .accounts
        .owner()
        .await
        .unwrap()
        .expect("the founder's account");
    assert_eq!(owner.name, "Jesse");
    let builtin = world
        .accounts
        .role_holders()
        .await
        .unwrap()
        .into_iter()
        .find(|holder| holder.granted_by == "claim")
        .expect("the built-in account holds the operator role")
        .account;
    assert!(
        world.config.is_operator(&builtin),
        "the running hub knows it at once"
    );

    // At the panel's own address, it signs in.
    let at_panel = sign_in(&world, None).await;
    assert_eq!(at_panel.status(), 303);
    let session = cookie(&at_panel, "dg_session").expect("a session at the panel");
    let me: Value = world
        .get("/api/v1/me", Some(&session))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(me["subject"], builtin.as_str());

    // Anywhere else (the product's public host), its right password is refused, saying where.
    let elsewhere = sign_in(&world, Some("app.example.test")).await;
    assert_eq!(elsewhere.status(), 403);
    assert!(cookie(&elsewhere, "dg_session").is_none());
    let said = elsewhere.text().await.unwrap();
    assert!(said.contains("only at the operations panel"), "{said}");
}

/// The built-in account's password sign-in, as the panel's page posts it, with the `Host` a
/// browser on `host` would send (the panel's own when `None`).
async fn sign_in(world: &super::passkey_world::World, host: Option<&str>) -> reqwest::Response {
    let mut request = world
        .http
        .post(format!("{}/auth/password", world.url))
        .header(header::ORIGIN, &world.url)
        .form(&[
            ("email", "admin"),
            ("password", BUILTIN_PASSWORD),
            ("return_to", "/account"),
        ]);
    if let Some(host) = host {
        request = request.header(header::HOST, host);
    }
    request.send().await.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recovery_code_signs_the_built_in_account_in_once_and_only_on_the_panel() {
    let world = or_skip!(world_hosted());
    let code = world
        .accounts
        .issue_claim_code()
        .await
        .unwrap()
        .unwrap()
        .code;
    let claimed = world
        .accounts
        .claim(&code, None, Some(BUILTIN_PASSWORD))
        .await
        .unwrap();
    let sign_in = |host: Option<&'static str>, code: String| {
        let world = &world;
        async move {
            let mut request = world
                .http
                .post(format!("{}/auth/recovery", world.url))
                .header(header::ORIGIN, &world.url)
                .form(&[
                    ("login", "admin"),
                    ("code", code.as_str()),
                    ("return_to", "/account"),
                ]);
            if let Some(host) = host {
                request = request.header(header::HOST, host);
            }
            request.send().await.unwrap()
        }
    };
    // The sign-in page offers it on the panel.
    let page = world.get("/auth/login", None).await.text().await.unwrap();
    assert!(page.contains("href=\"/auth/recovery\""), "{page}");

    let elsewhere = sign_in(Some("app.example.test"), claimed.recovery_codes[1].clone()).await;
    assert_eq!(elsewhere.status(), 403);
    assert!(cookie(&elsewhere, "dg_session").is_none());

    let first = sign_in(None, claimed.recovery_codes[0].clone()).await;
    assert_eq!(first.status(), 303);
    assert!(cookie(&first, "dg_session").is_some());
    let again = sign_in(None, claimed.recovery_codes[0].clone()).await;
    assert_eq!(again.status(), 400, "a code works once");
}
