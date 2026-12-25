//! The SMTP adapter against stand-in mail servers (`stand_in::smtp`): the install's URL read as
//! the hub reads it; a message sent plain to loopback, over STARTTLS and over TLS from the first
//! byte with a certificate trusted for that server alone, as AUTH PLAIN or LOGIN; a certificate
//! the platform does not trust, and a server that offers no STARTTLS, refused before anything is
//! sent; each refusal said as what it is, naming no recipient and no password; the catalog's SMTP
//! entries filled into servers; and what lettre writes read back whole.

use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use devagotchi_providers::{Kind, Tls, find};

use super::conformance::message;
use super::stand_in::smtp::{self, Refusals, Security, Stub};
use crate::clients::notify::mail::model::{Failure, Sender};
use crate::clients::notify::mail::smtp::model::certificate_of;
use crate::clients::notify::mail::smtp::{Server, open};

fn server(stub: &Stub, tls: Tls, user: Option<&str>, trusted: bool) -> Server {
    Server {
        host: "127.0.0.1".into(),
        port: stub.port,
        tls,
        username: user.map(str::to_string),
        password: user.map(|_| "secret-password".to_string()),
        trusted: if trusted {
            stub.certificate.clone()
        } else {
            None
        },
    }
}

fn pem(der: &[u8]) -> String {
    format!(
        "-----BEGIN CERTIFICATE----- {} -----END CERTIFICATE-----",
        STANDARD.encode(der)
    )
}

#[test]
fn the_install_s_url_needs_tls_except_to_loopback_and_never_carries_a_password() {
    let implicit = Server::from_url("smtps://login%40example.com@smtp.example.com", None).unwrap();
    assert_eq!(
        (implicit.tls, implicit.port, implicit.username.as_deref()),
        (Tls::Implicit, 465, Some("login@example.com"))
    );
    let start = Server::from_url("smtp://apikey@smtp.sendgrid.net:587", Some("k".into())).unwrap();
    assert_eq!((start.tls, start.port), (Tls::Starttls, 587));
    assert_eq!(
        Server::from_url("smtp://127.0.0.1:2525?tls=none", None)
            .unwrap()
            .tls,
        Tls::None
    );
    for bad in [
        "smtps://user:hunter2@smtp.example.com",
        "smtp://smtp.example.com?tls=none",
        "http://smtp.example.com",
        "smtps://",
    ] {
        let refused = Server::from_url(bad, None).unwrap_err();
        assert!(!refused.contains("hunter2"), "{refused}");
    }
    // A password never shows in how a server is described.
    let described = format!(
        "{:?}",
        server(&fake_stub(), Tls::Starttls, Some("me"), false)
    );
    assert!(!described.contains("secret-password"), "{described}");
}

fn fake_stub() -> Stub {
    Stub {
        url: String::new(),
        port: 25,
        received: Default::default(),
        certificate: None,
    }
}

#[tokio::test]
async fn a_message_goes_plain_to_loopback_signed_in_and_reads_as_it_was_written() {
    let stub = smtp::start("hub").await;
    let adapter = open(Server::from_url(&stub.url, Some("secret".into())).unwrap());
    let mut sent = message("hub@example.com");
    sent.subject = "Café: your link ✓".into();
    sent.text = format!(
        "{} https://hub.example/reset#dgl_{}\n.a line that starts with a dot",
        "A long line that lettre must wrap as quoted-printable, since it is longer than 76 characters,",
        "x".repeat(40)
    );
    adapter.send(&sent).await.unwrap();
    let received = stub.received.lock().unwrap().clone();
    assert_eq!(received.len(), 1);
    let got = &received[0];
    assert_eq!(
        (got.from.as_str(), got.to.as_str()),
        ("hub@example.com", "ada@example.com")
    );
    assert_eq!(
        got.auth.as_deref(),
        Some(STANDARD.encode("\0hub\0secret").as_str())
    );
    // What a mail program shows: the long line and the link whole, the dot line as written.
    assert!(
        got.data.contains(&sent.text.replace('\n', "\n")),
        "{}",
        got.data
    );
    // The headers lettre writes: a Date, a Message-ID on the sender's domain, the subject encoded.
    assert!(
        got.raw.contains("\nDate: ") || got.raw.starts_with("Date: "),
        "{}",
        got.raw
    );
    assert!(got.raw.contains("@example.com>"), "{}", got.raw);
    assert!(got.raw.contains("Subject: =?utf-8?"), "{}", got.raw);
    assert!(
        got.raw.contains("From: Hub <hub@example.com>"),
        "{}",
        got.raw
    );
    assert!(
        got.raw.contains("Reply-To: help@example.com"),
        "{}",
        got.raw
    );
}

