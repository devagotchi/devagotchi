//! The approval page's "How long may {app} work for you?": the lengths it offers, what
//! Connect does with each answer, and the session the code then carries.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::passkeys::world;
use crate::config::{AI_SESSION_HOURS, DEFAULT_AI_SESSION_HOURS};
use crate::identity::{
    accounts::{LinkPurpose, oauth::s256},
    web::ai_session::{self, FIELD},
};
use crate::tenancy::tests::tenants::query_param;
use crate::web::tests::location;

#[test]
fn the_page_offers_one_eight_and_twenty_four_hours_with_eight_checked() {
    let html = ai_session::choices("Test AI");
    assert!(
        html.contains("<legend>How long may Test AI work for you?</legend>"),
        "{html}"
    );
    let radios: Vec<&str> = html
        .split("<input ")
        .skip(1)
        .map(|input| &input[..input.find('>').unwrap()])
        .collect();
    assert_eq!(radios.len(), AI_SESSION_HOURS.len(), "{html}");
    for (radio, hours) in radios.iter().zip(AI_SESSION_HOURS) {
        assert!(
            radio.contains(&format!(
                "type=\"radio\" name=\"{FIELD}\" value=\"{hours}\""
            )),
            "{radio}"
        );
        assert_eq!(
            radio.ends_with(" checked"),
            hours == DEFAULT_AI_SESSION_HOURS,
            "{radio}"
        );
    }
    assert_eq!(DEFAULT_AI_SESSION_HOURS, 8);
    for label in [
        "> 1 hour</label>",
        "> 8 hours</label>",
        "> 24 hours</label>",
    ] {
        assert!(html.contains(label), "{label}: {html}");
    }
}

#[test]
fn connect_with_a_length_not_offered_gets_a_page_that_says_so() {
    let page = ai_session::refused("/oauth/authorize?client_id=x");
    assert_eq!(page.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn connect_refuses_a_length_the_page_did_not_offer_and_keeps_the_one_chosen() {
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
    let redirect = "http://127.0.0.1:9/callback";
    let client: Value = world
        .http
        .post(format!("{}/oauth/register", world.url))
        .json(&json!({ "client_name": "Test AI", "redirect_uris": [redirect] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let client_id = client["client_id"].as_str().unwrap().to_string();
    let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    let resource = format!("{}/mcp", world.url);

    // The page asks, and no longer promises a connection with no end.
    let page = world
        .get(
            &format!(
                "/oauth/authorize?response_type=code&client_id={client_id}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&resource={}",
                crate::web::encode(redirect),
                s256(verifier),
                crate::web::encode(&resource),
            ),
            Some(&session),
        )
        .await;
    assert_eq!(page.status(), 200);
    let html = page.text().await.unwrap();
    assert!(html.contains(&ai_session::choices("Test AI")), "{html}");
    assert!(!html.contains("goes unused for"), "{html}");

    let decide = |decision: &'static str, hours: Option<&'static str>| {
        let mut form = vec![
            ("client_id", client_id.clone()),
            ("redirect_uri", redirect.to_string()),
            ("code_challenge", s256(verifier)),
            ("resource", resource.clone()),
            ("scope", "mcp offline_access".to_string()),
            ("decision", decision.to_string()),
        ];
        form.extend(hours.map(|hours| (FIELD, hours.to_string())));
        // Every switch on, as the page posts them: only the length varies here.
        form.extend(
            crate::identity::web::consent::ALL_ON
                .iter()
                .map(|(name, value)| (*name, value.to_string())),
        );
        world
            .http
            .post(format!("{}/oauth/authorize", world.url))
            .header(header::COOKIE, &session)
            .header(header::ORIGIN, &world.url)
            .form(&form)
            .send()
    };
    for hours in [
        None,
        Some(""),
        Some("2"),
        Some("0"),
        Some("8h"),
        Some("9999"),
    ] {
        let refused = decide("approve", hours).await.unwrap();
        assert_eq!(refused.status(), 400, "{hours:?}");
        let text = refused.text().await.unwrap();
        assert!(text.contains("Choose how long"), "{hours:?}: {text}");
    }
    // Cancel needs no length.
    let denied = decide("deny", None).await.unwrap();
    assert_eq!(
        query_param(&location(&denied), "error").as_deref(),
        Some("access_denied")
    );

    // Twenty-four hours: the code's family ends a day after the exchange, and the audit
    // line says so.
    let approved = decide("approve", Some("24")).await.unwrap();
    assert_eq!(approved.status(), 303);
    let code = query_param(&location(&approved), "code").expect("a code");
    let tokens: Value = world
        .http
        .post(format!("{}/oauth/token", world.url))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", redirect),
            ("client_id", &client_id),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(tokens["access_token"].is_string(), "{tokens}");
    let lengths: Vec<i64> = sqlx::query_scalar(
        "SELECT family_ends_at - created_at FROM oauth_tokens WHERE client = $1",
    )
    .bind(&client_id)
    .fetch_all(world.accounts.store().admin())
    .await
    .unwrap();
    assert_eq!(lengths, vec![24 * 3600, 24 * 3600]);
    let connected: Vec<String> =
        sqlx::query_scalar("SELECT detail FROM tenancy_events WHERE event = 'client.connected'")
            .fetch_all(world.accounts.store().admin())
            .await
            .unwrap();
    assert_eq!(connected, vec!["Test AI for 24 hours".to_string()]);
}
