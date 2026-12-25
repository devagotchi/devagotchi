//! What each adapter sends its vendor, read against what that vendor documents (each stand-in's
//! `request`): the method and path, how the key goes with it, and every field of the message (the
//! sender and its name, each recipient, the subject, both bodies, the reply-to), for one recipient
//! and for several.

use super::conformance::{message, opened};
use super::stand_in::{StandIn, VENDORS, VERIFIED};

#[tokio::test]
async fn every_adapter_sends_the_request_its_vendor_documents() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        let sent = message(VERIFIED);
        opened(kit, &kit.credentials(), &vendor)
            .send(&sent)
            .await
            .unwrap_or_else(|error| panic!("{}: {error}", kit.id));
        let calls = vendor.calls();
        let call = calls
            .iter()
            .find(|call| call.path == kit.send_path)
            .unwrap_or_else(|| panic!("{}: nothing at {}: {calls:?}", kit.id, kit.send_path));
        assert_eq!(call.method, "POST", "{}", kit.id);
        assert!(
            !call.header("user-agent").is_empty(),
            "{}: a User-Agent",
            kit.id
        );
        let problems = (kit.request)(call, &sent);
        assert!(
            problems.is_empty(),
            "{}: {problems:#?}\n{}",
            kit.id,
            call.body
        );
    }
}

#[tokio::test]
async fn a_message_to_several_recipients_names_each_one() {
    for kit in VENDORS {
        let vendor = StandIn::start(kit).await;
        let mut sent = message(VERIFIED);
        sent.to = vec![
            "ada@example.com".into(),
            "grace@example.com".into(),
            "alan@example.net".into(),
        ];
        sent.html = None;
        sent.reply_to = None;
        opened(kit, &kit.credentials(), &vendor)
            .send(&sent)
            .await
            .unwrap_or_else(|error| panic!("{}: {error}", kit.id));
        let calls = vendor.calls();
        let call = calls
            .iter()
            .find(|call| call.path == kit.send_path)
            .unwrap();
        // With no HTML and no reply-to, a vendor's request leaves those fields out.
        let problems = (kit.request)(call, &sent);
        assert!(
            problems.is_empty(),
            "{}: {problems:#?}\n{}",
            kit.id,
            call.body
        );
    }
}
