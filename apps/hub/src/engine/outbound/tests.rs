//! A call stays on its service's host, and its key never comes back.

use super::{hint, redact, target};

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
fn a_key_is_taken_out_of_an_answer_and_shown_by_its_last_four() {
    assert_eq!(
        redact("{\"auth\":\"Bearer re_secret_1\"}", "re_secret_1"),
        "{\"auth\":\"Bearer [redacted]\"}"
    );
    assert_eq!(hint("re_secret_1234"), "…1234");
}
