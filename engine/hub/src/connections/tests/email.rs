//! Resend end to end against the stand-in (connections gateway X4): a sending-only key is
//! taken (Resend's own answer to the check proves it), `email_send` sends one email through it
//! and answers Resend's id, and refuses without a Resend connection, with a connection that is
//! not Resend, with an email that is not one, and when Resend refuses. One audit line per call,
//! with no address and no key in it. No real Resend is called.

use serde_json::{Value, json};

use super::{GOOD, REFUSED_SUBJECT, SEND_ONLY, stand_in};
use crate::tenancy::tests::tenants::{Hosted, Person, hosted_with};

fn code(answer: &Value) -> String {
    devagotchi_mcp::outputs::payload_of(answer)["code"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

async fn add(hub: &Hosted, person: &Person, fields: &[(&str, &str)]) -> u16 {
    hub.form("/app/connections", Some(&person.cookie), fields)
        .await
        .status()
        .as_u16()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn email_send_sends_through_resend_and_refuses_without_it() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (url, seen) = stand_in().await;
    hub.hub
        .connections
        .as_ref()
        .expect("a hub with accounts holds connections")
        .send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    let email = json!({ "from": "Hub <hub@example.com>", "to": ["someone@example.com"],
                        "subject": "Hello", "text": "Sent through the hub." });

    // Nothing connected: refused, and the answer says where to add one.
    let none = hub.call(&mut alice, "email_send", email.clone()).await;
    assert_eq!(code(&none), "not_connected", "{none}");
    assert!(none.to_string().contains("/app/connections"), "{none}");

    // A connection that is not Resend is not used for email.
    assert_eq!(
        add(
            &hub,
            &alice,
            &[("service", "openai"), ("name", "models"), ("key", GOOD)]
        )
        .await,
        303
    );
    let mut named = email.clone();
    named["connection"] = json!("models");
    let wrong = hub.call(&mut alice, "email_send", named).await;
    assert_eq!(code(&wrong), "invalid", "{wrong}");

    // A sending-only key: its check is refused as restricted, which proves it, so it is kept.
    assert_eq!(
        add(&hub, &alice, &[("service", "resend"), ("key", SEND_ONLY)]).await,
        303
    );
    assert_eq!(
        add(
            &hub,
            &alice,
            &[
                ("service", "resend"),
                ("name", "bad"),
                ("key", "re_wrong_0000")
            ]
        )
        .await,
        400,
        "a key the service refuses outright is not kept"
    );

    // Sent: Resend got the email with the key; the agent gets its id, never the key.
    let before = seen.0.lock().unwrap().len();
    let sent = hub.call(&mut alice, "email_send", email.clone()).await;
    assert!(!crate::tenancy::tests::tenants::refused(&sent), "{sent}");
    let answer = devagotchi_mcp::outputs::payload_of(&sent);
    assert_eq!(answer["connection"], "resend");
    assert_eq!(answer["id"], "email_1");
    assert!(!sent.to_string().contains(SEND_ONLY), "{sent}");
    let reached = seen.0.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        reached,
        (
            "POST".into(),
            "/emails".into(),
            format!("Bearer {SEND_ONLY}")
        )
    );
    assert_eq!(seen.0.lock().unwrap().len(), before + 1);

    // Refused before anything is sent: no recipient, 51 of them, no body, a sender that is not
    // an address, and a field email_send does not take.
    for bad in [
        json!({ "from": "hub@example.com", "to": [], "subject": "x", "text": "x" }),
        json!({ "from": "hub@example.com", "to": vec!["a@example.com"; 51], "subject": "x", "text": "x" }),
        json!({ "from": "hub@example.com", "to": ["a@example.com"], "subject": "x" }),
        json!({ "from": "not an address", "to": ["a@example.com"], "subject": "x", "text": "x" }),
    ] {
        let out = hub.call(&mut alice, "email_send", bad.clone()).await;
        assert_eq!(code(&out), "invalid", "{bad}: {out}");
    }
    let unknown = hub
        .call(
            &mut alice,
            "email_send",
            json!({ "to": ["a@example.com"], "cc": "x" }),
        )
        .await;
    assert_eq!(code(&unknown), "invalid_arguments", "{unknown}");
    assert_eq!(seen.0.lock().unwrap().len(), before + 1);

    // Resend refuses the email: its reason comes back, coded.
    let mut refused_email = email.clone();
    refused_email["subject"] = json!(REFUSED_SUBJECT);
    let refused = hub.call(&mut alice, "email_send", refused_email).await;
    assert_eq!(code(&refused), "email_refused", "{refused}");
    assert!(refused.to_string().contains("not verified"), "{refused}");

    // Two Resend connections: the email names which.
    assert_eq!(
        add(
            &hub,
            &alice,
            &[("service", "resend"), ("name", "resend-two"), ("key", GOOD)]
        )
        .await,
        303
    );
    let which = hub.call(&mut alice, "email_send", email.clone()).await;
    assert_eq!(code(&which), "invalid", "{which}");
    let mut second = email.clone();
    second["connection"] = json!("resend-two");
    let through = hub.call(&mut alice, "email_send", second).await;
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&through)["connection"],
        "resend-two"
    );

    // One audit line per call: the connection and a count, never an address or a key.
    let lines: Vec<_> = hub
        .hub
        .audit
        .after(0, 1000)
        .await
        .unwrap()
        .into_iter()
        .filter(|line| line.tool == "email_send")
        .collect();
    let outcomes: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|l| {
            (
                l.broker.as_str(),
                l.operation_id.as_str(),
                l.outcome.as_str(),
            )
        })
        .collect();
    assert!(
        outcomes.contains(&("", "POST /emails to 1", "not_connected")),
        "{outcomes:?}"
    );
    assert!(
        outcomes.contains(&("resend", "POST /emails to 1", "ok")),
        "{outcomes:?}"
    );
    assert!(
        outcomes.contains(&("", "POST /emails to 1", "email_refused")),
        "{outcomes:?}"
    );
    for line in &lines {
        for secret in [GOOD, SEND_ONLY, "someone@example.com"] {
            assert!(!line.operation_id.contains(secret), "{line:?}");
        }
    }
}
