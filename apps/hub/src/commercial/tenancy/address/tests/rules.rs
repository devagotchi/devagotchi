//! The rules a domain is held to before DNS is asked, how a record's state is judged, where a
//! session is good, and the edge's certificate check's limit. No IO.

use std::net::Ipv4Addr;

use super::super::model::{
    RecordState, address_state, domain_of, ownership_state, refusal, txt_name, within,
};
use super::super::service::{Domains, TlsAsk};
use crate::commercial::tenancy::hosts::{TenantHost, http::session_fits};

#[test]
fn a_domain_is_read_plain_and_held_to_what_dns_can_name() {
    assert_eq!(
        domain_of("  Spare-Domain.COM. ").unwrap(),
        "spare-domain.com"
    );
    assert_eq!(
        domain_of("https://hub.spare-domain.com/home").unwrap(),
        "hub.spare-domain.com"
    );
    for bad in [
        "",
        "localhost",
        "spare",
        "-a.com",
        "a-.com",
        "a..com",
        "203.0.113.7",
        "a b.com",
    ] {
        assert_eq!(
            domain_of(bad).unwrap_err().code,
            "invalid_domain",
            "{bad:?}"
        );
    }
    // Special-use names never get a public certificate.
    for special in [
        "hub.local",
        "spare.test",
        "a.example",
        "x.localhost",
        "box.internal",
    ] {
        assert_eq!(
            domain_of(special).unwrap_err().code,
            "invalid_domain",
            "{special}"
        );
    }
    assert!(domain_of("café.com").unwrap_err().message.contains("xn--"));
    assert_eq!(domain_of("xn--caf-dma.com").unwrap(), "xn--caf-dma.com");
    assert_eq!(txt_name("spare-domain.com"), "_hub-verify.spare-domain.com");
}

#[test]
fn the_service_s_own_names_and_its_addresses_are_never_a_space_s_domain() {
    let ours = ["app.service.test".to_string(), "service.test".to_string()];
    let suffixes = ["hub.service.test".to_string(), "hub.other.test".to_string()];
    let code = |domain: &str| refusal(domain, &ours, &suffixes).map(|error| error.code);
    assert_eq!(
        code("service.test").as_deref(),
        Some("domain_is_the_service")
    );
    assert_eq!(
        code("x.app.service.test").as_deref(),
        Some("domain_is_the_service")
    );
    // Under a suffix: that is where usernames live.
    assert_eq!(
        code("alice.hub.other.test").as_deref(),
        Some("domain_is_an_address")
    );
    assert_eq!(
        code("hub.service.test").as_deref(),
        Some("domain_is_an_address")
    );
    // A name that only ends the same way is not under it.
    assert_eq!(code("myservice.test"), None);
    assert_eq!(code("spare-domain.com"), None);
    assert!(within("a.b.c", "b.c") && within("b.c", "b.c") && !within("ab.c", "b.c"));
}

#[test]
fn a_record_is_right_only_as_it_should_be() {
    let token = "0123456789abcdef0123456789abcdef";
    assert_eq!(ownership_state(&[], token), RecordState::Missing);
    assert_eq!(
        ownership_state(&["other".into()], token),
        RecordState::Wrong
    );
    assert_eq!(
        ownership_state(&["v=spf1 -all".into(), token.into()], token),
        RecordState::Right
    );
    let edge = Ipv4Addr::new(203, 0, 113, 7);
    let elsewhere = Ipv4Addr::new(198, 51, 100, 4);
    assert_eq!(address_state(&[], Some(&edge)), RecordState::Missing);
    assert_eq!(address_state(&[edge], Some(&edge)), RecordState::Right);
    // Half the visitors elsewhere is not right.
    assert_eq!(
        address_state(&[edge, elsewhere], Some(&edge)),
        RecordState::Wrong
    );
    // No IPv6 on the server: an AAAA record at the domain sends people elsewhere.
    assert_eq!(address_state::<Ipv4Addr>(&[], None), RecordState::Right);
    assert_eq!(address_state(&[elsewhere], None), RecordState::Wrong);
}

#[test]
fn a_session_is_good_only_at_the_address_it_was_opened_for() {
    let custom = |tenant: &str| TenantHost {
        host: "spare-domain.com".into(),
        tenant: tenant.into(),
        custom: true,
        origin: "https://spare-domain.com".into(),
    };
    let random = TenantHost {
        host: "quiet-falcon-17.hub.example".into(),
        tenant: "t-a".into(),
        custom: false,
        origin: "https://quiet-falcon-17.hub.example".into(),
    };
    // The hub's own names: a session opened on one is good there alone (ADR 0011); one opened
    // outside a request, on any of them.
    let on = Some("app.example.com");
    assert!(session_fits(None, on, "t-a", None));
    assert!(session_fits(None, on, "t-a", Some("app.example.com")));
    assert!(!session_fits(None, on, "t-a", Some("203.0.113.7")));
    assert!(!session_fits(None, on, "t-a", Some("spare-domain.com")));
    // A space's own domain: only a session handed off to that domain, of that space.
    let at = Some("spare-domain.com");
    assert!(session_fits(
        Some(&custom("t-a")),
        at,
        "t-a",
        Some("spare-domain.com")
    ));
    assert!(!session_fits(Some(&custom("t-a")), at, "t-a", None));
    assert!(!session_fits(
        Some(&custom("t-a")),
        at,
        "t-a",
        Some("other-domain.com")
    ));
    assert!(!session_fits(
        Some(&custom("t-b")),
        at,
        "t-a",
        Some("spare-domain.com")
    ));
    // An address under the hub's suffix: the space's own sessions, opened outside a request or
    // on that address.
    let at = Some("quiet-falcon-17.hub.example");
    assert!(session_fits(Some(&random), at, "t-a", None));
    assert!(session_fits(Some(&random), at, "t-a", at));
    assert!(!session_fits(Some(&random), at, "t-b", None));
    assert!(!session_fits(
        Some(&random),
        at,
        "t-a",
        Some("spare-domain.com")
    ));
    assert!(!session_fits(
        Some(&random),
        at,
        "t-a",
        Some("app.example.com")
    ));
}

#[test]
fn the_edge_s_check_says_yes_only_for_a_live_domain_and_slows_a_flood() {
    let domains = Domains::default();
    assert_eq!(domains.ask("spare-domain.com", 100), TlsAsk::No);
    domains.mark("spare-domain.com", true);
    assert_eq!(domains.ask("Spare-Domain.com.", 100), TlsAsk::Yes);
    assert_eq!(domains.ask("not a name", 100), TlsAsk::No);
    for _ in 0..47 {
        domains.ask("unknown.example.net", 100);
    }
    assert_eq!(domains.ask("spare-domain.com", 100), TlsAsk::Busy);
    // The next second, the edge is answered again.
    assert_eq!(domains.ask("spare-domain.com", 101), TlsAsk::Yes);
}
