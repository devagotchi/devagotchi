//! The MCP sessions open on this hub, by account, so the hub tells a long session when its tool
//! list changes (`notifications/tools/list_changed`, the `listChanged` flag of MCP's tools
//! capability; Desktop Commander parity C10). A session's list changes when its person turns an
//! app's switches on or off on `/apps` (that account's sessions), and when the site changes,
//! which may show or hide the offers' tools (every session). Held in this process's memory:
//! a session that closed is dropped the next time the list is passed over, and a restart ends
//! every session, whose client starts a new one and lists the tools again.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rmcp::{RoleServer, service::Peer};

/// The open sessions, by the account each was opened for.
#[derive(Default)]
pub struct Sessions(Mutex<HashMap<String, Vec<Peer<RoleServer>>>>);

impl std::fmt::Debug for Sessions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Sessions({})", self.open())
    }
}

impl Sessions {
    fn held(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vec<Peer<RoleServer>>>> {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        held.retain(|_, peers| {
            peers.retain(|peer| !peer.is_transport_closed());
            !peers.is_empty()
        });
        held
    }

    /// A session `account`'s AI client opened and initialized.
    pub fn opened(&self, account: &str, peer: Peer<RoleServer>) {
        self.held()
            .entry(account.to_string())
            .or_default()
            .push(peer);
    }

    /// How many sessions are open.
    pub fn open(&self) -> usize {
        self.held().values().map(Vec::len).sum()
    }

    /// The sessions open, by the family of AI client that opened each (the catalog's names:
    /// `claude`, `chatgpt`, `grok`, `cursor`, `other`), for the sessions gauge.
    pub fn by_client(&self) -> std::collections::BTreeMap<&'static str, u64> {
        let mut open = std::collections::BTreeMap::new();
        for peer in self.held().values().flatten() {
            let family = peer
                .peer_info()
                .map(|info| crate::ops::analytics::funnel::client_family(&info.client_info.name))
                .unwrap_or("other");
            *open.entry(family).or_default() += 1;
        }
        open
    }

    /// Tell `account`'s open sessions (every session's, with `None`) that their tool list
    /// changed; each lists the tools again. Returns how many were told.
    pub fn tools_changed(&self, account: Option<&str>) -> usize {
        let peers: Vec<Peer<RoleServer>> = {
            let held = self.held();
            match account {
                Some(account) => held.get(account).cloned().unwrap_or_default(),
                None => held.values().flatten().cloned().collect(),
            }
        };
        for peer in &peers {
            let peer = peer.clone();
            tokio::spawn(async move {
                if let Err(error) = peer.notify_tool_list_changed().await {
                    tracing::debug!(target: "hub", %error, "tools/list_changed not delivered");
                }
            });
        }
        peers.len()
    }
}

/// Tell every session its tool list changed each time the site changes: the offers' tools show
/// only while the site has offers.
pub fn follow_site(sessions: Arc<Sessions>, site: Arc<crate::site::SiteCell>) {
    let mut changes = site.changes();
    tokio::spawn(async move {
        while changes.changed().await.is_ok() {
            sessions.tools_changed(None);
        }
    });
}