#[tokio::test]
async fn starttls_and_tls_from_the_first_byte_send_to_a_server_whose_certificate_is_given() {
    for (security, tls) in [
        (Security::StartTls, Tls::Starttls),
        (Security::Implicit, Tls::Implicit),
    ] {
        let stub = smtp::started("hub", security, Refusals::default()).await;
        open(server(&stub, tls, Some("hub"), true))
            .send(&message("hub@example.com"))
            .await
            .unwrap_or_else(|error| panic!("{tls:?}: {error}"));
        assert_eq!(stub.received.lock().unwrap().len(), 1, "{tls:?}");
    }
}

#[tokio::test]
async fn a_certificate_the_platform_does_not_trust_and_a_server_without_starttls_are_refused() {
    let stub = smtp::started("hub", Security::StartTls, Refusals::default()).await;
    let from = Sender::parse("hub@example.com").unwrap();
    let untrusted = open(server(&stub, Tls::Starttls, Some("hub"), false))
        .check(&from)
        .await
        .unwrap_err();
    assert_eq!(
        untrusted.failure,
        Failure::TlsFailed,
        "{}",
        untrusted.message
    );
    let plain = smtp::started("hub", Security::NoStartTls, Refusals::default()).await;
    let none = open(server(&plain, Tls::Starttls, Some("hub"), false))
        .send(&message("hub@example.com"))
        .await
        .unwrap_err();
    assert_eq!(none.failure, Failure::TlsFailed, "{}", none.message);
    assert!(
        none.message.contains("does not offer STARTTLS"),
        "{}",
        none.message
    );
    assert!(
        plain.received.lock().unwrap().is_empty(),
        "nothing sent in the clear"
    );
    // TLS from the first byte to a server that speaks plain SMTP.
    let wrong = open(server(&plain, Tls::Implicit, Some("hub"), false))
        .check(&from)
        .await
        .unwrap_err();
    assert!(
        matches!(wrong.failure, Failure::TlsFailed | Failure::TimedOut),
        "{:?}: {}",
        wrong.failure,
        wrong.message
    );
}

#[tokio::test]
async fn auth_login_is_used_when_the_server_offers_no_plain() {
    let refusals = Refusals {
        mechanisms: "LOGIN",
        ..Refusals::default()
    };
    let stub = smtp::started("hub", Security::StartTls, refusals).await;
    open(server(&stub, Tls::Starttls, Some("hub@example.com"), true))
        .send(&message("hub@example.com"))
        .await
        .unwrap();
    let auth = stub.received.lock().unwrap()[0].auth.clone();
    assert_eq!(
        auth.as_deref(),
        Some("LOGIN hub@example.com secret-password")
    );
}

