//! The updates domain's typed endpoints (`.ai/patterns/api.md`), for Cloud Admin › Settings ›
//! Updates: read with `service:read`, changed with `service:manage`, from this hub's own pages.
//!
//! - [`UPDATES_GET`]: the channel, what runs, what changed, the history and the backups.
//! - [`UPDATES_SET`]: the channel (release, main or a pinned version) and whether updates are held.
//! - [`UPDATES_ACT`]: update now, roll back to the version before, or back up now.

use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

/// The operator steers the hub's updates; no AI does.
const OPERATOR: Ai = Ai::PersonOnly("the operator steers the hub's updates from Cloud Admin");

/// `updates_get`: what the Updates screen shows.
pub const UPDATES_GET: Endpoint = Endpoint {
    name: "updates_get",
    method: HttpMethod::Get,
    path: "/api/v1/updates",
    input: None,
    output: "UpdatesAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
};

/// `updates_set`: the channel, and whether updates are held.
pub const UPDATES_SET: Endpoint = Endpoint {
    name: "updates_set",
    method: HttpMethod::Post,
    path: "/api/v1/updates/set",
    input: Some("UpdatesSet"),
    output: "UpdatesAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "invalid_channel",
        "invalid_tag",
        "updates_unavailable",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
};

/// `updates_act`: update now, roll back, or back up now.
pub const UPDATES_ACT: Endpoint = Endpoint {
    name: "updates_act",
    method: HttpMethod::Post,
    path: "/api/v1/updates/act",
    input: Some("UpdatesAct"),
    output: "UpdatesAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_act",
        "nothing_to_roll_back",
        "updates_unavailable",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
};

/// Every updates endpoint, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[UPDATES_GET, UPDATES_SET, UPDATES_ACT];
