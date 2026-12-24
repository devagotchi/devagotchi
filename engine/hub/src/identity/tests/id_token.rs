//! An ID token, checked as OpenID Connect Core §3.1.3.7 asks (`identity::id_token`): each
//! refusal with a stand-in token; and a bearer JWT's issuer (`OidcVerifier::discover`), whose
//! discovery and key set are asked of stand-in issuers on loopback.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};

use axum::{
    Json, Router,
    extract::Request,
    http::{StatusCode, header},
    middleware::{self, Next},
    response::IntoResponse,
    routing::get,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};

use crate::identity::id_token::{self, Expected, LEEWAY_SECS};

const ISSUER: &str = "https://id.example.com";
const CLIENT: &str = "client-1";
const NONCE: &str = "nonce-1";
const STARTED: u64 = 1_800_000_000;
const NOW: u64 = STARTED + 120;

fn b64(value: &Value) -> String {
    URL_SAFE_NO_PAD.encode(value.to_string())
}

fn token(header: &Value, claims: &Value) -> String {
    format!(
        "{}.{}.{}",
        b64(header),
        b64(claims),
        URL_SAFE_NO_PAD.encode(b"signature")
    )
}

fn rs256() -> Value {
    json!({ "alg": "RS256", "kid": "k1" })
}

/// The claims of an ID token that checks out: this issuer, this client, this sign-in.
fn good() -> Value {
    json!({
        "iss": ISSUER, "aud": CLIENT, "sub": "person-1", "nonce": NONCE,
        "exp": NOW + 300, "iat": NOW - 5,
        "email": "pat@example.com", "email_verified": true,
    })
}

/// `good()` with each of `changes` set, or taken out where it is null.
fn with(changes: Value) -> Value {
    let mut claims = good();
    for (name, value) in changes.as_object().unwrap() {
        match value {
            Value::Null => {
                claims.as_object_mut().unwrap().remove(name);
            }
            value => claims[name] = value.clone(),
        }
    }
    claims
}

/// The check, for a provider whose discovery lists `listed`.
fn check_listing(listed: Option<Vec<&str>>, header: &Value, claims: &Value) -> Result<(), String> {
    let algorithms =
        id_token::algorithms(listed.map(|l| l.into_iter().map(String::from).collect()));
    let expected = Expected {
        issuer: ISSUER,
        client_id: CLIENT,
        nonce: NONCE,
        algorithms: &algorithms,
        started: STARTED,
        now: NOW,
    };
    id_token::claims(&token(header, claims), &expected).map(|_| ())
}

fn check(claims: &Value) -> Result<(), String> {
    check_listing(None, &rs256(), claims)
}

#[test]
fn an_id_token_that_checks_out_proves_its_person_and_their_verified_email() {
    let algorithms = id_token::algorithms(None);
    let expected = Expected {
        issuer: ISSUER,
        client_id: CLIENT,
        nonce: NONCE,
        algorithms: &algorithms,
        started: STARTED,
        now: NOW,
    };
    let proven = id_token::proven("nomen", &token(&rs256(), &good()), &expected).unwrap();
    assert_eq!(proven.provider, "nomen");
    assert_eq!(proven.subject, "person-1");
    assert_eq!(proven.verified_email.as_deref(), Some("pat@example.com"));
    let unverified = with(json!({ "email_verified": false }));
    let proven = id_token::proven("nomen", &token(&rs256(), &unverified), &expected).unwrap();
    assert_eq!(
        proven.verified_email, None,
        "an unverified email is nobody's"
    );
}

#[test]
fn an_unsigned_id_token_is_refused() {
    for header in [
        json!({ "alg": "none" }),
        json!({ "alg": "None" }),
        json!({}),
    ] {
        let refused = check_listing(None, &header, &good()).unwrap_err();
        assert!(refused.contains("not signed"), "{header}: {refused}");
    }
    // A provider that lists `none` does not make it a signature.
    assert!(check_listing(Some(vec!["none"]), &json!({ "alg": "none" }), &good()).is_err());
    // Two segments, or five (an encrypted one), is not a signed JWT.
    let two = format!("{}.{}", b64(&rs256()), b64(&good()));
    let algorithms = id_token::algorithms(None);
    let expected = Expected {
        issuer: ISSUER,
        client_id: CLIENT,
        nonce: NONCE,
        algorithms: &algorithms,
        started: STARTED,
        now: NOW,
    };
    for shape in [two.clone(), format!("{two}.a.b.c")] {
        assert!(id_token::claims(&shape, &expected).is_err(), "{shape}");
    }
}

