//! Connections as a module: a sealed secret is listed by its name and never its value; and, on
//! the test Postgres, the switch closes every door at once and opens them again with everything
//! kept.

use serde_json::json;

use super::service::{sealed_connection, sealed_vaultix};
use crate::commercial::tenancy::tests::tenants::{hosted_with, refused};
use crate::connections::apps::tests::{call, key};
use crate::connections::model::ON;
use crate::connections::store::StoredConnection;
use crate::connections::tests::{GOOD, connect, screen_list, screen_post, stand_in};
use crate::ops::flags::model::{Rule, Value};

#[test]
fn a_sealed_secret_is_listed_by_its_name_and_never_by_its_value() {
    let sealer = crate::identity::sealed::Sealer::ephemeral();
    let secret = "s3cret-never-shown";
    let vaultix = crate::ops::settings::store::StoredVaultix {
        url: "https://vaultix.example.com".into(),
        client_id: "machine".into(),
        sealed_secret: sealer.seal(crate::connections::VAULTIX_SEALED_AS, secret),
        enabled: true,
    };
    let connection = StoredConnection {
        name: "resend".into(),
        service: "resend".into(),
        sealed_key: sealer.seal("connection:t-home:resend", secret),
        hint: "4f2a".into(),
        secret_ref: None,
        created_by: "github:42".into(),
        created_at: 1_700_000_200,
        updated_at: 1_700_000_300,
        last_used_at: None,
    };
    let from_vaultix = StoredConnection {
        name: "stripe".into(),
        sealed_key: String::new(),
        hint: String::new(),
        secret_ref: Some("vaultix://p/prod/stripe#key".into()),
        ..connection.clone()
    };
    let mut all = Vec::new();
    all.extend(sealed_vaultix(&vaultix));
    all.extend(sealed_connection("t-home", &connection));
    all.extend(sealed_connection("t-home", &from_vaultix));
    let names: Vec<&str> = all.iter().map(|sealed| sealed.name.as_str()).collect();
    assert_eq!(
        names,
        ["vaultix.client_secret", "connection:t-home:resend"],
        "a connection Vaultix holds keeps nothing here"
    );
    let shown = serde_json::to_string(&all).unwrap();
    for hidden in [secret, &vaultix.sealed_secret, &connection.sealed_key] {
        assert!(!shown.contains(hidden), "{shown}");
    }
    let resend = &all[1];
    assert_eq!(
        (
            resend.domain.as_str(),
            resend.what.as_str(),
            resend.table.as_str()
        ),
        ("connections", "connection_key", "connector_keys")
    );
    assert_eq!(resend.sealed_at, Some(1_700_000_300));
    assert_eq!(resend.hint.as_deref(), Some("4f2a"));
}

/// Off, every door refuses `turned_off` with the flag's words and nothing reaches the service: the
/// screen, an AI's tools, an app's key, and a request a person was already asked to finish. On
/// again, what was connected still is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn turned_off_every_door_refuses_and_turned_on_again_nothing_is_lost() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (url, seen) = stand_in().await;
    hub.hub
        .connections
        .as_ref()
        .expect("a hub with accounts")
        .send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    assert_eq!(connect(&hub, &alice.cookie, "resend", "", GOOD).await, 200);
    let key = key(
        &hub,
        &alice,
        &[("name", "lovable"), ("connection", "resend")],
    )
    .await;
    let asked = hub
        .call(&mut alice, "connection_add", json!({ "service": "linear" }))
        .await;
    let asked = devagotchi_mcp::outputs::payload_of(&asked)["request"]
        .as_str()
        .expect("asks its person")
        .to_string();
    let before = seen.0.lock().unwrap().len();
    let body = json!({ "connection": "resend", "method": "GET", "path": "/domains" });

    let off = [Rule {
        when: Vec::new(),
        value: Value::Bool(false),
    }];
    let flags = hub.config.flags();
    flags.set("server", ON.key, &off).await.unwrap();

    let screen = screen_list(&hub, &alice.cookie).await;
    assert_eq!(screen.status(), 503);
    let said: serde_json::Value = screen.json().await.unwrap();
    assert_eq!(said["error"]["code"], "turned_off");
    assert_eq!(said["error"]["message"], ON.off);
    for (tool, input) in [
        ("connections", json!({})),
        ("connection_add", json!({ "service": "stripe" })),
        ("connection_call", body.clone()),
        (
            "email_send",
            json!({ "from": "a@example.com", "to": ["b@example.com"], "subject": "Hi", "text": "Hi" }),
        ),
    ] {
        let answer = hub.call(&mut alice, tool, input).await;
        assert!(refused(&answer), "{tool}: {answer}");
        assert!(
            answer.to_string().contains("turned_off"),
            "{tool}: {answer}"
        );
    }
    let app = call(&hub, Some(&key), body.clone()).await;
    assert_eq!(app.status(), 503);
    let page = crate::agenticff::input::http::INPUT_SUBMIT.path;
    let answered = screen_post(
        &hub,
        &alice.cookie,
        page,
        json!({ "id": asked, "answers": { "key": GOOD } }),
    )
    .await;
    assert_eq!(answered.status(), 503);
    assert_eq!(
        seen.0.lock().unwrap().len(),
        before,
        "nothing reached the service"
    );

    flags.set("server", ON.key, &[]).await.unwrap();
    let screen: serde_json::Value = screen_list(&hub, &alice.cookie).await.json().await.unwrap();
    assert_eq!(screen["connections"][0]["name"], "resend", "{screen}");
    assert_eq!(call(&hub, Some(&key), body).await.status(), 200);
}