#[tokio::test]
async fn each_refusal_is_said_as_what_it_is_naming_no_recipient_and_no_password() {
    let cases: [(Refusals, Failure); 5] = [
        (
            Refusals {
                login: true,
                ..Default::default()
            },
            Failure::AuthRefused,
        ),
        (
            Refusals {
                sender: true,
                ..Default::default()
            },
            Failure::SenderRefused,
        ),
        (
            Refusals {
                relay: true,
                ..Default::default()
            },
            Failure::RelayDenied,
        ),
        (
            Refusals {
                mailbox: true,
                ..Default::default()
            },
            Failure::MailboxRefused,
        ),
        (
            Refusals {
                limited: true,
                ..Default::default()
            },
            Failure::RateLimited,
        ),
    ];
    for (refusals, want) in cases {
        let stub = smtp::started("hub", Security::StartTls, refusals).await;
        let refused = open(server(&stub, Tls::Starttls, Some("hub"), true))
            .send(&message("hub@example.com"))
            .await
            .unwrap_err();
        assert_eq!(refused.failure, want, "{}", refused.message);
        assert!(
            !refused.message.contains("ada@example.com"),
            "{}",
            refused.message
        );
        assert!(
            !refused.message.contains("secret-password"),
            "{}",
            refused.message
        );
        assert!(
            stub.received.lock().unwrap().is_empty(),
            "{want:?}: nothing sent"
        );
    }
    // Nobody listening.
    let down = open(Server::from_url("smtp://127.0.0.1:1?tls=none", None).unwrap())
        .send(&message("hub@example.com"))
        .await
        .unwrap_err();
    assert_eq!(down.failure, Failure::Unreachable, "{}", down.message);
}

#[test]
fn the_catalog_s_smtp_entries_fill_a_server_and_refuse_what_is_not_one() {
    let values = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let gmail = find(Kind::Email, "gmail").unwrap();
    let filled = Server::from_entry(
        gmail,
        &values(&[
            ("username", "me@gmail.com"),
            ("app_password", "abcd efgh ijkl mnop"),
        ]),
    )
    .unwrap();
    assert_eq!(
        (
            filled.host.as_str(),
            filled.port,
            filled.tls,
            filled.username.as_deref()
        ),
        ("smtp.gmail.com", 587, Tls::Starttls, Some("me@gmail.com"))
    );
    let custom = find(Kind::Email, "smtp").unwrap();
    // Its port and security left out: the defaults, 587 with STARTTLS; no login: no AUTH.
    let relay = Server::from_entry(custom, &values(&[("host", "smtp.example.com")])).unwrap();
    assert_eq!(
        (relay.port, relay.tls, relay.username, relay.password),
        (587, Tls::Starttls, None, None)
    );
    let implicit = Server::from_entry(
        custom,
        &values(&[
            ("host", "mail.example.com"),
            ("port", "465"),
            ("security", "implicit"),
            ("username", "u"),
            ("password", "p"),
        ]),
    )
    .unwrap();
    assert_eq!((implicit.port, implicit.tls), (465, Tls::Implicit));
    for bad in [
        values(&[("host", "smtp.example.com"), ("security", "none")]),
        values(&[("host", "smtp.example.com"), ("port", "five")]),
        values(&[("host", "smtp.example.com"), ("security", "ssl3")]),
        values(&[("host", "smtp example.com")]),
        values(&[("host", "127.0.0.1"), ("certificate", "not a certificate")]),
    ] {
        let refused = Server::from_entry(custom, &bad).unwrap_err();
        assert_eq!(
            refused.failure,
            Failure::Invalid,
            "{bad:?}: {}",
            refused.message
        );
    }
    // A bridge on this machine: its own certificate, trusted for it alone.
    let der = vec![0x30, 0x03, 0x02, 0x01, 0x01];
    let bridge = Server::from_entry(
        find(Kind::Email, "proton-bridge").unwrap(),
        &values(&[
            ("username", "bridge-user"),
            ("password", "bridge-pass"),
            ("certificate", &pem(&der)),
        ]),
    )
    .unwrap();
    assert_eq!(
        (bridge.host.as_str(), bridge.port, bridge.trusted),
        ("127.0.0.1", 1025, Some(der.clone()))
    );
    // As a file holds it, its lines apart.
    let file = format!(
        "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n",
        STANDARD.encode(&der)
    );
    assert_eq!(certificate_of(&file).unwrap(), der);
}