#[test]
fn an_id_token_signed_with_an_algorithm_the_provider_does_not_list_is_refused() {
    // A provider that lists none signs with RS256 (Core §3.1.3.7 item 7).
    assert_eq!(check_listing(None, &rs256(), &good()), Ok(()));
    let hs256 = json!({ "alg": "HS256" });
    let refused = check_listing(None, &hs256, &good()).unwrap_err();
    assert!(refused.contains("HS256"), "{refused}");
    // One that lists ES256 takes ES256 and nothing else.
    let es256 = json!({ "alg": "ES256" });
    assert_eq!(check_listing(Some(vec!["ES256"]), &es256, &good()), Ok(()));
    assert!(check_listing(Some(vec!["ES256"]), &rs256(), &good()).is_err());
}

#[test]
fn an_id_token_issued_to_another_client_is_refused() {
    let refused = check(&with(json!({ "azp": "another-client" }))).unwrap_err();
    assert!(refused.contains("another client"), "{refused}");
    assert_eq!(check(&with(json!({ "azp": CLIENT }))), Ok(()));
}

#[test]
fn an_id_token_for_several_audiences_needs_this_client_as_its_authorized_party() {
    let several = json!([CLIENT, "another-client"]);
    let refused = check(&with(json!({ "aud": several }))).unwrap_err();
    assert!(refused.contains("authorized party"), "{refused}");
    assert_eq!(
        check(&with(json!({ "aud": several, "azp": CLIENT }))),
        Ok(())
    );
    assert!(check(&with(json!({ "aud": several, "azp": "another-client" }))).is_err());
    assert!(check(&with(json!({ "aud": ["another-client"] }))).is_err());
}

#[test]
fn an_id_token_issued_before_the_sign_in_began_is_refused() {
    let early = STARTED - LEEWAY_SECS - 1;
    let refused = check(&with(json!({ "iat": early }))).unwrap_err();
    assert!(
        refused.contains("not issued during this sign-in"),
        "{refused}"
    );
    assert_eq!(
        check(&with(json!({ "iat": STARTED - LEEWAY_SECS }))),
        Ok(())
    );
}

#[test]
fn an_id_token_issued_ahead_of_now_or_with_no_issue_time_is_refused() {
    assert!(check(&with(json!({ "iat": NOW + LEEWAY_SECS + 1 }))).is_err());
    assert_eq!(check(&with(json!({ "iat": NOW + LEEWAY_SECS }))), Ok(()));
    let refused = check(&with(json!({ "iat": null }))).unwrap_err();
    assert!(refused.contains("no issue time"), "{refused}");
    // A NumericDate may carry a fraction.
    assert_eq!(
        check(&with(json!({ "iat": (NOW - 5) as f64 + 0.5 }))),
        Ok(())
    );
}

#[test]
fn an_id_token_not_valid_yet_is_refused() {
    let refused = check(&with(json!({ "nbf": NOW + LEEWAY_SECS + 1 }))).unwrap_err();
    assert!(refused.contains("not valid yet"), "{refused}");
    assert_eq!(check(&with(json!({ "nbf": NOW - 10 }))), Ok(()));
    assert!(check(&with(json!({ "nbf": "soon" }))).is_err());
}

#[test]
fn an_id_token_from_another_issuer_client_or_sign_in_or_expired_is_refused() {
    for (changes, says) in [
        (
            json!({ "iss": "https://elsewhere.example" }),
            "another issuer",
        ),
        (json!({ "aud": "another-client" }), "another client"),
        (json!({ "exp": NOW - LEEWAY_SECS - 1 }), "expired"),
        (json!({ "exp": null }), "no expiry"),
        (json!({ "nonce": "another-sign-in" }), "another sign-in"),
    ] {
        let refused = check(&with(changes.clone())).unwrap_err();
        assert!(refused.contains(says), "{changes}: {refused}");
    }
}

