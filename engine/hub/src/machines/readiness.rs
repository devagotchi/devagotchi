//! Whether a linked machine is ready (desktop-commander-parity P11; teardown §3.5: Desktop
//! Commander's device is online only while its MCP child answers): a connected link is not a
//! broker that answers. A machine is `online` only when its broker answers the cheap capability
//! probe (`broker_capabilities`: it admits no work, reads no paths) within [`READY_WITHIN`];
//! with the link up and the broker silent it is [`LINK_UP_BROKER_SILENT`], with words and a
//! `next` of its own. What `machines`, the person's pages and the add-a-machine screen's poll
//! (`machines::http`) report.
//!
//! The probe is not audited: it is the hub asking about its own link, as the list is drawn, and
//! no person's call. A machine on a build older than P11 cannot read the probe, and its link
//! ends the session on it; the stance is P11's (auto-update on connect, `machine_update`).

use std::time::Duration;

use devagotchi_contracts::{CapabilitiesInput, RequestBody, ResponseBody};

use crate::mcp::Hub;

/// How long a status waits for a linked machine's broker to answer: short, since every list
/// of machines waits on it; the probes of several machines run at once.
pub const READY_WITHIN: Duration = Duration::from_secs(2);

pub const ONLINE: &str = "online";
pub const OFFLINE: &str = "offline";
pub const REVOKED: &str = "revoked";
pub const NOT_ENROLLED: &str = "not_enrolled";
/// Its link is connected and its broker did not answer the probe in time, or refused it.
pub const LINK_UP_BROKER_SILENT: &str = "link_up_broker_silent";

/// What a silent broker's machine says about itself, and what to do.
pub const SILENT_NOTE: &str = "Its link is connected, but its broker did not answer within 2 seconds, so nothing can run there yet.";
pub const SILENT_NEXT: &str = "Wait a moment and look again: a broker that just started takes a few seconds. If it stays silent, machine_inspect says why, and machine_update restarts it.";

/// A linked machine's status, with its note and next when it has them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ready {
    pub status: &'static str,
    pub note: Option<&'static str>,
    pub next: Option<&'static str>,
}

impl Ready {
    pub const fn plain(status: &'static str) -> Self {
        Self {
            status,
            note: None,
            next: None,
        }
    }

    pub const SILENT: Ready = Ready {
        status: LINK_UP_BROKER_SILENT,
        note: Some(SILENT_NOTE),
        next: Some(SILENT_NEXT),
    };
}

/// What the probe's answer says about a machine whose link was connected when it was sent.
pub fn judged(answer: Option<Result<ResponseBody, devagotchi_contracts::BridgeError>>) -> Ready {
    match answer {
        Some(Ok(ResponseBody::Capabilities(_))) => Ready::plain(ONLINE),
        // Another answer, a refusal (`shutting_down`, a fault), or none in time.
        _ => Ready::SILENT,
    }
}

impl Hub {
    /// Whether linked machine `device` (as stored) is ready: `offline` without a link,
    /// `online` when its broker answers the probe in time, [`LINK_UP_BROKER_SILENT`] otherwise.
    pub(crate) async fn link_ready(&self, device: &str) -> Ready {
        if !self.links.connected(device) {
            return Ready::plain(OFFLINE);
        }
        let probe = self.links.call(
            device,
            RequestBody::BrokerCapabilities(CapabilitiesInput {}),
        );
        let answer = tokio::time::timeout(READY_WITHIN, probe).await.ok();
        // A link that went away while it was asked is offline, not silent.
        if !self.links.connected(device) {
            return Ready::plain(OFFLINE);
        }
        judged(answer)
    }
}
