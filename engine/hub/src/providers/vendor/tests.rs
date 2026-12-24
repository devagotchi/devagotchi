//! A vendor call: AWS's Signature Version 4 test suite signs as AWS says; a call goes to the
//! vendor's origin only, with its credentials where the entry carries them; a throttled call is
//! tried again after the vendor's wait; and no secret is in an error.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Bytes,
    http::{HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::any,
};
use devagotchi_providers::{Kind, find};
use serde_json::json;

use super::sigv4::encode;
use super::*;

/// AWS's Signature Version 4 test suite (`aws-sig-v4-test-suite`), signed by its example key
/// at 2015-08-30 12:36:00 UTC for the service `service` in us-east-1.
fn suite(method: &str, url: &str, body: &str) -> String {
    suite_typed(method, url, body, None)
}

fn suite_typed(method: &str, url: &str, body: &str, content_type: Option<&str>) -> String {
    sign(&Sigv4 {
        method,
        url,
        body,
        content_type,
        access_key: "AKIDEXAMPLE",
        secret_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
        region: "us-east-1",
        service: "service",
        at: "20150830T123600Z",
    })
    .unwrap()
    .authorization
}

#[test]
fn aws_s_example_requests_sign_as_aws_says() {
    let signature = |authorization: String| {
        assert!(
            authorization.starts_with(
                "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, SignedHeaders=host;x-amz-date, Signature="
            ),
            "{authorization}"
        );
        authorization.rsplit_once('=').unwrap().1.to_string()
    };
    // get-vanilla
    assert_eq!(
        signature(suite("GET", "https://example.amazonaws.com/", "")),
        "5fa00fa31553b73ebf1942676e86291e8372ff2a2260956d9b8aae1d763fbf31"
    );
    // post-vanilla
    assert_eq!(
        signature(suite("POST", "https://example.amazonaws.com/", "")),
        "5da7c1a2acd57cee7505fc6676e4e544621c30862966e37dddb68e92efbe5d6b"
    );
    // get-vanilla-query-order-key-case: the query is signed sorted, whatever order it came in.
    assert_eq!(
        signature(suite(
            "GET",
            "https://example.amazonaws.com/?Param2=value2&Param1=value1",
            ""
        )),
        "b97d918cfa904a5beff61c982a1b6f458b799221646efd99d3219ec94cdf2500"
    );
    // post-x-www-form-urlencoded: a body's type is signed with it.
    let typed = suite_typed(
        "POST",
        "https://example.amazonaws.com/",
        "Param1=value1",
        Some("application/x-www-form-urlencoded"),
    );
    assert!(
        typed.contains("SignedHeaders=content-type;host;x-amz-date, "),
        "{typed}"
    );
    assert_eq!(
        typed.rsplit_once('=').unwrap().1,
        "ff11897932ad3f4e8b18135d722051e5ac45fc38421b1da7b9d196a0fe09473a"
    );
}

#[test]
fn a_request_s_time_is_written_as_aws_writes_it() {
    // 2015-08-30T12:36:00Z.
    assert_eq!(amz_date(1_440_938_160), "20150830T123600Z");
}

#[test]
fn query_parts_are_encoded_as_aws_signs_them() {
    assert_eq!(encode("a b/c~d"), "a%20b%2Fc~d");
    assert_eq!(encode("Version=2010-03-31"), "Version%3D2010-03-31");
}

/// A vendor that keeps every call (`METHOD path?query`, its headers and its body) and answers
/// 429 to the first `throttle` of them.
#[derive(Clone, Default)]
struct Seen {
    calls: Arc<Mutex<Vec<(String, HeaderMap, String)>>>,
    throttle: Arc<Mutex<u32>>,
}

