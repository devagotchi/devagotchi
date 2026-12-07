//! Closed remote IPC vocabulary; local IPC remains its existing separate request shape.
use super::*;
use crate::{
    OperationState, RequestBody, ResponseBody, RootHelperFacts, RootStepState, SignedRootStep,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteWireRequest {
    pub api_version: u32,
    pub remote: RemoteRequest,
}
/// Short-lived permission to observe one immutable admission. This is deliberately
/// a different type from execution authority and cannot refresh a process clock.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrantObservation {
    pub binding: GrantBinding,
    pub issued_at: i64,
    pub expires_at: i64,
}
impl GrantObservation {
    pub fn remaining_ms(&self, now: i64) -> BridgeResult<u64> {
        // Share the bounded lifetime validation, never execution-clock mutation.
        GrantAuthority {
            binding: self.binding.clone(),
            issued_at: self.issued_at,
            expires_at: self.expires_at,
        }
        .remaining_ms(now)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum RemoteRequest {
    Capabilities {},
    /// Separate negotiation leaves existing process capability replies unchanged.
    FileCapabilities {},
    PrepareFiles {
        origin: GrantOrigin,
        actor: GrantActor,
        level: GrantLevel,
        invocation: FileInvocation,
    },
    ExecuteFiles {
        authority: GrantAuthority,
        client: String,
        invocation: FileInvocation,
        step: FileStep,
    },
    /// End a read invocation; this cannot execute or renew filesystem work.
    FinishFiles {
        binding: GrantBinding,
    },
    Prepare {
        origin: GrantOrigin,
        actor: GrantActor,
        level: GrantLevel,
        request: RequestBody,
    },
    Execute {
        authority: GrantAuthority,
        client: String,
        request: RequestBody,
    },
    Refresh {
        authority: GrantAuthority,
    },
    /// Read lifecycle evidence for the exact admitted identity. This confers no
    /// execution authority and never extends the broker's monotonic deadline.
    Status {
        binding: GrantBinding,
    },
    Observe {
        observation: GrantObservation,
        client: String,
        request: RequestBody,
    },
    Control {
        control: GrantControl,
        client: String,
        request: RequestBody,
    },
    Interrupt {
        notice: GrantInterruption,
    },
    /// Whether this machine has a root helper, and what it pinned (root steps, C6).
    RootHelper {},
    /// A root step a person approved, as the hub signed it: the broker hands it to its root
    /// helper, which believes only the signature. The same step again waits for it, up to
    /// `wait_ms`.
    RootStep {
        step: SignedRootStep,
        wait_ms: u64,
    },
}
impl RemoteRequest {
    /// How long past the IPC deadline its answer may take: a process wait or a document job
    /// holds for its own bound. Every hop that waits for the answer (the hub's link call, the
    /// link's pool, the broker's IPC client) adds this to its deadline.
    pub fn held_for(&self) -> std::time::Duration {
        match self {
            // An observation carries a wait too (`run`'s operation_wait, a hub user's): every
            // hop waits for it as for an executed one, or an answer at its own limit loses the
            // race against the bare IPC deadline (`ipc_timeout` on a command slower than that).
            Self::Execute { request, .. } | Self::Observe { request, .. } => request.held_for(),
            Self::ExecuteFiles { invocation, .. } => invocation.held_for(),
            Self::RootStep { wait_ms, .. } => std::time::Duration::from_millis(*wait_ms),
            Self::Capabilities {}
            | Self::FileCapabilities {}
            | Self::PrepareFiles { .. }
            | Self::FinishFiles { .. }
            | Self::Prepare { .. }
            | Self::Refresh { .. }
            | Self::Status { .. }
            | Self::Control { .. }
            | Self::Interrupt { .. }
            | Self::RootHelper {} => std::time::Duration::ZERO,
        }
    }

    /// Its action's wire name (`prepare`, `execute`, …), for the broker's log.
    pub fn action(&self) -> &'static str {
        match self {
            Self::Capabilities {} => "capabilities",
            Self::FileCapabilities {} => "file_capabilities",
            Self::PrepareFiles { .. } => "prepare_files",
            Self::ExecuteFiles { .. } => "execute_files",
            Self::FinishFiles { .. } => "finish_files",
            Self::Prepare { .. } => "prepare",
            Self::Execute { .. } => "execute",
            Self::Refresh { .. } => "refresh",
            Self::Status { .. } => "status",
            Self::Observe { .. } => "observe",
            Self::Control { .. } => "control",
            Self::Interrupt { .. } => "interrupt",
            Self::RootHelper {} => "root_helper",
            Self::RootStep { .. } => "root_step",
        }
    }

    /// The machine request it carries (`operation_start`, `operation_wait`, …), if any.
    pub fn carried(&self) -> Option<&'static str> {
        match self {
            Self::Prepare { request, .. }
            | Self::Execute { request, .. }
            | Self::Observe { request, .. }
            | Self::Control { request, .. } => Some(request.method()),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RemoteReply {
    Capabilities {
        version: u32,
        os: String,
        sandbox_levels: Vec<GrantLevel>,
    },
    FileCapabilities {
        version: u32,
        sandbox_levels: Vec<GrantLevel>,
    },
    FileExecuted {
        operation_id: String,
        outcome: FileOutcome,
        replayed: bool,
    },
    FileFinished {
        operation_id: String,
        error_code: Option<String>,
    },
    FileStatus {
        operation_id: String,
        state: FileExecutionState,
    },
    Prepared {
        action: GrantAction,
        operation_key: String,
        input_sha256: String,
        call: GrantCall,
    },
    Executed(ResponseBody),
    Controlled(ResponseBody),
    Observed {
        response: ResponseBody,
        /// False only when an observation-bounded wait needs another permission check.
        ready: bool,
    },
    Refreshed {
        operation_id: String,
    },
    Status {
        operation_id: String,
        state: OperationState,
        exit_code: Option<i32>,
    },
    Interrupted {
        count: u32,
    },
    RootHelper(RootHelperFacts),
    RootStep(RootStepState),
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "status",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RemoteWireResponse {
    Ok(RemoteReply),
    Error(BridgeError),
}
