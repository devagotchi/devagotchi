//! The catalog on its own, with no store and no network: a call stays on its service's host,
//! each service takes its key where it says, and the key never comes back.

use super::*;

#[test]
fn a_call_stays_on_its_services_host() {
    let base = "https://api.resend.com";
    assert_eq!(
        target(base, "/emails", &[]).unwrap(),
        "https://api.resend.com/emails"
    );
    assert_eq!(
        target(base, "/domains", &[("limit".into(), "a b&c".into())]).unwrap(),
        "https://api.resend.com/domains?limit=a+b%26c"
    );
    for bad in [
        "emails",
        "//evil.example/x",
        "/../x",
        "/x/../../y",
        "/x?key=1",
        "/x#frag",
        "/@evil.example",
        "/x y",
        "/x\\y",
        "https://evil.example/x",
    ] {
        assert!(target(base, bad, &[]).is_err(), "{bad}");
    }
}

#[test]
fn the_key_goes_where_the_service_takes_it_and_never_comes_back() {
    let resend = find("resend").unwrap();
    assert!(headers(resend, "re_x").contains(&("authorization".into(), "Bearer re_x".into())));
    let linear = find("linear").unwrap();
    assert!(headers(linear, "lin_x").contains(&("authorization".into(), "lin_x".into())));
    let pagerduty = find("pagerduty").unwrap();
    assert!(
        headers(pagerduty, "pd_x").contains(&("authorization".into(), "Token token=pd_x".into()))
    );
    let gitlab = find("gitlab").unwrap();
    assert!(headers(gitlab, "glpat-x").contains(&("private-token".into(), "glpat-x".into())));
    let gemini = find("gemini").unwrap();
    assert!(headers(gemini, "g_x").contains(&("x-goog-api-key".into(), "g_x".into())));
    let anthropic = find("anthropic").unwrap();
    let sent = headers(anthropic, "sk-ant-x");
    assert!(sent.contains(&("x-api-key".into(), "sk-ant-x".into())));
    assert!(sent.contains(&("anthropic-version".into(), "2023-06-01".into())));
    assert!(!sent.iter().any(|(name, _)| name == "authorization"));
    assert_eq!(
        redact("{\"auth\":\"Bearer re_secret_1\"}", "re_secret_1"),
        "{\"auth\":\"Bearer [redacted]\"}"
    );
    assert_eq!(hint("re_secret_1234"), "…1234");
    let ids: std::collections::BTreeSet<_> = CATALOG.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), CATALOG.len(), "one entry per service");
    for service in CATALOG {
        assert!(service.base.starts_with("https://"), "{}", service.id);
        assert!(service.keys_at.starts_with("https://"), "{}", service.id);
        assert!(!service.key_hint.is_empty(), "{}", service.id);
        assert!(crate::engine::config::valid_name(service.id));
        assert!(METHODS.contains(&service.check.0));
        assert!(target(service.base, service.check.1, &[]).is_ok());
        // The key goes in exactly one header.
        let sent = headers(&service, "k_123456");
        assert_eq!(
            sent.iter().filter(|(_, v)| v.contains("k_123456")).count(),
            1,
            "{}",
            service.id
        );
    }
}
