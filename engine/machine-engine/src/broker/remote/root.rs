//! Root steps (C6, plan `.ai/machines/archive/root-steps.md`): the broker only carries them. It
//! hands the machine's root helper a step the hub signed and brings back the helper's answer.
//! It checks nothing a forger could get past, because it is not what stops one: the helper
//! believes only the hub's signature, for its own machine, once per step.

use devagotchi_contracts::*;

use crate::broker::Broker;

/// Where the installer's root helper listens (`install-devagotchi.sh --root-helper`).
#[cfg(unix)]
pub const DEFAULT_SOCKET: &str = "/run/devagotchi-root-helper/helper.sock";

fn missing(why: &str) -> BridgeError {
    BridgeError::new(
        "root_helper_missing",
        format!(
            "{why}: root steps need the root helper on this machine (install-devagotchi.sh --root-helper, as root)"
        ),
    )
}

impl Broker {
    /// What the root helper pinned.
    pub(super) async fn root_helper_facts(&self) -> BridgeResult<RemoteReply> {
        match self.ask_root_helper(RootHelperRequest::Facts {}).await? {
            RootHelperResponse::Facts(facts) => Ok(RemoteReply::RootHelper(facts)),
            RootHelperResponse::Error(error) => Err(error),
            RootHelperResponse::Step(_) => Err(unexpected()),
        }
    }

    /// Hand a signed step to the root helper; the same step again waits for it.
    pub(super) async fn root_step(
        &self,
        step: SignedRootStep,
        wait_ms: u64,
    ) -> BridgeResult<RemoteReply> {
        let wait_ms = wait_ms.min(MAX_ROOT_STEP_WAIT_MS);
        match self
            .ask_root_helper(RootHelperRequest::Run { step, wait_ms })
            .await?
        {
            RootHelperResponse::Step(state) => Ok(RemoteReply::RootStep(state)),
            RootHelperResponse::Error(error) => Err(error),
            RootHelperResponse::Facts(_) => Err(unexpected()),
        }
    }

    /// Ask the helper broker.json names, or the installer's: root's socket at
    /// [`DEFAULT_SOCKET`]. Only root can make that socket and its directory, which the IPC
    /// checks, so a broker needs no setting to find the helper root installed.
    #[cfg(unix)]
    async fn ask_root_helper(
        &self,
        request: RootHelperRequest,
    ) -> BridgeResult<RootHelperResponse> {
        let (socket, owner) = match &self.shared.config.root_helper {
            Some(settings) => (settings.socket.as_str(), settings.owner_uid),
            None => (DEFAULT_SOCKET, 0),
        };
        devagotchi_ipc::helper_request(std::path::Path::new(socket), owner, &request)
            .await
            .map_err(|error| match error.code.as_str() {
                "root_helper_missing" => missing(&error.message),
                _ => error,
            })
    }

    #[cfg(not(unix))]
    async fn ask_root_helper(&self, _: RootHelperRequest) -> BridgeResult<RootHelperResponse> {
        Err(missing("root steps run on Linux and macOS machines"))
    }
}

fn unexpected() -> BridgeError {
    BridgeError::new(
        "internal_error",
        "the root helper answered another request's answer",
    )
}
