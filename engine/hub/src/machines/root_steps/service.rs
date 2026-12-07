//! `run` with `as_root`: check that the machine's root helper will take a step from this hub,
//! ask the person (a waiting step, a push to their phone), wait for their passkey, then carry
//! the signed step to the machine and answer what it did.

use std::time::{Duration, Instant};

use devagotchi_contracts::*;
use ed25519_dalek::SigningKey;
use rmcp::{RoleServer, service::RequestContext};
use sha2::{Digest, Sha256};

use super::model::{Ask, PAGE, Status, Step, hub_origin, shell};
use super::store;
use crate::identity::accounts::api_keys::Scope;
use crate::machines::access::Access;
use crate::machines::devices::MachineBinding;
use crate::machines::run::{RunInput, RunOutput};
use crate::mcp::Hub;
use crate::mcp::tools::AccessCaller;

/// How often a waiting call looks at its step again.
const POLL: Duration = Duration::from_millis(500);

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

fn no_passkey() -> BridgeError {
    BridgeError::new(
        "passkey_required",
        "a root step is approved with a passkey: the person adds one on this hub's /account page first",
    )
}

/// The directory a root step runs in: absolute, `/` when none is named.
fn root_cwd(cwd: Option<&str>) -> BridgeResult<String> {
    match cwd {
        None => Ok("/".into()),
        Some(cwd) if cwd.starts_with('/') => Ok(cwd.into()),
        Some(_) => Err(BridgeError::new(
            "invalid_cwd",
            "a root step's cwd is an absolute path (no workspace or ~ applies to root)",
        )),
    }
}

/// The SHA-256 of the key a helper must have pinned for this hub.
pub fn key_sha256(key: &SigningKey) -> String {
    hex::encode(Sha256::digest(key.verifying_key().as_bytes()))
}

impl Hub {
    /// `run` with `as_root` (see the module docs). `wait_s` and `timeout_s` are `run`'s own,
    /// already bounded.
    pub(crate) async fn run_as_root(
        &self,
        input: &RunInput,
        wait_s: u64,
        timeout_s: u64,
        context: &RequestContext<RoleServer>,
    ) -> BridgeResult<RunOutput> {
        let until = Instant::now() + Duration::from_secs(wait_s);
        let caller = AccessCaller::new(context).await?;
        caller.scope(Scope::MachinesRun)?;
        let subject = caller.subject.clone();
        let tenant = subject.tenant.clone().ok_or_else(no_passkey)?;
        let accounts = caller.accounts.clone();
        if accounts.passkeys_of(&subject.id).await?.is_empty() {
            return Err(no_passkey());
        }
        let binding = Access::new(accounts.clone())
            .request_machine(&subject.id, &caller.actor(), &input.machine)
            .await?;
        caller.request_scope(&self.shown_name(&subject, &input.machine), None)?;
        if input.command.trim().is_empty() {
            return Err(BridgeError::new("invalid_request", "the command is empty"));
        }
        let ask = Ask {
            account: subject.id.clone(),
            client: subject
                .client
                .clone()
                .unwrap_or_else(|| "an AI client".into()),
            machine: binding.name.clone(),
            generation: binding.generation.clone(),
            command: input.command.clone(),
            shell: shell(input.shell.as_deref())?.into(),
            cwd: root_cwd(input.cwd.as_deref())?,
            timeout_ms: timeout_s.saturating_mul(1000),
        };
        let argv_bytes: usize = ask.argv().iter().map(String::len).sum();
        if argv_bytes > MAX_ROOT_STEP_ARGV_BYTES {
            return Err(BridgeError::new(
                "invalid_request",
                "a root step's command is at most 16 KiB: put a longer script in a file first",
            ));
        }
        // The helper must take a step from this hub before anyone is asked to approve one.
        let key = store::key(&accounts.store).await?;
        self.root_helper_ready(&binding, &key).await?;
        let id = format!("rs_{}", hex::encode(crate::machines::random::<16>()));
        let (mut step, new) = store::ask(&accounts.store, &tenant, &id, &ask, now_ms()).await?;
        if new {
            self.announce_root_step(&step);
        }
        while step.waiting(now_ms()) && Instant::now() < until {
            tokio::time::sleep(POLL).await;
            step = store::load(&accounts.store, &tenant, &step.id)
                .await?
                .ok_or_else(|| BridgeError::new("account_store", "a root step went away"))?;
        }
        match step.status {
            Status::Approved => {}
            Status::Waiting if step.waiting(now_ms()) => return Err(self.pending(&step)),
            Status::Waiting | Status::Expired => {
                return Err(BridgeError::new(
                    "approval_expired",
                    "nobody approved this root step in time: ask again when the person is there",
                ));
            }
            Status::Denied => {
                return Err(BridgeError::new(
                    "approval_denied",
                    format!("the person denied this root step on {}", step.ask.machine),
                ));
            }
            Status::Ran => {
                return Err(BridgeError::new(
                    "already_ran",
                    "this root step ran in another call, which answered its output: ask again to run it again",
                ));
            }
        }
        let signed = SignedRootStep {
            statement: step.statement.clone().unwrap_or_default(),
            signature: step.signature.clone().unwrap_or_default(),
        };
        let wait_ms = until
            .saturating_duration_since(Instant::now())
            .max(Duration::from_secs(1))
            .as_millis() as u64;
        let reply = self
            .links
            .call_remote(
                &binding.name,
                RemoteRequest::RootStep {
                    step: signed,
                    wait_ms,
                },
            )
            .await;
        let state = match reply {
            Ok(RemoteReply::RootStep(state)) => state,
            Ok(_) => {
                return Err(BridgeError::new(
                    "internal_error",
                    "the machine answered a root step with something else",
                ));
            }
            Err(error) if error.code == "step_expired" => {
                store::settle(&accounts.store, &tenant, &step.id, Err(()), now_ms()).await?;
                return Err(error);
            }
            // Offline, or a refusal: the step stays approved until it can no longer start.
            Err(error) => return Err(error),
        };
        if state.state.terminal() {
            store::settle(&accounts.store, &tenant, &step.id, Ok(&state), now_ms()).await?;
        }
        Ok(RunOutput {
            next: (!state.state.terminal()).then(|| {
                format!(
                    "still running as root on {}: call run again with the same input to wait for it",
                    step.ask.machine
                )
            }),
            machine: input.machine.clone(),
            operation_id: step.id,
            state: state.state,
            exit_code: state.exit_code,
            output: state.output,
            truncated: state.truncated,
        })
    }

