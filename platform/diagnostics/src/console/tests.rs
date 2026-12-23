use tracing_subscriber::layer::SubscriberExt;

use super::*;
use crate::logs::Captured;

fn text_of(captured: &Captured) -> String {
    captured
        .lines()
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Raw bytes a test reads back as text.
#[derive(Clone, Default)]
struct Raw(std::sync::Arc<Mutex<Vec<u8>>>);

impl Write for Raw {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Raw {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

#[test]
fn auto_is_text_on_a_terminal_and_json_otherwise() {
    assert_eq!(format(None, true), Ok(Format::Text));
    assert_eq!(format(None, false), Ok(Format::Json));
    assert_eq!(format(Some("auto"), false), Ok(Format::Json));
    assert_eq!(format(Some(" text "), false), Ok(Format::Text));
    assert_eq!(format(Some("json"), true), Ok(Format::Json));
    assert_eq!(format(Some(""), true), Ok(Format::Text));
    assert!(
        format(Some("yaml"), true)
            .unwrap_err()
            .contains("text, json or auto")
    );
}

#[tokio::test]
async fn an_announcement_reads_the_same_as_it_always_has_and_other_lines_carry_the_request_id() {
    let ready = "devagotchi hub ready: http://127.0.0.1:8787/mcp (1 brokers, auth dev tokens)";
    let out = Raw::default();
    let subscriber = tracing_subscriber::registry().with(layer(
        "hub",
        out.clone(),
        Format::Text,
        crate::logs::level(None),
    ));
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::info!(target: "hub", announce = true, "{ready}");
    let call = crate::trace::Call::new(false);
    let id = call.request_id().to_string();
    crate::trace::scope(call, async {
        tracing::warn!(target: "hub", tool = "read_file", "a page's store answered late");
    })
    .await;
    let text = out.text();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], ready, "byte for byte: {text}");
    assert!(
        lines[1].contains("WARN  hub: a page's store answered late"),
        "{text}"
    );
    assert!(lines[1].contains(&format!("request_id={id}")), "{text}");
    assert!(lines[1].contains("tool=read_file"), "{text}");

    // As JSON the same words are the line's message.
    let json = Captured::default();
    let subscriber = tracing_subscriber::registry().with(layer(
        "hub",
        json.clone(),
        Format::Json,
        crate::logs::level(None),
    ));
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(target: "hub", announce = true, "{ready}");
    });
    let lines = json.lines();
    assert_eq!(lines[0]["message"], ready, "{}", text_of(&json));
    assert_eq!(lines[0]["process"], "hub");
    assert_eq!(lines[0]["announce"], true);
}

/// A token shaped like GitHub's, made up for this test: it grants nothing anywhere.
const FAKE_TOKEN: &str = "ghp_FAKEfakeFAKEfakeFAKEfake0123456789";

#[test]
fn no_known_secret_or_email_reaches_a_line_in_either_format() {
    for format in [Format::Json, Format::Text] {
        let out = Raw::default();
        let subscriber = tracing_subscriber::registry().with(layer(
            "hub",
            out.clone(),
            format,
            crate::logs::level(None),
        ));
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!(target: "hub", "pushed with {FAKE_TOKEN} for jesse@example.com");
            tracing::warn!(target: "hub", password = "hunter2-hunter2", url = "postgres://hub:s3cret@db/hub", "store");
            tracing::info!(target: "hub", header = "Authorization: Bearer eyJhbGciOiJFUzI1NiJ9.p.s", "proxy");
            tracing::info!(target: "hub", "set API_TOKEN=abc123def456 for it");
        });
        let text = out.text();
        for secret in [
            "FAKEfake",
            "jesse@example.com",
            "hunter2",
            "s3cret",
            "eyJhbGci",
            "abc123def456",
        ] {
            assert!(
                !text.contains(secret),
                "{format:?} let {secret} through: {text}"
            );
        }
        assert_eq!(
            text.matches(crate::redact::REDACTED).count(),
            6,
            "{format:?}: {text}"
        );
    }
}

#[test]
fn only_an_event_that_says_why_keeps_its_words_whole() {
    let out = Captured::default();
    let subscriber = tracing_subscriber::registry().with(layer(
        "hub",
        out.clone(),
        Format::Json,
        crate::logs::level(None),
    ));
    let link = "https://hub.example/claim#AKIA-BCDE-FGHJ-KMNP-QRST-VW";
    tracing::subscriber::with_default(subscriber, || {
        tracing::warn!(target: "hub", announce = true, on_purpose = "claim link", "Claim it:\n  {link}");
        tracing::warn!(target: "hub", "Claim it:\n  {link}");
    });
    let lines = out.lines();
    assert_eq!(lines[0]["message"], format!("Claim it:\n  {link}"));
    assert_ne!(lines[1]["message"], format!("Claim it:\n  {link}"));
}

#[test]
fn an_email_is_found_wherever_it_is_and_a_url_s_user_is_not_an_email() {
    let emails = crate::logs::emails;
    assert_eq!(emails("to a.b+c@mail.example.org."), "to <redacted>.");
    assert_eq!(
        emails("email:x@y.io, and z@w.dev"),
        "email:<redacted>, and <redacted>"
    );
    assert_eq!(emails("postgres://hub@db/hub"), "postgres://hub@db/hub");
    assert_eq!(emails("@scope/pkg and a@b"), "@scope/pkg and a@b");
}
