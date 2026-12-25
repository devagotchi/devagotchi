//! A machine joining with no join code (free-edition plan, D2): it asks at `/join/device`,
//! its person approves the code it shows on `/device`, signed in, and its poll gets a join
//! code issued to that person's account, never tokens.

use axum::http::header;
use serde_json::{Value, json};

use crate::identity::{accounts::LinkPurpose, web::tests::passkeys::world};

#[tokio::test]
async fn a_machine_joins_for_the_person_who_approves_the_code_it_shows() {
    let world = or_skip!(world());
    let owner = world
        .accounts
        .ensure_owner(None, "Jesse", [1; 16])
        .await
        .unwrap();
    let link = world
        .accounts
        .issue_link(LinkPurpose::Owner, &owner.id)
        .await
        .unwrap();
    let session = world.make_passkey(&world.phone(), &link).await;
    let post = |path: &'static str, body: Value| {
        world
            .http
            .post(format!("{}{path}", world.url))
            .json(&body)
            .send()
    };

    // Only a machine name asks; the terminal's endpoint refuses the machine's client.
    let bad = post("/join/device", json!({ "name": "Not A Name" }))
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);
    assert_eq!(bad.json::<Value>().await.unwrap()["error"], "invalid_name");
    let terminal = world
        .http
        .post(format!("{}/oauth/device", world.url))
        .form(&[("client_id", "devagotchi-machine"), ("scope", "mcp")])
        .send()
        .await
        .unwrap();
    assert_eq!(terminal.status(), 401);

    let started = post("/join/device", json!({ "name": "web-1" }))
        .await
        .unwrap();
    assert_eq!(started.status(), 200);
    assert_eq!(started.headers()[header::CACHE_CONTROL], "no-store");
    let started: Value = started.json().await.unwrap();
    let user_code = started["user_code"].as_str().unwrap().to_string();
    let device_code = started["device_code"].as_str().unwrap().to_string();
    assert_eq!(
        started["verification_uri_complete"],
        format!("{}/device?code={user_code}", world.url)
    );
    let poll = || post("/join/device/token", json!({ "device_code": device_code }));
    let waiting = poll().await.unwrap();
    assert_eq!(waiting.status(), 400);
    assert_eq!(
        waiting.json::<Value>().await.unwrap()["error"],
        "authorization_pending"
    );

    // The page names the machine and the account, and asks to check the code.
    let page = world
        .get(&format!("/device?code={user_code}"), Some(&session))
        .await;
    assert_eq!(page.status(), 200);
    let html = page.text().await.unwrap();
    assert!(
        html.contains("Add web-1?") && html.contains("Jesse") && html.contains(&user_code),
        "{html}"
    );
    let approved = world
        .http
        .post(format!("{}/device", world.url))
        .header(header::COOKIE, &session)
        .header(header::ORIGIN, world.url.clone())
        .form(&[("code", user_code.as_str()), ("decision", "approve")])
        .send()
        .await
        .unwrap();
    assert_eq!(approved.status(), 200);
    assert!(approved.text().await.unwrap().contains("web-1 is approved"));

    // The poll gets a join code for the approver's machine, live and unspent, once.
    let joined = poll().await.unwrap();
    assert_eq!(joined.status(), 200);
    let joined: Value = joined.json().await.unwrap();
    assert_eq!(
        (&joined["device"], &joined["name"]),
        (&json!("web-1"), &json!("web-1"))
    );
    assert!(joined.get("access_token").is_none(), "{joined}");
    let code = joined["code"].as_str().unwrap();
    assert!(code.starts_with("dvg-"), "{joined}");
    assert_eq!(
        world.links.live_code(code).await.unwrap().as_deref(),
        Some("web-1")
    );
    let again = poll().await.unwrap();
    assert_eq!(again.status(), 400);
    assert_eq!(
        again.json::<Value>().await.unwrap()["error"],
        "invalid_grant"
    );
}

#[tokio::test]
async fn a_cancelled_machine_code_joins_nothing() {
    let world = or_skip!(world());
    let owner = world
        .accounts
        .ensure_owner(None, "Jesse", [1; 16])
        .await
        .unwrap();
    let link = world
        .accounts
        .issue_link(LinkPurpose::Owner, &owner.id)
        .await
        .unwrap();
    let session = world.make_passkey(&world.phone(), &link).await;
    let started: Value = world
        .http
        .post(format!("{}/join/device", world.url))
        .json(&json!({ "name": "lab" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cancelled = world
        .http
        .post(format!("{}/device", world.url))
        .header(header::COOKIE, &session)
        .header(header::ORIGIN, world.url.clone())
        .form(&[
            ("code", started["user_code"].as_str().unwrap()),
            ("decision", "deny"),
        ])
        .send()
        .await
        .unwrap();
    assert!(
        cancelled
            .text()
            .await
            .unwrap()
            .contains("The machine was not added")
    );
    let polled = world
        .http
        .post(format!("{}/join/device/token", world.url))
        .json(&json!({ "device_code": started["device_code"] }))
        .send()
        .await
        .unwrap();
    assert_eq!(polled.status(), 400);
    assert_eq!(
        polled.json::<Value>().await.unwrap()["error"],
        "access_denied"
    );
}
