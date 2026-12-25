//! The rules a path and a name are read by: each path's part, what may be sent to a part's own
//! name, a name's root, a name on the list, the install's names, and what the edge may get a
//! certificate for. No IO.

use crate::deployment::hosts::model::{
    CertificateProof, DnsProof, Entry, NameKind, NameSource, name_of,
};
use crate::deployment::hosts::paths::model::{Part, Root, home, root_of, sent_on, signs_in};
use crate::deployment::hosts::service::{Snapshot, certificate_allowed, install_names};

#[test]
fn each_path_belongs_to_its_part() {
    for (path, part) in [
        ("/docs", Some(Part::Site)),
        ("/docs/connect", Some(Part::Site)),
        ("/about", Some(Part::Site)),
        ("/expert", Some(Part::Site)),
        ("/sitemap.xml", Some(Part::Site)),
        ("/blog", Some(Part::Site)),
        ("/blog/welcome", Some(Part::Site)),
        ("/guides/connect-claude", Some(Part::Site)),
        ("/videos", Some(Part::Site)),
        ("/changelog/v0-1-0", Some(Part::Site)),
        ("/help/add-a-machine", Some(Part::Site)),
        ("/tags/news", Some(Part::Site)),
        ("/feed.xml", Some(Part::Site)),
        ("/assets/content.js", None),
        ("/auth/login", Some(Part::Auth)),
        ("/passkey/sign-in/options", Some(Part::Auth)),
        ("/claim", Some(Part::Auth)),
        ("/oauth/authorize", Some(Part::Auth)),
        ("/.well-known/oauth-authorization-server", Some(Part::Auth)),
        ("/mcp", Some(Part::Mcp)),
        ("/.well-known/oauth-protected-resource/mcp", Some(Part::Mcp)),
        ("/api/v1/identity/session", Some(Part::Api)),
        ("/app", Some(Part::App)),
        ("/home", Some(Part::App)),
        ("/machines/add", Some(Part::App)),
        ("/add.ps1", Some(Part::App)),
        ("/ops", Some(Part::Ops)),
        ("/cloud/customers/accounts", Some(Part::Ops)),
        ("/admin", Some(Part::Ops)),
        ("/operator", Some(Part::Ops)),
        // A person's own diagnostics stay the app's: only `/ops` itself is Cloud Admin's entry.
        ("/ops/tokens", Some(Part::App)),
        ("/_app/immutable/entry/start.js", None),
        ("/healthz", None),
        ("/tls/ask", None),
        ("/favicon.svg", None),
        ("/.well-known/devagotchi.json", None),
    ] {
        assert_eq!(home(path), part, "{path}");
    }
    // A root's name inside another word is not under it.
    assert_eq!(home("/docsearch"), Some(Part::App));
    assert_eq!(home("/blogger"), Some(Part::App));
    assert_eq!(home("/authors"), Some(Part::App));
    assert_eq!(home("/mcpanel"), Some(Part::App));
}

#[test]
fn every_part_has_its_path_on_every_name() {
    let paths: Vec<&str> = Part::ALL.iter().map(|part| part.path()).collect();
    assert_eq!(paths, ["/", "/app", "/auth", "/mcp", "/api", "/ops"]);
    for part in Part::ALL {
        assert_eq!(Part::parse(part.as_str()), Some(part));
        if part != Part::Site {
            assert_eq!(home(part.path()), Some(part), "{part:?}");
        }
    }
}

#[test]
fn sign_in_the_api_the_ai_address_and_its_metadata_are_never_sent_to_another_name() {
    for path in [
        "/auth/login",
        "/passkey/sign-in",
        "/claim",
        "/owner",
        "/signed-out",
    ] {
        assert!(signs_in(path), "{path}");
        assert_eq!(sent_on(path), None, "{path}");
    }
    for path in [
        "/api/v1/hosts",
        "/healthz",
        "/mcp",
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource/mcp",
        "/.well-known/oauth-authorization-server",
        "/.well-known/openid-configuration",
        "/.well-known/devagotchi.json",
    ] {
        assert_eq!(sent_on(path), None, "{path}");
    }
    // A browser's pages are: the authorization server's, the panel's, the site's, the app's.
    assert_eq!(sent_on("/oauth/authorize"), Some(Part::Auth));
    assert_eq!(sent_on("/cloud"), Some(Part::Ops));
    assert_eq!(sent_on("/docs"), Some(Part::Site));
    assert_eq!(sent_on("/blog/welcome"), Some(Part::Site));
    assert_eq!(sent_on("/assets/content.js"), None);
    assert_eq!(sent_on("/home"), Some(Part::App));
}

#[test]
fn a_name_given_a_part_serves_it_at_its_root() {
    assert_eq!(root_of(None), Root::Here);
    assert_eq!(root_of(Some(Part::Site)), Root::Here);
    assert_eq!(root_of(Some(Part::App)), Root::Here);
    assert_eq!(root_of(Some(Part::Auth)), Root::Path("/auth/login"));
    assert_eq!(root_of(Some(Part::Ops)), Root::Path("/cloud"));
    assert_eq!(root_of(Some(Part::Mcp)), Root::Site);
    assert_eq!(root_of(Some(Part::Api)), Root::Site);
}

