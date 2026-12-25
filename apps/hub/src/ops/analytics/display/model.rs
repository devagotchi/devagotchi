//! Activity's wire types (`ops_insights_get`, Cloud Admin › Activity): the service's measurements
//! over a range as the display rules leave them (`service`, ADR 0027 point 5). Registered for the
//! UI's generated client with ops' typed API (`devtool/api-codegen`, the `ops` domain), under the
//! crate's `typescript` feature.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `GET /api/v1/ops/insights?days=`: the range to read, 7, 30 or 90 days (default 30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InsightsQuery {
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub days: Option<i64>,
}

/// A count as Activity shows it (ADR 0027 point 5): the number, or why it is withheld. The
/// engine decides (`display::service`), so a number withheld never leaves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(untagged)]
pub enum Count {
    Shown(#[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))] u64),
    Withheld(Withheld),
}

/// Why a count is not shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Withheld {
    /// It counts a group of fewer than the smallest shown (`InsightsAnswer::smallest`).
    Fewer,
    /// Shown, it would let a group of fewer than that be worked out from a total.
    Inferable,
}

/// What the service did over a range (launch L16, POA&M 110; operator, 2026-12-12: "dashboard
/// charts over and over and then one that combines those visuals like an overview"), for Cloud
/// Admin › Activity: who came, who joined and how far, and what the spaces used. Totals only,
/// held to the display rules (ADR 0027 point 5): a group of fewer than `smallest` is never
/// shown, nor a count that would let one be worked out. Each space's own figures only for staff
/// who may read customers. `on` is false while the hub keeps no measurements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsAnswer {
    pub on: bool,
    pub days: u32,
    /// The ranges offered, in days.
    pub ranges: Vec<u32>,
    /// The range's first day, `YYYY-MM-DD` (UTC).
    pub since: String,
    /// How many days raw visits are kept; the daily totals are kept.
    pub retention_days: u32,
    /// The smallest group shown (5).
    pub smallest: u32,
    pub visits: InsightsVisits,
    pub sign_ups: InsightsSignUps,
    pub usage: InsightsUsage,
}

/// The public pages' visits over the range. A visitor is counted once a day (their id is made
/// anew each day), so `visitors` is visitors summed day by day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsVisits {
    pub visitors: Count,
    pub views: Count,
    /// Each day of the range, oldest first.
    pub daily: Vec<InsightsDay>,
    /// The most visited first, those withheld after; at most 10.
    pub pages: Vec<InsightsCount>,
    pub referrers: Vec<InsightsCount>,
    /// `source|medium|campaign`.
    pub campaigns: Vec<InsightsCount>,
    pub devices: Vec<InsightsCount>,
}

/// One day's page views and visitors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsDay {
    /// The day, `YYYY-MM-DD` (UTC).
    pub day: String,
    pub views: Count,
    pub visitors: Count,
}

/// A thing counted over the range: its views, and its visitors summed day by day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsCount {
    pub item: String,
    pub views: Count,
    pub visitors: Count,
}

/// A sign-up milestone (`ops::analytics::funnel`): each space's once, never the home tenant's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Milestone {
    /// An account was made.
    Made,
    /// It was secured: a passkey, or a sign-in linked.
    Secured,
    /// It joined the waiting list.
    Waiting,
    /// It was let in.
    Admitted,
    /// Its first machine enrolled.
    Machine,
    /// Its first command ran.
    Operation,
    /// Its first board was made.
    Board,
}

/// How many of the accounts made in the range reached a milestone so far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsStep {
    pub step: Milestone,
    pub count: Count,
}

/// How many of something, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsShare {
    pub item: String,
    pub count: Count,
}

/// The accounts made on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsMade {
    /// The day, `YYYY-MM-DD` (UTC).
    pub day: String,
    pub count: Count,
}

/// Who joined over the range and how far they got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsSignUps {
    /// Made, then how many of those reached each later milestone, in that order.
    pub steps: Vec<InsightsStep>,
    /// The accounts made each day of the range, oldest first.
    pub daily: Vec<InsightsMade>,
    /// The accounts made, by the AI app's family that made them.
    pub clients: Vec<InsightsShare>,
    /// The accounts secured, by the sign-in that secured them.
    pub sign_ins: Vec<InsightsShare>,
    /// Spaces waiting to be let in now.
    pub waiting: Count,
    /// Spaces that ran a command in the last 7 and the last 30 days.
    pub active_week: Count,
    pub active_month: Count,
}

/// What the spaces' AI apps called over some part of the range: how many spaces called, their
/// calls, how many failed or were refused, and the time the calls took.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsCalls {
    pub tenants: Count,
    pub calls: Count,
    pub failures: Count,
    /// Milliseconds, summed.
    pub ms: Count,
}

/// One day's calls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsUsageDay {
    /// The day, `YYYY-MM-DD` (UTC).
    pub day: String,
    pub calls: InsightsCalls,
}

/// The calls of the spaces on one plan, or of one tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsUsageRow {
    /// The plan's id (empty: no plan on file), or the tool's name.
    pub item: String,
    pub calls: InsightsCalls,
}

/// One space's own calls over the range: its id and plan, never a name or an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsTenant {
    pub tenant: String,
    pub plan: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub calls: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub failures: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub ms: u64,
    /// Its most called tools, at most three, the most first.
    pub top_tools: Vec<String>,
    /// The last day it called anything in the range, `YYYY-MM-DD`.
    pub last_day: Option<String>,
}

/// What the spaces used over the range (`analytics_usage`, a day and a tool at a time).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsUsage {
    /// Whether this hub counts usage at all (a hosted hub with measurements on).
    pub metered: bool,
    pub total: InsightsCalls,
    /// Each day of the range, oldest first.
    pub daily: Vec<InsightsUsageDay>,
    /// By the plan each space is on, the most calls first.
    pub plans: Vec<InsightsUsageRow>,
    /// By tool, the most calls first; at most 20.
    pub tools: Vec<InsightsUsageRow>,
    /// Each space let in, the most calls first: only for staff who may read customers
    /// (`customers:read`); none for anyone else.
    pub tenants: Option<Vec<InsightsTenant>>,
}
