use super::{REMOVED, scrub};

#[test]
fn a_known_secret_is_removed_wherever_it_appears() {
    let out = scrub(
        "login with hunter2-secret-value; again hunter2-secret-value",
        &["hunter2-secret-value".to_string()],
    );
    assert_eq!(out, format!("login with {REMOVED}; again {REMOVED}"));
}

#[test]
fn a_short_known_value_is_not_erased_everywhere() {
    assert_eq!(
        scrub("an x in a line", &["x".to_string()]),
        "an x in a line"
    );
}

#[test]
fn token_shapes_keys_and_passwords_are_removed() {
    let cases = [
        "token ghp_abcdefghijklmnopqrstuvwxyz0123456789 used",
        "github_pat_11ABCDEFG0123456789_abcdefghijklmnopqrstuvwxyz",
        "aws AKIAABCDEFGHIJKLMNOP",
        "jwt eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
        "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAA\n-----END OPENSSH PRIVATE KEY-----",
    ];
    for case in cases {
        let out = scrub(case, &[]);
        assert!(out.contains(REMOVED), "{case:?} became {out:?}");
        assert!(
            !out.contains("abcdefghijklmnop") && !out.contains("b3BlbnNzaC1"),
            "{out:?}"
        );
    }
}

#[test]
fn credentials_in_headers_urls_and_pairs_lose_their_value_but_keep_their_name() {
    assert_eq!(
        scrub("Authorization: Bearer abc.def-ghi_jkl", &[]),
        format!("Authorization: Bearer {REMOVED}")
    );
    assert_eq!(
        scrub("postgres://devagotchi:s3cr3tpass@db:5432/hub", &[]),
        format!("postgres://devagotchi:{REMOVED}@db:5432/hub")
    );
    assert_eq!(
        scrub("POSTGRES_PASSWORD=Zq8xW2v", &[]),
        format!("POSTGRES_PASSWORD={REMOVED}")
    );
    assert_eq!(
        scrub(r#"{"api_key": "k-123456"}"#, &[]),
        format!(r#"{{"api_key": "{REMOVED}"}}"#)
    );
}

#[test]
fn the_claim_link_and_ordinary_output_are_kept_as_they_are() {
    let line = "claim_url=https://hub.example.com/claim#k7Qm2xP9dR4tW8zB";
    assert_eq!(scrub(line, &[]), line);
    let ordinary =
        "x86_64\nubuntu 24.04\ndocker compose up -d --password-stdin\nssh_password_auth=no\npassword_login=closed";
    assert_eq!(scrub(ordinary, &[]), ordinary);
}