#[test]
fn any_name_with_any_ending_or_an_address_is_a_name_on_the_list() {
    for (raw, name, kind) in [
        ("Example.SH.", "example.sh", NameKind::Name),
        ("hub.example.com", "hub.example.com", NameKind::Name),
        ("my-hub.dev", "my-hub.dev", NameKind::Name),
        ("203.0.113.7", "203.0.113.7", NameKind::Address),
        ("[2001:db8::7]", "2001:db8::7", NameKind::Address),
        ("localhost", "localhost", NameKind::Name),
    ] {
        assert_eq!(name_of(raw), Some((name.to_string(), kind)), "{raw}");
    }
    for bad in [
        "",
        "nodot",
        "a..b",
        "-a.example",
        "a b.example",
        "a.example/path",
        "https://a.example",
    ] {
        assert_eq!(name_of(bad), None, "{bad:?}");
    }
}

#[test]
fn the_install_s_names_start_the_list_each_with_its_part() {
    let config = crate::engine::config::HubConfig::parse(
        &serde_json::json!({
            "listen": "127.0.0.1:1",
            "public_url": "https://app.example.sh",
            "hosts": { "site": "example.sh", "auth": "auth.example.sh", "mcp": "mcp.example.sh",
                "api": "api.example.sh", "ops": "ops.example.sh" },
            "auth": { "mode": "hub" },
            "brokers": [],
            "grants": []
        })
        .to_string(),
    )
    .unwrap();
    let names = install_names(&config, &["203.0.113.7".parse().unwrap()]);
    let seen: Vec<(&str, Option<Part>)> = names
        .iter()
        .map(|(name, _, part)| (name.as_str(), *part))
        .collect();
    assert_eq!(
        seen,
        [
            ("example.sh", Some(Part::Site)),
            ("www.example.sh", None),
            ("app.example.sh", Some(Part::App)),
            ("auth.example.sh", Some(Part::Auth)),
            ("mcp.example.sh", Some(Part::Mcp)),
            ("api.example.sh", Some(Part::Api)),
            ("ops.example.sh", Some(Part::Ops)),
            ("203.0.113.7", None),
        ]
    );
}

fn entry(name: &str, dns: DnsProof, certificate: CertificateProof) -> Entry {
    Entry {
        name: name.into(),
        kind: name_of(name).unwrap().1,
        part: None,
        source: NameSource::Admin,
        dns,
        certificate,
        message: None,
        checked_at: None,
        added_by: "test".into(),
        added_at: 1,
    }
}

#[test]
fn the_edge_gets_a_certificate_for_a_listed_name_not_pointed_elsewhere() {
    let list = Snapshot::new(vec![
        entry(
            "new.example.sh",
            DnsProof::Unchecked,
            CertificateProof::Unchecked,
        ),
        entry("here.example.sh", DnsProof::Here, CertificateProof::Failed),
        entry(
            "away.example.sh",
            DnsProof::Elsewhere,
            CertificateProof::Failed,
        ),
        entry("203.0.113.7", DnsProof::Here, CertificateProof::Valid),
        entry("2001:db8::7", DnsProof::Here, CertificateProof::Unchecked),
        entry(
            "10.0.0.20",
            DnsProof::Unchecked,
            CertificateProof::Unchecked,
        ),
        entry(
            "127.0.0.1",
            DnsProof::Unchecked,
            CertificateProof::Unchecked,
        ),
        entry("fd00::20", DnsProof::Unchecked, CertificateProof::Unchecked),
    ]);
    assert!(certificate_allowed(&list, "new.example.sh"));
    assert!(certificate_allowed(&list, "here.example.sh"));
    assert!(!certificate_allowed(&list, "away.example.sh"));
    // The server's public address: a browser on it sends no name, so the edge asks for the IP
    // (POA&M 108); Let's Encrypt's short-lived certificate covers it.
    assert!(certificate_allowed(&list, "203.0.113.7"));
    assert!(certificate_allowed(&list, "2001:db8::7"));
    // An address no authority certifies gets no, so its handshake fails at once; unlisted names and
    // addresses get nothing.
    for refused in [
        "10.0.0.20",
        "127.0.0.1",
        "fd00::20",
        "198.51.100.9",
        "stranger.example.sh",
    ] {
        assert!(!certificate_allowed(&list, refused), "{refused}");
    }
}

#[test]
fn a_name_is_proven_with_a_trusted_certificate_and_its_dns_here() {
    assert!(entry("a.example.sh", DnsProof::Here, CertificateProof::Valid).proven());
    // The server's address unknown: the certificate alone.
    assert!(entry("a.example.sh", DnsProof::Unknown, CertificateProof::Valid).proven());
    assert!(!entry("a.example.sh", DnsProof::Elsewhere, CertificateProof::Valid).proven());
    assert!(!entry("a.example.sh", DnsProof::Here, CertificateProof::Untrusted).proven());
    assert!(!entry("a.example.sh", DnsProof::Here, CertificateProof::Failed).proven());
}