async fn stand_in(seen: Seen) -> String {
    let app = Router::new().fallback(any(
        move |method: axum::http::Method, uri: Uri, headers: HeaderMap, body: Bytes| {
            let seen = seen.clone();
            async move {
                seen.calls.lock().unwrap().push((
                    format!("{method} {uri}"),
                    headers,
                    String::from_utf8_lossy(&body).into_owned(),
                ));
                let mut throttle = seen.throttle.lock().unwrap();
                if *throttle > 0 {
                    *throttle -= 1;
                    return (
                        StatusCode::TOO_MANY_REQUESTS,
                        [("retry-after", "0")],
                        "slow down",
                    )
                        .into_response();
                }
                Response::new("ok".into())
            }
        },
    ));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[tokio::test]
async fn a_call_carries_its_credentials_where_the_entry_says_and_stays_on_the_vendor_s_origin() {
    let seen = Seen::default();
    let base = stand_in(seen.clone()).await;

    // Porkbun: the key pair in the JSON body, beside the call's own fields.
    let porkbun = find(Kind::Dns, "porkbun").unwrap();
    let vendor = Vendor::open(
        client().unwrap(),
        porkbun,
        &values(&[("api_key", "pk1_abc"), ("secret_api_key", "sk1_def")]),
        Some(&base),
    )
    .unwrap();
    let answer = vendor
        .send(
            Method::POST,
            "/dns/retrieve/example.com",
            &[],
            Body::Json(json!({ "name": "www" })),
        )
        .await
        .unwrap();
    assert_eq!(
        (answer.status, answer.text.as_str()),
        (StatusCode::OK, "ok")
    );
    // Namecheap: the user, key and address in the query, after the call's own.
    let namecheap = find(Kind::Dns, "namecheap").unwrap();
    let vendor = Vendor::open(
        client().unwrap(),
        namecheap,
        &values(&[
            ("api_user", "someone"),
            ("api_key", "a-namecheap-key"),
            ("client_ip", "203.0.113.9"),
        ]),
        Some(&base),
    )
    .unwrap();
    vendor
        .send(
            Method::GET,
            "/xml.response",
            &[("Command", "namecheap.domains.dns.getHosts")],
            Body::Empty,
        )
        .await
        .unwrap();
    // IONOS: the key in its header, and a list body sent as it is.
    let ionos = find(Kind::Dns, "ionos").unwrap();
    let vendor_ionos = Vendor::open(
        client().unwrap(),
        ionos,
        &values(&[("public_prefix", "014a5873"), ("secret", "an-ionos-secret")]),
        Some(&base),
    )
    .unwrap();
    vendor_ionos
        .send(
            Method::POST,
            "/v1/zones/z/records",
            &[],
            Body::Json(json!([{ "name": "www.example.com" }])),
        )
        .await
        .unwrap();
    let calls = seen.calls.lock().unwrap().clone();
    let (_, headers, body) = &calls[2];
    assert_eq!(headers["x-api-key"], "014a5873.an-ionos-secret");
    assert_eq!(body, r#"[{"name":"www.example.com"}]"#);
    assert_eq!(calls[0].0, "POST /dns/retrieve/example.com");
    let body: serde_json::Value = serde_json::from_str(&calls[0].2).unwrap();
    assert_eq!(
        body,
        json!({ "name": "www", "apikey": "pk1_abc", "secretapikey": "sk1_def" })
    );
    assert_eq!(
        calls[1].0,
        "GET /xml.response?Command=namecheap.domains.dns.getHosts&ApiUser=someone&ApiKey=a-namecheap-key&UserName=someone&ClientIp=203.0.113.9"
    );

    // A path that would leave the vendor's origin is refused before anything is sent.
    for path in ["//elsewhere.example/x", "/a/../b", "/x?y=1", "/@elsewhere"] {
        let error = vendor
            .send(Method::GET, path, &[], Body::Empty)
            .await
            .unwrap_err();
        assert!(error.starts_with("Namecheap: "), "{path}: {error}");
    }
    assert_eq!(seen.calls.lock().unwrap().len(), 3, "nothing more was sent");
}

#[tokio::test]
async fn a_throttled_call_is_tried_again_after_the_vendor_s_wait_and_then_given_up() {
    let seen = Seen::default();
    let base = stand_in(seen.clone()).await;
    let cloudflare = find(Kind::Dns, "cloudflare").unwrap();
    let vendor = Vendor::open(
        client().unwrap(),
        cloudflare,
        &values(&[("api_token", "a-cloudflare-token")]),
        Some(&base),
    )
    .unwrap();

    *seen.throttle.lock().unwrap() = MAX_ATTEMPTS - 1;
    let answer = vendor
        .send(Method::GET, "/zones", &[], Body::Empty)
        .await
        .unwrap();
    assert_eq!(answer.status, StatusCode::OK, "the last try answered");
    assert_eq!(seen.calls.lock().unwrap().len(), MAX_ATTEMPTS as usize);
    let authorization = seen.calls.lock().unwrap()[0].1["authorization"].clone();
    assert_eq!(authorization, "Bearer a-cloudflare-token");

    *seen.throttle.lock().unwrap() = MAX_ATTEMPTS + 1;
    let answer = vendor
        .send(Method::GET, "/zones", &[], Body::Empty)
        .await
        .unwrap();
    assert_eq!(
        answer.status,
        StatusCode::TOO_MANY_REQUESTS,
        "after {MAX_ATTEMPTS} tries the vendor's own answer is given back"
    );
    assert_eq!(seen.calls.lock().unwrap().len(), 2 * MAX_ATTEMPTS as usize);
}

#[tokio::test]
async fn a_missing_credential_is_named_and_no_secret_is_in_an_error() {
    let porkbun = find(Kind::Dns, "porkbun").unwrap();
    let error = Vendor::open(
        client().unwrap(),
        porkbun,
        &values(&[("api_key", "pk1_abc")]),
        None,
    )
    .err()
    .unwrap();
    assert_eq!(
        error,
        "The Porkbun account has no secret_api_key: connect it again."
    );

    // Nothing listens on this port: the error says so, without the URL or the secret.
    let vendor = Vendor::open(
        client().unwrap(),
        porkbun,
        &values(&[
            ("api_key", "pk1_abc"),
            ("secret_api_key", "sk1_a-real-secret"),
        ]),
        Some("http://127.0.0.1:9"),
    )
    .unwrap();
    let error = vendor
        .send(Method::POST, "/ping", &[], Body::Empty)
        .await
        .unwrap_err();
    assert!(error.starts_with("Porkbun could not be reached"), "{error}");
    assert!(
        !error.contains("sk1_a-real-secret") && !error.contains("pk1_abc"),
        "{error}"
    );
    assert_eq!(
        vendor.scrub("the key sk1_a-real-secret was refused"),
        "the key [redacted] was refused"
    );
}
