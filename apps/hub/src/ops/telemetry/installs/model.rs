//! What Cloud Admin › Installation › Installs reads (`ops_installs_get`): the installs that sent
//! this hub their daily report over a range, counted, by build, channel, platform and edition,
//! over time, and one row an install. Only what the reports say: counts, codes, the build and
//! platform, and each install's random id (its first 8 hex digits shown). Never a name, an
//! address, an account or anything typed.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The ranges offered, in days.
pub const RANGES: [i64; 3] = [7, 30, 90];
/// The most installs listed.
pub const MOST_ROWS: usize = 500;
/// The most items in a share list (the rest are summed as `other`).
pub const MOST_ITEMS: usize = 12;

/// `GET /api/v1/ops/installs?days=`: 7, 30 or 90 days (default 30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InstallsQuery {
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub days: Option<i64>,
}

/// The installs that reported over the range. `receiving` is false on a hub that takes no
/// reports (`telemetry.receive` off): then nothing else is filled.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InstallsAnswer {
    pub receiving: bool,
    pub days: u32,
    /// Installs that reported in the range.
    pub installs: u32,
    /// Installs that reported in the last day, 7 days and 30 days.
    pub active_day: u32,
    pub active_week: u32,
    pub active_month: u32,
    /// Installs whose first report in the range came in their first two days: new installs.
    pub new: u32,
    /// Machines and boards across the installs, each install's latest report.
    pub machines: u32,
    pub boards: u32,
    /// Each day of the range, oldest first.
    pub daily: Vec<InstallsDay>,
    /// The installs by their latest build, channel, platform (`linux-x86_64`) and edition.
    pub builds: Vec<InstallsShare>,
    pub channels: Vec<InstallsShare>,
    pub platforms: Vec<InstallsShare>,
    pub editions: Vec<InstallsShare>,
    /// Calls by tool over the range, every install's summed, most first.
    pub tools: Vec<InstallsTool>,
    /// Refusals and failures by code over the range, most first.
    pub errors: Vec<InstallsShare>,
    /// One row an install, the latest report first; at most [`MOST_ROWS`].
    pub rows: Vec<InstallRow>,
}

/// One day: how many installs reported, and by channel, platform and build.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InstallsDay {
    /// `YYYY-MM-DD` (UTC).
    pub day: String,
    pub installs: u32,
    pub channels: Vec<InstallsShare>,
    pub platforms: Vec<InstallsShare>,
    pub builds: Vec<InstallsShare>,
}

/// How many of something, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InstallsShare {
    pub item: String,
    pub count: u32,
}

/// A tool's calls over the range, and how many were refused or failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InstallsTool {
    pub tool: String,
    pub calls: u32,
    pub failed: u32,
}

/// One install as its reports in the range say it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InstallRow {
    /// The first 8 hex digits of its random id.
    pub install: String,
    /// The first and the latest day it reported in the range, and on how many days.
    pub first_day: String,
    pub last_day: String,
    pub reported_days: u32,
    /// From its latest report.
    pub build: String,
    pub channel: String,
    pub edition: String,
    pub platform: String,
    /// How long it has run, in buckets (`8-30`).
    pub age_days: String,
    pub machines: u32,
    pub boards: u32,
    /// Accounts that called that day, and the day's calls and errors.
    pub accounts: u32,
    pub calls: u32,
    pub errors: u32,
}
