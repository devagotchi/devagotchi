//! A customer's page's decisions, pure: what a space holds against its plan's limits, a chain step
//! as the page shows it, the name a machine's person gave it, and the reason a suspension keeps.
//! The handlers (`http.rs`) hand it what they read.

use std::collections::BTreeMap;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{CustomerEvent, LimitUse, REASON_MAX};
use crate::commercial::tenancy::hosts::HostKind;
use crate::identity::accounts::tenants::Event;
use crate::site::{Cap, LIMIT_KEYS, Plan};

/// What a space holds, each counted as its plan's limits count it (`tenancy::gate`): its boards,
/// its machines (joined or with a live code), its AI apps connected now, and its addresses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    pub projects: usize,
    pub machines: usize,
    pub clients: usize,
    pub hosts: Vec<HostKind>,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// What `held` comes to against each limit of `plan` (`None`: the site lists no plans), in the
/// order of `site::LIMIT_KEYS`.
pub(super) fn limits(plan: Option<&Plan>, held: &Held) -> Vec<LimitUse> {
    let addresses = |kind: HostKind| held.hosts.iter().filter(|each| **each == kind).count();
    LIMIT_KEYS
        .iter()
        .map(|key| {
            let used = match *key {
                "projects" => held.projects,
                "machines" => held.machines,
                "usernames" => addresses(HostKind::Username),
                "domains" => addresses(HostKind::Custom),
                _ => held.clients,
            };
            let (most, unlimited) = match plan.map(|plan| plan.cap(key)) {
                Some(Cap::AtMost(most)) => (Some(most), false),
                Some(Cap::Unlimited) => (None, true),
                Some(Cap::Unset) | None => (None, false),
            };
            LimitUse {
                key: (*key).to_string(),
                used: count(used),
                most,
                unlimited,
            }
        })
        .collect()
}

/// `event` as the page shows it, its actor's name when `names` knows the account.
pub(super) fn event_row(event: Event, names: &BTreeMap<String, String>) -> CustomerEvent {
    CustomerEvent {
        by: names.get(&event.actor).cloned(),
        seq: event.seq,
        at: event.at,
        actor: event.actor,
        event: event.event,
        detail: event.detail,
    }
}

/// The name a machine's person gave it: its stored name without its space's tag.
pub(super) fn machine_name(stored: &str) -> String {
    crate::commercial::tenancy::machines::untagged(stored)
        .unwrap_or(stored)
        .to_string()
}

/// The reason a suspension keeps on the chain: trimmed, one line, at most [`REASON_MAX`]
/// characters; `invalid_reason` past that.
pub(super) fn reason(typed: &str) -> BridgeResult<String> {
    let line: String = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > REASON_MAX {
        return Err(BridgeError::new(
            "invalid_reason",
            format!("a reason is at most {REASON_MAX} characters"),
        ));
    }
    Ok(line)
}
