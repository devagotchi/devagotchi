//! What mail does is in the hub's log (POA&M 194): choosing a provider and each send kept write one
//! `info` line `act` each, as the hub's log writes it (`devagotchi_diagnostics::logs::line`): the
//! provider and the outcome, never a key or the recipient.

use std::sync::{Arc, Mutex};

use serde_json::{Map, Value, json};
use tracing_subscriber::layer::{Context, SubscriberExt};

use super::http::world;
use super::stand_in::{StandIn, postmark};

/// Every line the hub logs, as its log file has it.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<Map<String, Value>>>>);

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Lines {
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == "hub" {
            let line = devagotchi_diagnostics::logs::line("hub", event);
            self.0.lock().unwrap().push(line);
        }
    }
}

impl Lines {
    fn acts(&self, kind: &str) -> Vec<Map<String, Value>> {
        let lines = self.0.lock().unwrap();
        let acts = lines.iter().filter(|line| line["message"] == "act");
        acts.filter(|line| line["kind"] == kind).cloned().collect()
    }
}

#[tokio::test]
async fn choosing_a_provider_and_each_send_write_one_act_line_naming_no_key_or_recipient() {
    let lines = Lines::default();
    let _default =
        tracing::subscriber::set_default(tracing_subscriber::registry().with(lines.clone()));
    // A scoped subscriber is asked only on the thread a callsite is first reached on; a second
    // one, kept alive, makes tracing ask every subscriber (as `tenancy::tests::acts` does).
    let _second = tracing::Dispatch::new(tracing_subscriber::registry());
    tracing::callsite::rebuild_interest_cache();
    let world = or_skip!(world());
    let owner = crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;
    let vendor = StandIn::start(&postmark::KIT).await;
    let providers = world.hub.hub.providers.as_ref().unwrap();
    providers.send_checks_to(&vendor.url);
    world.mail().send_api_to(&vendor.url);

    let save = json!({ "provider": "postmark", "credentials": { "server_token": postmark::KIT.key },
                       "from": "Hub <hub@example.com>" });
    let (status, saved) = world.post("/api/v1/notify/mail", &owner, save).await;
    assert_eq!(status, 200, "{saved}");
    let chosen = lines.acts("mail.chosen");
    assert_eq!(chosen.len(), 1, "{chosen:#?}");
    assert_eq!(chosen[0]["provider"], "postmark", "{chosen:#?}");

    let to = json!({ "to": "ada@example.com" });
    let (_, tested) = world.post("/api/v1/notify/mail/test", &owner, to).await;
    assert_eq!(tested["ok"], true, "{tested}");
    let sent = lines.acts("mail.sent");
    assert_eq!(sent.len(), 1, "{sent:#?}");
    assert_eq!(
        (&sent[0]["purpose"], &sent[0]["provider"]),
        (&json!("test"), &json!("Postmark")),
        "{sent:#?}"
    );
    assert!(lines.acts("mail.refused").is_empty());
    let all = Value::from(lines.0.lock().unwrap().clone()).to_string();
    for secret in [postmark::KIT.key, "ada@example.com", "a…@example.com"] {
        assert!(!all.contains(secret), "{secret} in the log: {all}");
    }
}
