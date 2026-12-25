//! The catalog on its own, with no store and no network: each service takes its key where it
//! says, and its check stays on its own host.

use super::*;
use crate::engine::outbound::target;

#[test]
fn the_key_goes_where_the_service_takes_it() {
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
