//! A root step as the hub keeps it, and what makes two asks the same step.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sha2::{Digest, Sha256};

/// Where a step's page is: `{PAGE}/{id}`.
pub const PAGE: &str = "/machines/root-steps";
/// How long a step waits for its person before it expires unanswered, in milliseconds.
pub const WAITING_FOR_MS: u64 = 15 * 60 * 1000;
/// The shells a root step runs in, by the name `run` takes, and their program.
pub const SHELLS: [(&str, &str); 2] = [("sh", "/bin/sh"), ("bash", "/bin/bash")];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Asked; waiting for its person.
    Waiting,
    /// Approved with a passkey and signed: the machine may run it.
    Approved,
    Denied,
    /// Not answered in time, or approved and not started in time.
    Expired,
    /// The machine ran it (whatever its outcome).
    Ran,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Expired => "expired",
            Self::Ran => "ran",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "waiting" => Self::Waiting,
            "approved" => Self::Approved,
            "denied" => Self::Denied,
            "expired" => Self::Expired,
            "ran" => Self::Ran,
            _ => return None,
        })
    }
}

/// What is asked for: a command, where, for whom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub account: String,
    pub client: String,
    pub machine: String,
    pub generation: String,
    pub command: String,
    /// The shell's program (`/bin/sh`, `/bin/bash`).
    pub shell: String,
    pub cwd: String,
    pub timeout_ms: u64,
}

impl Ask {
    /// The program and its arguments: the shell, `-c`, the command.
    pub fn argv(&self) -> Vec<String> {
        vec![self.shell.clone(), "-c".into(), self.command.clone()]
    }

    /// The same call asks for the same step: the SHA-256 of everything it is.
    pub fn digest(&self) -> String {
        let parts = serde_json::json!([
            self.account,
            self.client,
            self.machine,
            self.generation,
            self.argv(),
            self.cwd,
            self.timeout_ms,
        ]);
        hex::encode(Sha256::digest(parts.to_string().as_bytes()))
    }
}

/// The hub as a root step names it, and its helper pins it: the SHA-256 of its public URL, as
/// a grant's origin names it (`machines::link::Links::grant_origin`).
pub fn hub_origin(public_url: &str) -> String {
    hex::encode(Sha256::digest(public_url.as_bytes()))
}

/// The shell's program for `run`'s `shell`: `sh` when none is named.
pub fn shell(name: Option<&str>) -> BridgeResult<&'static str> {
    let name = name.unwrap_or("sh");
    SHELLS
        .iter()
        .find(|(shell, _)| *shell == name)
        .map(|(_, program)| *program)
        .ok_or_else(|| {
            BridgeError::new(
                "invalid_shell",
                "a root step runs in sh or bash: name one of them, or none",
            )
        })
}

/// A step, as stored.
#[derive(Debug, Clone)]
pub struct Step {
    pub tenant: String,
    pub id: String,
    pub ask: Ask,
    pub digest: String,
    pub status: Status,
    pub asked_at: u64,
    pub decided_at: Option<u64>,
    /// The approving passkey's id, hex.
    pub passkey: Option<String>,
    pub statement: Option<String>,
    pub signature: Option<String>,
    pub ended_at: Option<u64>,
    pub outcome: Option<String>,
    pub exit_code: Option<i32>,
}

impl Step {
    /// Whether it still waits for its person at `now`.
    pub fn waiting(&self, now: u64) -> bool {
        self.status == Status::Waiting && now < self.asked_at + WAITING_FOR_MS
    }

    /// Its page, on the hub at `public_url`.
    pub fn url(&self, public_url: &str) -> String {
        format!("{}{PAGE}/{}", public_url.trim_end_matches('/'), self.id)
    }
}
