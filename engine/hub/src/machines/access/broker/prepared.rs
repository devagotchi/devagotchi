//! Closed operations carried by the shared, private preparation and selection owner.
use super::*;

/// The refusal for an invocation the machine's broker is too old to run: the hub writes it
/// and only tests compare it (`.ai/machines/patterns/link.md`, rule 1).
pub(crate) const REFUSAL_MACHINE_UPDATE_REQUIRED: &str = "machine_update_required";

#[derive(Debug, Clone)]
pub(super) enum PreparedInput {
    Start(StartInput),
    Files(FileInvocation),
}
impl PreparedInput {
    pub(super) fn key(&self) -> &str {
        match self {
            Self::Start(input) => &input.idempotency_key,
            Self::Files(input) => &input.key,
        }
    }
    pub(super) fn action(&self) -> GrantAction {
        match self {
            Self::Start(input) => {
                if input.interactive.is_some() {
                    GrantAction::ProcessStart
                } else {
                    GrantAction::Exec
                }
            }
            Self::Files(input) => input.action(),
        }
    }
    /// Refused, with what to update, when the broker's remote file access `version` predates
    /// this invocation's: an older link could not parse it, so it is never sent
    /// (`.ai/machines/patterns/link.md`, rule 3).
    pub(super) fn needs(&self, version: u32, machine: &str) -> BridgeResult<()> {
        let Self::Files(invocation) = self else {
            return Ok(());
        };
        let needed = invocation.version();
        if version >= needed {
            return Ok(());
        }
        Err(BridgeError::new(
            REFUSAL_MACHINE_UPDATE_REQUIRED,
            format!(
                "the machine {machine} runs an older build (remote file access {version}): through a hub with accounts, this tool needs remote file access {needed}. Update the machine (machine_update {machine}), then try again"
            ),
        ))
    }
    pub(super) fn capabilities(&self) -> RemoteRequest {
        match self {
            Self::Start(_) => RemoteRequest::Capabilities {},
            Self::Files(_) => RemoteRequest::FileCapabilities {},
        }
    }
    pub(super) fn prepare(
        &self,
        origin: GrantOrigin,
        actor: GrantActor,
        level: GrantLevel,
    ) -> RemoteRequest {
        match self {
            Self::Start(input) => RemoteRequest::Prepare {
                origin,
                actor,
                level,
                request: RequestBody::OperationStart(input.clone()),
            },
            Self::Files(invocation) => RemoteRequest::PrepareFiles {
                origin,
                actor,
                level,
                invocation: invocation.clone(),
            },
        }
    }
}
