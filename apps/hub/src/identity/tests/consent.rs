//! `GET /api/v1/identity/consent` over HTTP, as the connect screen calls it: the typed answer
//! for a request that checks out, and each refusal with its `next`. The helpers here connect an
//! AI client with the switches a person leaves on (`scoped_tools.rs` uses them). On the test
//! Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{
    Hosted, Person, hosted_with, query_param, set_cookie, web_encode,
};
use crate::identity::accounts::oauth::s256;
use crate::identity::http::IDENTITY_CONSENT_GET;
use crate::identity::model::{ConsentAnswer, NEVER, Scope};
use crate::identity::service::Scopes;
use crate::identity::web::{ai_session, consent};

pub(super) const REDIRECT: &str = "http://127.0.0.1:9/callback";

fn verifier() -> String {
    "v".repeat(64)
}

/// A client registered as `app`: its id.
pub(super) async fn register(hub: &Hosted, app: &str) -> String {
    let registered: Value = hub
        .http
        .post(format!("{}/oauth/register", hub.url))
        .json(&json!({ "client_name": app, "redirect_uris": [REDIRECT] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    registered["client_id"].as_str().unwrap().to_string()
}

/// The authorization request `client` sends, asking for `scope`.
pub(super) fn request(hub: &Hosted, client: &str, scope: &str) -> String {
    format!(
        "response_type=code&client_id={client}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state=s1&resource={}&scope={}",
        web_encode(REDIRECT),
        s256(&verifier()),
        web_encode(&format!("{}/mcp", hub.url)),
        web_encode(scope),
    )
}

/// Someone new connects `app`, which asks for `scope`, leaving on only the switches `on`:
/// the approval page, Connect, the code back at the client, its tokens. The token answer's
/// `scope` comes back with the person.
pub(super) async fn connect_with(
    hub: &Hosted,
    app: &str,
    scope: &str,
    on: &[Scope],
) -> (Person, String) {
    let (person, tokens, _) = connect_tokens(hub, app, scope, on).await;
    (person, tokens["scope"].as_str().unwrap().to_string())
}

/// `connect_with`, with the whole token answer and the client's id.
pub(super) async fn connect_tokens(
    hub: &Hosted,
    app: &str,
    scope: &str,
    on: &[Scope],
) -> (Person, Value, String) {
    let client = register(hub, app).await;
    let page = hub
        .get(
            &format!("/oauth/authorize?{}", request(hub, &client, scope)),
            None,
        )
        .await;
    let (status, page) = Hosted::text(page).await;
    assert_eq!(status, 200, "{page}");
    // The screen draws the consent JSON's switches, each named by the field the form sends.
    let answer: ConsentAnswer = consent_for(hub, &request(hub, &client, scope))
        .await
        .json()
        .await
        .unwrap();
    let asked = Scopes::asked(Some(scope));
    for each in asked.list() {
        assert!(
            answer
                .scopes
                .iter()
                .any(|shown| shown.id == each && shown.field == consent::field(each)),
            "a switch for {each:?}: {answer:?}"
        );
    }
    let mcp = format!("{}/mcp", hub.url);
    let (challenge, claim) = (s256(&verifier()), asked.claim());
    let fields: Vec<String> = on.iter().map(|scope| consent::field(*scope)).collect();
    let mut form = vec![
        ("client_id", client.clone()),
        ("redirect_uri", REDIRECT.to_string()),
        ("code_challenge", challenge),
        ("resource", mcp),
        ("scope", claim),
        ("state", "s1".to_string()),
        ("decision", "approve".to_string()),
        (ai_session::FIELD, "8".to_string()),
        (consent::SHOWN, "1".to_string()),
    ];
    for field in &fields {
        form.push((field.as_str(), "on".to_string()));
    }
    let answer = hub
        .http
        .post(format!("{}/oauth/authorize", hub.url))
        .header(axum::http::header::ORIGIN, &hub.url)
        .form(&form)
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 303);
    let cookie = set_cookie(&answer, "dg_session").expect("the new account's session");
    let location = crate::ui::web::tests::location(&answer);
    let code = query_param(&location, "code").expect("a code");
    let tokens: Value = hub
        .http
        .post(format!("{}/oauth/token", hub.url))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", REDIRECT),
            ("client_id", &client),
            ("code_verifier", &verifier()),
        ])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let person = Person {
        cookie,
        token: tokens["access_token"].as_str().unwrap().to_string(),
        session: None,
    };
    (person, tokens, client)
}

async fn consent_for(hub: &Hosted, query: &str) -> reqwest::Response {
    hub.get(&format!("{}?{query}", IDENTITY_CONSENT_GET.path), None)
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_consent_json_offers_a_switch_per_scope_asked_for_and_the_session_lengths() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let client = register(&hub, "Claude").await;
    let response = consent_for(&hub, &request(&hub, &client, "mcp offline_access")).await;
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "no-store");
    let answer: ConsentAnswer = response.json().await.unwrap();
    assert_eq!(answer.app, "Claude");
    assert_eq!(answer.origin, "http://127.0.0.1:9");
    assert_eq!(answer.account, None, "Connect makes this person's account");
    assert_eq!(
        answer.scopes.iter().map(|s| s.id).collect::<Vec<_>>(),
        Scope::ALL,
        "an app asking for mcp is offered all five"
    );
    for each in &answer.scopes {
        assert!(each.on, "{:?} starts on", each.id);
        assert_eq!(each.label, each.id.words().label);
        assert_eq!(each.tip, each.id.words().tip);
    }
    assert_eq!(answer.never, NEVER);
    assert_eq!(answer.session_hours.offered, [1, 8, 24]);
    assert_eq!(answer.session_hours.default, 8);

    let named = consent_for(&hub, &request(&hub, &client, "machines.files approvals")).await;
    let named: ConsentAnswer = named.json().await.unwrap();
    assert_eq!(
        named.scopes.iter().map(|s| s.id).collect::<Vec<_>>(),
        [Scope::MachinesFiles, Scope::Approvals],
        "an app naming scopes is offered those, never more"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_consent_json_refuses_with_a_code_and_what_to_do_next() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let client = register(&hub, "Claude").await;
    let refusal = async |query: String| {
        let response = consent_for(&hub, &query).await;
        let status = response.status().as_u16();
        let body: Value = response.json().await.unwrap();
        (status, body["error"].clone())
    };
    // A scope the hub does not know is left out, not refused: the consent still answers.
    let response = consent_for(&hub, &request(&hub, &client, "mcp profile")).await;
    assert_eq!(response.status().as_u16(), 200);
    let (status, error) = refusal(request(&hub, "dgc_nobody", "mcp")).await;
    assert_eq!(
        (status, error["code"].as_str()),
        (400, Some("client_unknown"))
    );
    assert!(error["next"].as_str().is_some_and(|next| !next.is_empty()));
    for code in ["client_unknown"] {
        assert!(IDENTITY_CONSENT_GET.refusals.contains(&code), "{code}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_consent_json_sends_someone_signed_out_to_sign_in_where_connect_makes_no_account() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({
        "tenancy": { "mode": "multi", "starts_per_hour": 100, "anonymous_connect": false }
    })));
    let client = register(&hub, "Claude").await;
    let response = consent_for(&hub, &request(&hub, &client, "mcp")).await;
    assert_eq!(response.status(), 401);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["error"]["code"], "sign_in_required");
    let next = body["error"]["next"].as_str().unwrap();
    assert!(next.starts_with("/auth/login?return_to="), "{next}");
    assert!(
        query_param(next, "return_to").is_some_and(|back| back.starts_with("/oauth/authorize?")),
        "{next}"
    );
}