/// A stand-in issuer on loopback: `routes` given its own address, and how many requests
/// reached it.
async fn stand_in(routes: impl FnOnce(&str) -> Router) -> (String, Arc<AtomicUsize>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    let app = routes(&url).layer(middleware::from_fn(move |request: Request, next: Next| {
        let counted = counted.clone();
        async move {
            counted.fetch_add(1, SeqCst);
            next.run(request).await
        }
    }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, asked)
}

/// An issuer's discovery, naming `issuer` and its key set at `jwks_uri`, and its keys.
fn issuer_routes(issuer: &str, jwks_uri: &str) -> Router {
    let discovery = json!({ "issuer": issuer, "jwks_uri": jwks_uri });
    let key = crate::test_keys::rsa();
    let keys = json!({ "keys": [
        { "kty": "RSA", "kid": "k1", "alg": "RS256", "use": "sig", "n": key.n, "e": key.e }
    ] });
    Router::new()
        .route(
            "/.well-known/openid-configuration",
            get(move || async move { Json(discovery) }),
        )
        .route("/keys", get(move || async move { Json(keys) }))
}

#[tokio::test]
async fn an_issuer_whose_discovery_redirects_is_refused_and_the_redirect_is_not_followed() {
    let (elsewhere, asked_elsewhere) =
        stand_in(|url| issuer_routes(url, &format!("{url}/keys"))).await;
    let to = format!("{elsewhere}/.well-known/openid-configuration");
    let (issuer, _) = stand_in(move |_| {
        Router::new().route(
                "/.well-known/openid-configuration",
                get(move || async move {
                    (StatusCode::FOUND, [(header::LOCATION, to)]).into_response()
                }),
            )
    })
    .await;
    let refused = crate::identity::auth::OidcVerifier::discover(&issuer, &["hub".into()])
        .await
        .err()
        .expect("a redirected discovery is refused");
    assert_eq!(refused.code, "auth_setup");
    assert!(refused.message.contains("302"), "{}", refused.message);
    assert_eq!(
        asked_elsewhere.load(SeqCst),
        0,
        "the redirect is never followed"
    );
}

#[tokio::test]
async fn an_issuer_whose_keys_are_on_another_origin_is_refused() {
    let (keys_elsewhere, asked_elsewhere) = stand_in(|url| issuer_routes(url, url)).await;
    let jwks_uri = format!("{keys_elsewhere}/keys");
    let (issuer, _) = stand_in(|url| issuer_routes(url, &jwks_uri)).await;
    let refused = crate::identity::auth::OidcVerifier::discover(&issuer, &["hub".into()])
        .await
        .err()
        .expect("keys on another origin are refused");
    assert!(
        refused.message.contains("not on the issuer's own origin"),
        "{}",
        refused.message
    );
    assert_eq!(
        asked_elsewhere.load(SeqCst),
        0,
        "its keys are never fetched"
    );
    // The same issuer with its keys on its own origin is taken.
    let (own, _) = stand_in(|url| issuer_routes(url, &format!("{url}/keys"))).await;
    assert!(
        crate::identity::auth::OidcVerifier::discover(&own, &["hub".into()])
            .await
            .is_ok()
    );
}

#[test]
fn a_key_set_counts_as_the_issuers_only_on_its_exact_origin() {
    for (url, same) in [
        ("https://id.example.com/oauth/v2/keys", true),
        ("https://id.example.com:443/keys", true),
        ("https://keys.example.com/keys", false),
        ("https://id.example.com:8443/keys", false),
        ("http://id.example.com/keys", false),
    ] {
        assert_eq!(id_token::same_origin(ISSUER, url), same, "{url}");
    }
    // Plain http only for an issuer on loopback, and then only on that same origin.
    assert!(id_token::same_origin(
        "http://127.0.0.1:9",
        "http://127.0.0.1:9/keys"
    ));
    assert!(!id_token::same_origin(
        "http://127.0.0.1:9",
        "http://127.0.0.1:10/keys"
    ));
    assert!(!id_token::same_origin(
        "http://id.example.com",
        "http://id.example.com/keys"
    ));
}
