//! The mail conformance suite (`.ai/ops/patterns/integration.md` rule 9): every API adapter behind
//! `notify::mail`, against its vendor's stand-in (`stand_in`), proves the same claims, and one that
//! fails says which vendor it is. A message is sent and the vendor's id given back; a key the
//! vendor refuses is said as refused, in the vendor's words with the next step and no secret; a
//! sender the vendor does not know is said as the sender refused; a throttled send is tried again,
//! and one throttled past the tries is said as limited; a vendor's own failure is said as such; and
//! each entry's check takes its key and refuses another. Every API entry of the email catalog has
//! an adapter and a stand-in. No vendor is called.

use std::collections::BTreeMap;

use devagotchi_providers::{Connect, Kind, find};

use super::stand_in::{Kit, StandIn, VENDORS, VERIFIED};
use crate::clients::notify::mail::model::{Adapter, Failure, Outgoing, Sender};
use crate::clients::notify::mail::service;
use crate::ops::providers::check::{self, Verdict};
use crate::ops::providers::vendor::MAX_ATTEMPTS;

/// The message every adapter sends: one recipient, a text and an HTML body, a reply-to.
pub(super) fn message(from: &str) -> Outgoing {
    let mut message = Outgoing::new(
        &Sender::parse(&format!("Hub <{from}>")).unwrap(),
        &["ada@example.com".to_string()],
        "Your sign-in link",
        "Open it:\nhttps://hub.example/auth/email#tok",
        Some("<p>Open it: <a href=\"https://hub.example/auth/email#tok\">sign in</a></p>"),
    )
    .unwrap();
    message.reply_to = Some("help@example.com".into());
    message
}

pub(super) fn opened(
    kit: &Kit,
    credentials: &BTreeMap<String, String>,
    vendor: &StandIn,
) -> Box<dyn Adapter> {
    let provider = find(Kind::Email, kit.id).unwrap_or_else(|| panic!("{}: no entry", kit.id));
    service::open(provider, credentials, Some(&vendor.url))
        .unwrap_or_else(|error| panic!("{}: {error}", kit.id))
}

#[test]
fn every_api_entry_in_the_email_catalog_has_an_adapter_and_a_stand_in() {
    let mut apis: Vec<&str> = devagotchi_providers::of_kind(Kind::Email)
        .filter(|provider| matches!(provider.connect, Connect::Api { .. }))
        .map(|provider| provider.id.as_str())
        .collect();
    let mut stood_in: Vec<&str> = VENDORS.iter().map(|kit| kit.id).collect();
    apis.sort();
    stood_in.sort();
    assert_eq!(
        stood_in, apis,
        "a stand-in for each API entry, and no other"
    );
    for provider in devagotchi_providers::of_kind(Kind::Email) {
        assert!(
            service::supports(provider),
            "{}: the hub sends through it",
            provider.id
        );
    }
}

#[tokio::test]
async fn every_adapter_sends_a_message_and_gives_the_vendor_s_id() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        let sent = opened(kit, &kit.credentials(), &vendor)
            .send(&message(VERIFIED))
            .await
            .unwrap_or_else(|error| panic!("{}: {error}", kit.id));
        assert_eq!(sent.id.as_deref(), Some(kit.sent_id), "{}", kit.id);
        let sends = vendor
            .calls()
            .iter()
            .filter(|call| call.path == kit.send_path)
            .count();
        assert_eq!(sends, 1, "{}: one call sent it", kit.id);
    }
}

#[tokio::test]
async fn every_adapter_says_a_refused_key_is_refused_with_the_next_step_and_no_secret() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        let refused = opened(kit, &kit.refused(), &vendor)
            .send(&message(VERIFIED))
            .await
            .expect_err(kit.id);
        let provider = find(Kind::Email, kit.id).unwrap();
        assert_eq!(
            refused.failure,
            Failure::AuthRefused,
            "{}: {}",
            kit.id,
            refused.message
        );
        assert!(
            refused.message.contains(&provider.name),
            "{}: {}",
            kit.id,
            refused.message
        );
        assert!(
            !refused.message.contains("refused-key-0000"),
            "{}: {}",
            kit.id,
            refused.message
        );
        for (_, secret) in kit.credentials.iter().filter(|(id, _)| {
            provider
                .credentials
                .iter()
                .any(|credential| credential.secret && credential.id == *id)
        }) {
            assert!(
                !refused.message.contains(secret),
                "{}: {}",
                kit.id,
                refused.message
            );
        }
        assert!(
            refused.message.ends_with('.'),
            "{}: a next step: {}",
            kit.id,
            refused.message
        );
    }
}

#[tokio::test]
async fn every_adapter_says_a_sender_the_vendor_does_not_know_is_refused() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        let refused = opened(kit, &kit.credentials(), &vendor)
            .send(&message("stranger@example.org"))
            .await
            .expect_err(kit.id);
        assert_eq!(
            refused.failure,
            Failure::SenderRefused,
            "{}: {}",
            kit.id,
            refused.message
        );
    }
}

#[tokio::test]
async fn every_adapter_tries_a_throttled_send_again_then_says_it_is_limited() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        vendor.throttle(1);
        let adapter = opened(kit, &kit.credentials(), &vendor);
        adapter
            .send(&message(VERIFIED))
            .await
            .unwrap_or_else(|error| panic!("{}: tried again: {error}", kit.id));
        vendor.throttle(MAX_ATTEMPTS);
        let limited = adapter.send(&message(VERIFIED)).await.expect_err(kit.id);
        assert_eq!(
            limited.failure,
            Failure::RateLimited,
            "{}: {}",
            kit.id,
            limited.message
        );
        assert!(
            limited.message.contains("limiting"),
            "{}: {}",
            kit.id,
            limited.message
        );
    }
}

#[tokio::test]
async fn every_adapter_says_the_vendor_failed_when_it_answers_a_server_error() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        vendor.fail();
        let failed = opened(kit, &kit.credentials(), &vendor)
            .send(&message(VERIFIED))
            .await
            .expect_err(kit.id);
        assert_eq!(
            failed.failure,
            Failure::Rejected,
            "{}: {}",
            kit.id,
            failed.message
        );
        assert!(
            failed.message.contains("500"),
            "{}: {}",
            kit.id,
            failed.message
        );
    }
}

#[tokio::test]
async fn every_api_entry_s_check_takes_its_key_and_refuses_another() {
    let http = crate::ops::providers::vendor::client().unwrap();
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        let provider = find(Kind::Email, kit.id).unwrap();
        let good = check::run(&http, provider, &kit.credentials(), Some(&vendor.url)).await;
        assert!(matches!(good, Verdict::Accepted(_)), "{}: {good:?}", kit.id);
        let bad = check::run(&http, provider, &kit.refused(), Some(&vendor.url)).await;
        assert!(matches!(bad, Verdict::Refused(_)), "{}: {bad:?}", kit.id);
    }
}
