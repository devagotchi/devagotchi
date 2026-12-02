use super::*;

/// A token shaped like GitHub's, made up for these tests: it grants nothing anywhere.
const FAKE_GITHUB: &str = "ghp_FAKEfakeFAKEfakeFAKEfake0123456789";

#[test]
fn each_rule_replaces_what_it_finds_in_place_and_counts_it() {
    let mut redactor = Redactor::default();
    let line = format!(
        r#"{{"ts":"2026-12-02T10:00:00.000Z","message":"pushed with {FAKE_GITHUB} then","url":"postgres://hub:s3cret-pw@db:5432/hub","client_secret":"abc123","text_tokens":42}}"#
    );
    let out = redactor.text(&line);
    assert!(!out.contains("FAKEfake"), "{out}");
    assert!(!out.contains("s3cret-pw"), "{out}");
    assert!(!out.contains("abc123"), "{out}");
    assert!(
        out.contains("postgres://hub:<redacted>@db:5432/hub"),
        "{out}"
    );
    assert!(
        out.contains(r#""text_tokens":42"#),
        "a count is not a secret: {out}"
    );
    assert!(out.contains("pushed with <redacted> then"), "{out}");
    let counts = redactor.counts();
    assert_eq!(counts["token_prefix"], 1);
    assert_eq!(counts["url_password"], 1);
    assert_eq!(counts["secret_field"], 1);
    assert_eq!(redactor.total(), 3);
    // Redacting again finds nothing more: `<redacted>` is never counted twice.
    let mut again = Redactor::default();
    assert_eq!(again.text(&out), out);
    assert_eq!(again.total(), 0);
}

#[test]
fn bearer_tokens_private_keys_and_assignments_go_too() {
    let mut redactor = Redactor::default();
    let text = "Authorization: Bearer eyJhbGciOiJFUzI1NiJ9.payload.sig\n\
                -----BEGIN OPENSSH PRIVATE KEY-----\nAAAAB3NzaC1\n-----END OPENSSH PRIVATE KEY-----\n\
                -----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n\
                DEVAGOTCHI_ENROLL_CODE=dvg-1234 ms=12 https://x.test/?access_token=zzz&b=1";
    let out = redactor.text(text);
    for gone in ["eyJhbGci", "AAAAB3NzaC1", "dvg-1234", "zzz"] {
        assert!(!out.contains(gone), "{gone}: {out}");
    }
    assert!(out.contains("MIIB"), "a certificate is public: {out}");
    assert!(out.contains("ms=12"), "{out}");
    let counts = redactor.counts();
    assert_eq!(counts["bearer"], 1, "{counts:?}");
    assert_eq!(counts["private_key"], 1, "{counts:?}");
    assert_eq!(counts["secret_field"], 2, "{counts:?}");
}

#[test]
fn a_config_s_secret_fields_are_replaced_and_its_numbers_kept() {
    let mut redactor = Redactor::default();
    let mut config = serde_json::json!({
        "auth": {"client_secret": "s", "mode": "hub"},
        "storage": {"url": "postgres://u:pw@h/db"},
        "github": {"webhook_secret": "w", "app_id": 7},
        "limits": {"max_tokens": 100},
        "enroll_code": null,
    });
    redactor.json(&mut config);
    assert_eq!(config["auth"]["client_secret"], REDACTED);
    assert_eq!(config["auth"]["mode"], "hub");
    assert_eq!(config["storage"]["url"], "postgres://u:<redacted>@h/db");
    assert_eq!(config["github"]["webhook_secret"], REDACTED);
    assert_eq!(config["github"]["app_id"], 7);
    assert_eq!(config["limits"]["max_tokens"], 100);
    assert_eq!(redactor.total(), 3);
}

#[test]
fn ordinary_words_are_left_alone() {
    let mut redactor = Redactor::default();
    let text = "the desk-top risk-assessment uses sk- and ghp_short; tokens=12 is a count";
    // `tokens=12` names a secret word, so it is redacted: a false positive costs a number, a
    // miss costs a secret.
    let out = redactor.text(text);
    assert!(
        out.starts_with("the desk-top risk-assessment uses sk- and ghp_short;"),
        "{out}"
    );
}
