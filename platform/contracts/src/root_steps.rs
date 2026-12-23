//! Root steps (Desktop Commander parity C6, plan `.ai/machines/archive/root-steps.md`, ruling 23c):
//! one command a person approved with a passkey, which the hub signs and the machine's root
//! helper runs once as root. The hub signs; the link and the broker only carry; the helper
//! believes nothing but the signature, under the key it pinned when it was installed, and runs
//! a step's id once.

use serde::{Deserialize, Serialize};

use crate::{BridgeError, BridgeResult, OperationState};

/// The statement's format: a helper refuses any other.
pub const ROOT_STEP_FORMAT: u32 = 1;
/// How long after its approval a step may still start, in milliseconds.
pub const ROOT_STEP_STARTABLE_MS: u64 = 10 * 60 * 1000;
/// The longest a root step runs before the helper stops it, in milliseconds: `run`'s own limit.
pub const MAX_ROOT_STEP_MS: u64 = 86_400 * 1000;
/// The longest the helper holds a request for a running step before it answers that it still
/// runs, in milliseconds: `run`'s longest wait.
pub const MAX_ROOT_STEP_WAIT_MS: u64 = 50_000;
/// How long a helper keeps a finished step's answer, in milliseconds.
pub const ROOT_STEP_KEPT_MS: u64 = 60 * 60 * 1000;
/// The most bytes a step's arguments hold together: a command a person reads before approving.
pub const MAX_ROOT_STEP_ARGV_BYTES: usize = 16 * 1024;
/// The most bytes of a step's output a helper keeps and answers: its tail, `run`'s page.
pub const ROOT_STEP_OUTPUT_BYTES: usize = crate::MAX_OUTPUT_PAGE_BYTES;

/// What the hub signs once the person approved: this command, on this machine, once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootStep {
    /// [`ROOT_STEP_FORMAT`].
    pub format: u32,
    /// `rs_` and 32 lowercase hex digits: a helper runs an id once.
    pub id: String,
    /// The hub: the SHA-256 (hex) of its public URL, as a grant's origin names it.
    pub hub: String,
    /// The machine's name on the hub, which its helper pinned.
    pub machine: String,
    /// The machine's enrollment, as the hub knew it when the person approved.
    pub generation: String,
    /// Whose step it is.
    pub account: String,
    /// The AI client that asked for it.
    pub client: String,
    /// The program and its arguments; the program is an absolute path.
    pub argv: Vec<String>,
    /// The absolute directory it runs in.
    pub cwd: String,
    /// The longest it may run, in milliseconds.
    pub timeout_ms: u64,
    /// When the person approved it, in milliseconds since the Unix epoch.
    pub approved_at: u64,
    /// The last moment it may start, in milliseconds since the Unix epoch.
    pub startable_until: u64,
}

impl RootStep {
    /// The rules every statement keeps, whoever signed it; the helper checks them after the
    /// signature, the hub before it signs.
    pub fn check(&self) -> BridgeResult<()> {
        let refuse = |why: &str| Err(BridgeError::new("invalid_root_step", why));
        if self.format != ROOT_STEP_FORMAT {
            return refuse("unknown statement format");
        }
        if !valid_root_step_id(&self.id) {
            return refuse("the step id is not rs_ and 32 lowercase hex digits");
        }
        if self.hub.len() != 64 || !self.hub.bytes().all(|b| b.is_ascii_hexdigit()) {
            return refuse("the hub is not a SHA-256");
        }
        if self.machine.is_empty() || self.account.is_empty() || self.client.is_empty() {
            return refuse("the machine, account and client are named");
        }
        let Some(program) = self.argv.first() else {
            return refuse("no program");
        };
        if !program.starts_with('/') || !self.cwd.starts_with('/') {
            return refuse("the program and the directory are absolute paths");
        }
        if self.argv.iter().map(String::len).sum::<usize>() > MAX_ROOT_STEP_ARGV_BYTES
            || self
                .argv
                .iter()
                .chain([&self.cwd])
                .any(|a| a.contains('\0'))
        {
            return refuse("the command is too long or holds a NUL");
        }
        if !(1..=MAX_ROOT_STEP_MS).contains(&self.timeout_ms) {
            return refuse("the time limit is outside 1 ms to a day");
        }
        if self.startable_until <= self.approved_at
            || self.startable_until - self.approved_at > ROOT_STEP_STARTABLE_MS
        {
            return refuse("a step is startable for at most ten minutes after its approval");
        }
        Ok(())
    }
}

