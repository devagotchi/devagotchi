//! Root steps through the hub, end to end: an AI asks `run` with `as_root`; the person approves
//! on the step's page with a passkey (the software authenticator); the machine answers with the
//! root helper's own code (`devagotchi_root_helper::steps`), pinned to the key the hub serves.
//! So what the hub signs passes the helper's check and, on Linux and macOS, runs.

mod flow;
mod model;
mod refusals;

use std::sync::{Arc, Mutex};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use devagotchi_contracts::*;
use devagotchi_root_helper::{config::HelperConfig, steps::Steps};
use serde_json::{Value, json};

use super::model::PAGE;
use crate::commercial::tenancy::tests::hosted::{Hosted, Person, hosted_with};
use crate::identity::accounts::{
    Ceremony,
    agents::AgentEdit,
    api_keys::{NewKey, Scope},
    passkey::{Alg, Relying, soft::Authenticator, verify_registration},
};
use crate::machines::access::Access;

/// The machine every test links.
pub(super) const MACHINE: &str = "lab";

pub(super) fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub(super) struct World {
    pub hub: Hosted,
    pub owner: String,
    pub tenant: String,
    pub cookie: String,
    pub phone: Authenticator,
    pub helper: tempfile::TempDir,
}

/// What the machine's side answers.
pub(super) enum Helper {
    /// The root helper's own code, pinned to this hub's key and this machine.
    Real,
    /// A broker with no root helper.
    Missing,
    /// A helper that pinned these facts.
    Pinned(RootHelperFacts),
}

/// A hub with its owner signed in on a browser, and (with `passkey`) a passkey on their phone.
pub(super) async fn world(passkey: bool) -> Option<World> {
    let hub = hosted_with(None, |_, _| json!({"tenancy": {"mode": "single"}})).await?;
    let owner = hub
        .accounts
        .ensure_owner(None, "Owner", [93; 16])
        .await
        .unwrap();
    hub.config.learn_owner(&owner.id).unwrap();
    let session = hub.accounts.open_session(&owner.id, None).await.unwrap();
    let phone = Authenticator::for_site(Alg::Es256, "127.0.0.1", &hub.url);
    if passkey {
        let challenge = hub.accounts.challenge(Ceremony::Register, Some(&owner.id));
        let sent = phone.register(&challenge);
        let relying = Relying {
            rp_id: "127.0.0.1",
            origins: std::slice::from_ref(&hub.url),
        };
        let credential = verify_registration(relying, &challenge, sent.registration()).unwrap();
        hub.accounts
            .add_passkey_signed_in(&owner.id, &credential, "phone", &session)
            .await
            .unwrap();
    }
    Some(World {
        cookie: format!("dg_session={session}"),
        owner: owner.id,
        tenant: owner.tenant,
        phone,
        helper: tempfile::tempdir().unwrap(),
        hub,
    })
}

impl World {
    /// The owner's AI client, with `machines.run`: a key bound to the registered agent
    /// `worker`, as machine access asks of an AI (`Accounts::machine_identity`).
    pub async fn ai(&self) -> Person {
        let accounts = &self.hub.accounts;
        let agent = AgentEdit {
            id: "worker".into(),
            name: "Worker".into(),
            kind: "codex".into(),
            roles: vec!["worker".into()],
            enabled: true,
            wip_limit: None,
            version: 0,
        };
        // Registered once; a second client of the same agent reuses it.
        let _ = accounts.put_agent(&self.owner, &self.owner, &agent).await;
        let (_, token) = accounts
            .create_key(
                &self.tenant,
                &self.owner,
                &NewKey {
                    name: "Root steps".into(),
                    scopes: vec![Scope::MachinesRun],
                    machines: vec![],
                    projects: vec![],
                    connections: vec![],
                    agent_id: Some("worker".into()),
                    hours: 24,
                },
            )
            .await
            .unwrap();
        Person {
            token,
            cookie: String::new(),
            session: None,
        }
    }

    /// The root helper's own code, pinned to what the hub's key page says.
    pub async fn steps(&self) -> Arc<Steps> {
        let key: Value = self
            .hub
            .http
            .get(format!("{}{PAGE}/key", self.hub.url))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        Steps::open(&HelperConfig {
            hub_url: key["url"].as_str().unwrap().into(),
            hub_key: key["key"].as_str().unwrap().into(),
            machine: MACHINE.into(),
            peer_uid: 0,
            peer_gid: 0,
            socket: "/run/test.sock".into(),
            state: self.helper.path().display().to_string(),
        })
        .unwrap()
    }