    /// The machine's root helper is there and pinned this hub, this machine and this key.
    async fn root_helper_ready(
        &self,
        binding: &MachineBinding,
        key: &SigningKey,
    ) -> BridgeResult<()> {
        let facts = match self
            .links
            .call_remote(&binding.name, RemoteRequest::RootHelper {})
            .await
        {
            Ok(RemoteReply::RootHelper(facts)) => facts,
            Ok(_) => {
                return Err(BridgeError::new(
                    "internal_error",
                    "the machine answered with something else",
                ));
            }
            Err(error) if error.code == "invalid_request" => {
                return Err(BridgeError::new(
                    "root_helper_missing",
                    format!(
                        "{} runs a broker older than root steps: update it, then install the root helper there (install-devagotchi.sh --root-helper, as root)",
                        binding.name
                    ),
                ));
            }
            Err(error) => return Err(error),
        };
        let ours = RootHelperFacts {
            hub: hub_origin(&self.config.public_url),
            machine: binding.name.clone(),
            key_sha256: key_sha256(key),
        };
        if facts != ours {
            return Err(BridgeError::new(
                "root_helper_mismatch",
                format!(
                    "the root helper on {} was installed for another hub, machine name or hub key: run install-devagotchi.sh --root-helper there again, as root",
                    binding.name
                ),
            ));
        }
        Ok(())
    }

    /// Tell the person's phones a step waits: the machine and the client, never the command.
    fn announce_root_step(&self, step: &Step) {
        let Some(push) = self.push.clone() else {
            return;
        };
        let people = vec![step.ask.account.clone()];
        let payload = serde_json::json!({
            "title": "Root step waiting",
            "body": format!("{} asks to run a command as root on {}", step.ask.client, step.ask.machine),
            "url": format!("{PAGE}/{}", step.id),
            "tag": step.id,
        });
        tokio::spawn(async move { push.notify(&people, &payload).await });
    }

    /// What a call answers while its step waits for its person.
    fn pending(&self, step: &Step) -> BridgeError {
        BridgeError::new(
            "approval_pending",
            format!(
                "waiting for the person to approve this root step with a passkey at {} (sent to their phone). Call run again with the same input to keep waiting; unanswered, it expires {} minutes after it was asked.",
                step.url(&self.config.public_url),
                super::model::WAITING_FOR_MS / 60_000,
            ),
        )
    }
}