/// Whether `id` is a root step's id: `rs_` and 32 lowercase hex digits.
pub fn valid_root_step_id(id: &str) -> bool {
    id.len() == 35
        && id.starts_with("rs_")
        && id[3..]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A statement as the hub signed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedRootStep {
    /// The [`RootStep`]'s JSON, exactly the bytes signed.
    pub statement: String,
    /// The Ed25519 signature of [`root_step_signing_message`] of `statement`, base64
    /// (standard, padded).
    pub signature: String,
}

/// The exact bytes the hub signs for a step: a fixed prefix, then the statement, so nothing
/// else the hub signs can pass for a step.
pub fn root_step_signing_message(statement: &str) -> Vec<u8> {
    format!("devagotchi-root-step/{ROOT_STEP_FORMAT}\n{statement}").into_bytes()
}

/// A step as the helper answers it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootStepState {
    pub id: String,
    /// `running`, then `succeeded`, `failed`, `timed_out`, or `unknown` when the helper
    /// stopped while it ran.
    pub state: OperationState,
    pub exit_code: Option<i32>,
    /// stdout and stderr together, in the order written: the last
    /// [`ROOT_STEP_OUTPUT_BYTES`] of it.
    pub output: String,
    /// Whether the start of the output was cut.
    pub truncated: bool,
    /// How long it has run, or ran, in milliseconds.
    pub ms: u64,
}

/// What a root helper pinned when it was installed: the hub reads it before it asks a person,
/// so a step is never approved for a helper that would refuse it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootHelperFacts {
    /// The hub it believes: the SHA-256 (hex) of its public URL.
    pub hub: String,
    /// The machine name it runs steps for.
    pub machine: String,
    /// The SHA-256 (hex) of the hub key it believes.
    pub key_sha256: String,
}

/// What the broker asks its root helper, on the helper's socket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum RootHelperRequest {
    /// What it pinned.
    Facts {},
    /// Run a step, or wait for the one already running under its id, up to `wait_ms`.
    Run { step: SignedRootStep, wait_ms: u64 },
}

/// The root helper's answer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "status",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RootHelperResponse {
    Facts(RootHelperFacts),
    Step(RootStepState),
    Error(BridgeError),
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn step() -> RootStep {
        RootStep {
            format: ROOT_STEP_FORMAT,
            id: format!("rs_{}", "a".repeat(32)),
            hub: "0".repeat(64),
            machine: "web-1".into(),
            generation: "g1".into(),
            account: "acct_1".into(),
            client: "claude-code".into(),
            argv: vec![
                "/bin/sh".into(),
                "-c".into(),
                "systemctl restart web".into(),
            ],
            cwd: "/".into(),
            timeout_ms: 60_000,
            approved_at: 1_000,
            startable_until: 1_000 + ROOT_STEP_STARTABLE_MS,
        }
    }

    #[test]
    fn a_well_formed_step_passes_and_each_rule_refuses() {
        step().check().unwrap();
        let broken: Vec<fn(&mut RootStep)> = vec![
            |s| s.format = 2,
            |s| s.id = "rs_short".into(),
            |s| s.id = format!("rs_{}", "A".repeat(32)),
            |s| s.hub = "x".into(),
            |s| s.client = String::new(),
            |s| s.argv = vec![],
            |s| s.argv[0] = "sh".into(),
            |s| s.cwd = "tmp".into(),
            |s| s.argv.push("a\0b".into()),
            |s| s.argv.push("a".repeat(MAX_ROOT_STEP_ARGV_BYTES)),
            |s| s.timeout_ms = 0,
            |s| s.timeout_ms = MAX_ROOT_STEP_MS + 1,
            |s| s.startable_until = s.approved_at,
            |s| s.startable_until = s.approved_at + ROOT_STEP_STARTABLE_MS + 1,
        ];
        for (i, breaking) in broken.into_iter().enumerate() {
            let mut s = step();
            breaking(&mut s);
            assert_eq!(s.check().unwrap_err().code, "invalid_root_step", "rule {i}");
        }
    }

    #[test]
    fn the_signed_message_is_the_prefix_and_the_exact_statement() {
        let statement = serde_json::to_string(&step()).unwrap();
        let message = root_step_signing_message(&statement);
        assert_eq!(
            message,
            [b"devagotchi-root-step/1\n".as_slice(), statement.as_bytes()].concat()
        );
        let back: RootStep = serde_json::from_str(&statement).unwrap();
        assert_eq!(back, step());
        assert!(serde_json::from_str::<RootStep>(&statement.replace("}", ",\"x\":1}")).is_err());
    }

    #[test]
    fn the_helper_vocabulary_round_trips() {
        let request = RootHelperRequest::Run {
            step: SignedRootStep {
                statement: "{}".into(),
                signature: "AA==".into(),
            },
            wait_ms: 10,
        };
        let text = serde_json::to_string(&request).unwrap();
        assert!(text.starts_with("{\"action\":\"run\""), "{text}");
        let answer = RootHelperResponse::Error(BridgeError::new("x", "y"));
        let text = serde_json::to_string(&answer).unwrap();
        assert!(matches!(
            serde_json::from_str::<RootHelperResponse>(&text).unwrap(),
            RootHelperResponse::Error(e) if e.code == "x"
        ));
    }
}
