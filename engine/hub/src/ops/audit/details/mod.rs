//! A call's arguments, output and cost, for `get_recent_tool_calls` and `get_usage_stats`:
//! kept beside the audit line the
//! call wrote, in this hub's memory only, for its newest [`KEPT`] calls. Never in the chain
//! (the chain holds what was done, not what was said) and never in Postgres: a hub restart or
//! another hub instance shows the call without them. Each is redacted and cut before it is
//! kept (`devagotchi_mcp::recent`), so no secret is held here (G8) and memory is bounded (G6).
//!
//! The call's line is found without threading its sequence number through every tool: the
//! MCP handler runs each call inside [`watching`], and the one append it makes (`Audit::record`)
//! names its sequence number to it ([`saw`]).

use std::cell::Cell;
use std::collections::VecDeque;
use std::future::Future;
use std::sync::Mutex;

/// Calls whose arguments and output this hub keeps.
pub const KEPT: usize = 1000;

tokio::task_local! {
    static LINE: Cell<Option<u64>>;
}

/// Run `call`, and say which audit line it wrote (the last, when a call wrote more than one).
pub async fn watching<F: Future>(call: F) -> (F::Output, Option<u64>) {
    LINE.scope(Cell::new(None), async {
        let output = call.await;
        (output, LINE.with(Cell::get))
    })
    .await
}

/// `seq` was just appended; a call being watched remembers it.
pub(super) fn saw(seq: u64) {
    let _ = LINE.try_with(|line| line.set(Some(seq)));
}

/// A label for an MCP session: the first 12 hex digits of its id's SHA-256. Enough to tell a
/// person's sessions apart; never the id, which admits requests to the session.
pub fn session_label(id: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(id.as_bytes()))[..12].to_string()
}

/// What one call said and answered, and what it cost, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    /// Who called, and which tool: what `get_usage_stats` sums a caller's costs by.
    pub subject: String,
    pub tool: String,
    /// When it was answered, RFC 3339 UTC: what the token page's window reads (`ops::service`).
    pub at: String,
    /// The MCP session it came in on, as a label made from its id ([`session_label`]), and
    /// the name its AI client registered with.
    pub session: Option<String>,
    pub client: Option<String>,
    /// Whether it answered with an error.
    pub failed: bool,
    pub arguments: Option<String>,
    pub output: Option<String>,
    pub cost: Option<devagotchi_contracts::CallCost>,
    /// The id the call's log lines carry in every process it passed, and how long each hop
    /// took (dev build and diagnostics, D2): `hub`, then `link`, `machine`, `ipc`, `broker`,
    /// `render` for a call routed to a machine.
    pub request_id: Option<String>,
    pub hops: Vec<devagotchi_contracts::Hop>,
}

#[derive(Default)]
pub(super) struct Details(Mutex<VecDeque<(u64, Detail)>>);

impl Details {
    fn kept(&self) -> std::sync::MutexGuard<'_, VecDeque<(u64, Detail)>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn keep(&self, seq: u64, detail: Detail) {
        let mut kept = self.kept();
        if kept.len() == KEPT {
            kept.pop_front();
        }
        kept.push_back((seq, detail));
    }

    /// Every kept cost of `subject`'s calls, by tool.
    pub(super) fn costs_of(&self, subject: &str) -> Vec<(String, devagotchi_contracts::CallCost)> {
        self.kept()
            .iter()
            .filter(|(_, detail)| detail.subject == subject)
            .filter_map(|(_, detail)| Some((detail.tool.clone(), detail.cost?)))
            .collect()
    }

    /// Every kept call of `subject`'s, oldest first, by its line.
    pub(super) fn of_subject(&self, subject: &str) -> Vec<(u64, Detail)> {
        self.kept()
            .iter()
            .filter(|(_, detail)| detail.subject == subject)
            .cloned()
            .collect()
    }

    pub(super) fn of(&self, seq: u64) -> Option<Detail> {
        self.kept()
            .iter()
            .rev()
            .find(|(kept, _)| *kept == seq)
            .map(|(_, detail)| detail.clone())
    }
}

#[cfg(test)]
mod tests;
