//! The diagnostic levels (`.ai/ops/patterns/measurement.md`, platform-foundations F2): level 1, the
//! service's export, an ops flag; level 2, one account's advanced diagnostics; level 3, the whole
//! hub at debug. The flags the Service pages and level 1 are, the limits, and what Cloud Admin ›
//! Service › Diagnostics reads and sends. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::flags::model::{Fixed, Flag, Kind, release};

/// Cloud Admin › Service, its pages and their endpoints: unfinished on the hosted service until the
/// operator has looked at them in the local loop.
pub const SCREENS: Flag = release(
    "observe.screens",
    "Cloud Admin's Service pages: the service's health, its errors, one request's trace and the diagnostic levels.",
    "The Service pages are not available on this hub yet.",
);

/// Level 1: the hub's traces, metrics and logs sent to the telemetry provider in use. Off as it
/// ships (level 0, measurement.md): the operator turns it on once a provider is set, and off
/// again; the hub's own measurements go on either way.
pub const SERVICE: Flag = Flag {
    key: "observe.service",
    kind: Kind::Ops,
    default: Fixed::Bool(false),
    rules: &[],
    label: "Send the hub's traces, metrics and logs to the telemetry provider in use (diagnostic level 1).",
    off: "Sending to the telemetry provider is paused on this hub.",
    ui: false,
    values: &[],
    // Changed on Settings › Flags and on Service › Diagnostics alike, through `flags_set`.
    home: None,
};

/// The flags the levels declare (`crate::flags`).
pub const FLAGS: &[Flag] = &[SCREENS, SERVICE];

/// The longest a level-2 window and a level-3 window last, in seconds.
pub const ADVANCED_MOST: u64 = 24 * 3600;
pub const DEBUG_MOST: u64 = 3600;
/// How often every process reads the levels again (another may have changed one).
pub const REFRESH_SECS: u64 = 10;
/// Windows that ended, kept for the page: the newest.
pub const RECENT: usize = 12;
/// Where the levels are shown.
pub const PAGE: &str = "/cloud/service/diagnostics";

/// `GET /api/v1/observe/levels`: each level, who turned it on and when it ends, and what the reader
/// may change.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct LevelsAnswer {
    pub service: ServiceLevel,
    /// Level 2: each account's open window, the one ending first first.
    pub advanced: Vec<Window>,
    /// Level 3, while it is on.
    pub debug: Option<Window>,
    /// Windows of either that ended, newest first.
    pub ended: Vec<Window>,
    /// Whether the reader turns level 2 on for a customer (`support:access`) and level 3
    /// (`service:manage`).
    pub can_advance: bool,
    pub can_debug: bool,
    pub advanced_most_hours: u32,
    pub debug_most_minutes: u32,
    /// How long a request's trace is kept, and the share kept when nothing asks for more.
    pub traces_kept_hours: u32,
    pub sample: f64,
}

/// Level 1: whether it is on, where it sends, and who last changed it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ServiceLevel {
    /// The flag's value (`observe.service`).
    pub on: bool,
    /// Whether this process sends now: on, with a target.
    pub sending: bool,
    /// The collector's host this process sends to, set at start (none: no target then).
    pub target: Option<String>,
    /// Who named it: `config` or the telemetry provider's name.
    pub from: Option<String>,
    /// Who last set the flag, and when (RFC 3339): none while it is as it ships.
    pub changed_by: Option<String>,
    pub changed_at: Option<String>,
    /// Whether the reader changes it (`settings:manage`, through `flags_set`).
    pub can_change: bool,
    /// The flag's key, for `flags_set`.
    pub flag: String,
}

/// One window of level 2 or 3.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Window {
    pub id: String,
    pub level: u8,
    /// Level 2's account, and its name when it has one.
    pub account: Option<String>,
    pub account_name: Option<String>,
    /// Who turned it on (an account), and their name.
    pub by: String,
    pub by_name: Option<String>,
    pub started_at: String,
    pub ends_at: String,
    /// When it was turned off early, and by whom; none while it runs or once it ran out.
    pub ended_at: Option<String>,
    pub ended_by: Option<String>,
    /// Whether the reader is its account, or turned it on.
    pub yours: bool,
}

/// `POST /api/v1/observe/advanced`: level 2 for `account` for `hours` (1 to 24, default 24), or off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct AdvancedSet {
    pub account: String,
    pub on: bool,
    #[serde(default)]
    pub hours: Option<u32>,
}

/// `POST /api/v1/observe/debug`: level 3 for `minutes` (1 to 60, default 60), or off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DebugSet {
    pub on: bool,
    #[serde(default)]
    pub minutes: Option<u32>,
}

/// What a change answers: the levels now, and what the chain recorded.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct LevelChanged {
    pub levels: LevelsAnswer,
    pub recorded: String,
}

/// One window as kept (Unix seconds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: i64,
    pub level: u8,
    pub account: Option<String>,
    pub by: String,
    pub started_at: u64,
    pub ends_at: u64,
    pub ended_at: Option<u64>,
    pub ended_by: Option<String>,
}

impl Kept {
    /// Whether it is on at `now`.
    pub fn open(&self, now: u64) -> bool {
        self.ended_at.is_none() && self.ends_at > now
    }
}