    /// Link the machine, answering as `helper` says; returns every request it got.
    pub async fn machine(&self, helper: Helper) -> Arc<Mutex<Vec<RemoteRequest>>> {
        let devices = crate::machines::devices::Devices::new(self.hub.accounts.store().clone());
        let code = devices
            .issue_owned_code(&self.owner, MACHINE, [134; 16], 16)
            .await
            .unwrap();
        devices
            .enroll(MACHINE, &code, "machine-key", false)
            .await
            .unwrap();
        let binding = Access::new(self.hub.accounts.clone())
            .machine_administration(&self.owner, MACHINE, None)
            .await
            .unwrap()
            .binding;
        let mut calls = self
            .hub
            .hub
            .links
            .connect_remote_for_test(binding, "machine-key");
        let steps = match helper {
            Helper::Real => Some(self.steps().await),
            _ => None,
        };
        let seen = Arc::new(Mutex::new(Vec::new()));
        let kept = seen.clone();
        let links = self.hub.hub.links.clone();
        tokio::spawn(async move {
            while let Some((id, wire)) = calls.recv().await {
                kept.lock().unwrap().push(wire.remote.clone());
                let answer = match (&helper, &steps, wire.remote) {
                    (Helper::Missing, _, _) => Err(BridgeError::new(
                        "root_helper_missing",
                        "this broker has no root_helper in its broker.json",
                    )),
                    (Helper::Pinned(facts), _, RemoteRequest::RootHelper {}) => {
                        Ok(RemoteReply::RootHelper(facts.clone()))
                    }
                    (_, Some(steps), RemoteRequest::RootHelper {}) => {
                        Ok(RemoteReply::RootHelper(steps.facts()))
                    }
                    (_, Some(steps), RemoteRequest::RootStep { step, wait_ms }) => {
                        steps.run(&step, wait_ms).await.map(RemoteReply::RootStep)
                    }
                    (_, _, other) => Err(BridgeError::new(
                        "unexpected",
                        format!("{}", other.action()),
                    )),
                };
                let answer = match answer {
                    Ok(reply) => RemoteWireResponse::Ok(reply),
                    Err(error) => RemoteWireResponse::Error(error),
                };
                links.answer_remote_for_test(MACHINE, id, answer);
            }
        });
        seen
    }

    /// A request as the step's page makes it: the owner's browser, same origin.
    pub fn browser(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        self.hub
            .http
            .request(method, format!("{}{path}", self.hub.url))
            .header("cookie", &self.cookie)
            .header("origin", &self.hub.url)
    }

    /// The page's passkey options for step `id`: its challenge.
    pub async fn challenge(&self, id: &str) -> (reqwest::StatusCode, Value) {
        let response = self
            .browser(reqwest::Method::POST, &format!("{PAGE}/{id}/options"))
            .json(&json!({}))
            .send()
            .await
            .unwrap();
        (response.status(), response.json().await.unwrap())
    }

    /// The phone's answer to `challenge`, sent to approve step `id`.
    pub async fn answer(&mut self, id: &str, challenge: &[u8]) -> (reqwest::StatusCode, Value) {
        let sent = self.phone.assert(challenge);
        let response = self
            .browser(reqwest::Method::POST, &format!("{PAGE}/{id}/approve"))
            .json(&json!({
                "challenge": b64(challenge),
                "id": b64(&sent.credential_id),
                "clientDataJSON": b64(&sent.client_data_json),
                "authenticatorData": b64(&sent.authenticator_data),
                "signature": b64(&sent.signature),
            }))
            .send()
            .await
            .unwrap();
        (
            response.status(),
            response.json().await.unwrap_or(Value::Null),
        )
    }

    /// Approve step `id` as the person does: the options, then the phone's answer.
    pub async fn approve(&mut self, id: &str) -> (reqwest::StatusCode, Value) {
        let (status, options) = self.challenge(id).await;
        assert_eq!(status, 200, "{options}");
        let challenge = URL_SAFE_NO_PAD
            .decode(options["challenge"].as_str().unwrap())
            .unwrap();
        self.answer(id, &challenge).await
    }

    /// The events on the owner's tenant chain, oldest first.
    pub async fn events(&self) -> Vec<String> {
        let store = self.hub.accounts.store();
        crate::engine::store::transaction!(store, |c| {
            store.scope(c, &self.tenant).await?;
            Ok(sqlx::query_scalar::<_, String>(
                "SELECT event FROM tenancy_events WHERE tenant_id = $1 AND event LIKE 'root_step.%' ORDER BY seq",
            )
            .bind(&self.tenant)
            .fetch_all(&mut *c)
            .await?)
        })
        .unwrap()
    }
}

/// `run` as root on the machine: its arguments.
pub(super) fn ask(command: &str) -> Value {
    json!({"machine": MACHINE, "command": command, "as_root": true, "wait_seconds": 1})
}

/// A refused tool result's code and message.
pub(super) fn refusal(answer: &Value) -> (String, String) {
    let payload = devagotchi_mcp::outputs::payload_of(answer);
    (
        payload["code"].as_str().unwrap_or("").into(),
        payload["message"].as_str().unwrap_or("").into(),
    )
}

/// The step id in a pending refusal's message (its page's address).
pub(super) fn step_of(message: &str) -> String {
    let at = message.find("rs_").expect("a step id");
    message[at..at + 35].to_string()
}
