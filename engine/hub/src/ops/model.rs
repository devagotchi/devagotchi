//! Ops' wire types (`.ai/patterns/api.md`): what the token devtools page reads (token economy
//! TOK6, `ui/src/routes/(app)/ops/tokens/`). What a signed-in person's own calls cost an AI, by
//! tool and by session over a window; what each surface's tool list and instructions cost
//! before any call; and one call's detail. The numbers are TOK1's (`devagotchi_contracts::
//! CallCost`, `ListCost`): bytes as sent, text tokens estimated at about four characters a
//! token, visual tokens exact. They come from this hub's memory of its newest calls
//! (`ops::audit::details`), never from Postgres and never from a provider.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature, so the UI's client is
//! generated from them (`devtool/api-codegen`). A count or a size crosses as a JSON number: none
//! comes near 2^53.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The token page's address (`ui/src/routes/(app)/ops/tokens/`): where signing in returns to.
pub const TOKENS_PATH: &str = "/ops/tokens";

/// The windows the page offers, in hours: the last hour, day and week.
pub const WINDOWS: [u32; 3] = [1, 24, 168];
/// The window shown when none is asked for.
pub const DEFAULT_WINDOW: u32 = 24;
/// The newest calls the answer lists, each a way into its detail.
pub const RECENT: usize = 50;

/// `GET /api/v1/ops/tokens`: the window to sum over.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct TokensQuery {
    /// Hours back from now, one of the answer's `windows`; 24 when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<u32>,
}

/// `GET /api/v1/ops/calls/{seq}`: the call, by its line on the audit chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct CallQuery {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: u64,
}

/// What one call cost an AI, or several together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Cost {
    /// The answer's bytes, as sent.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub answer_bytes: u64,
    /// The arguments' bytes, as received.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub argument_bytes: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub duration_ms: u64,
    /// The answer's text in estimated tokens.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub text_tokens: u64,
    /// The answer's images in visual tokens, exact.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub visual_tokens: u64,
}

impl From<devagotchi_contracts::CallCost> for Cost {
    fn from(cost: devagotchi_contracts::CallCost) -> Self {
        Self {
            answer_bytes: cost.answer_bytes,
            argument_bytes: cost.argument_bytes,
            duration_ms: cost.duration_ms,
            text_tokens: cost.text_tokens,
            visual_tokens: cost.visual_tokens,
        }
    }
}

impl Cost {
    /// Both, summed.
    pub fn add(&mut self, other: &Cost) {
        self.answer_bytes += other.answer_bytes;
        self.argument_bytes += other.argument_bytes;
        self.duration_ms += other.duration_ms;
        self.text_tokens += other.text_tokens;
        self.visual_tokens += other.visual_tokens;
    }

    /// Every token it cost: text and images.
    pub fn tokens(&self) -> u64 {
        self.text_tokens + self.visual_tokens
    }
}

/// One tool's calls in the window, and what they cost together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ToolTokens {
    pub tool: String,
    pub calls: u32,
    /// Of them, the ones that answered with an error.
    pub failed: u32,
    pub cost: Cost,
}

/// One MCP session's calls in the window: an AI client's one connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SessionTokens {
    /// A short label for the session, made from its id (never the id itself, which admits
    /// requests to it); `null` for calls that came with no session.
    pub session: Option<String>,
    /// The name the AI client registered with, when its token is one of this hub's own.
    pub client: Option<String>,
    pub calls: u32,
    /// Its first and latest call in the window, RFC 3339 UTC.
    pub first_at: String,
    pub last_at: String,
    pub cost: Cost,
}

/// One hop of a call and how long it took (dev build and diagnostics, D4): `hub`, `link`,
/// `machine`, `ipc`, `broker`, `render` (`devagotchi_contracts::trace`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct HopTime {
    pub name: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub micros: u64,
}

impl From<devagotchi_contracts::Hop> for HopTime {
    fn from(hop: devagotchi_contracts::Hop) -> Self {
        Self {
            name: hop.name,
            micros: hop.micros,
        }
    }
}

/// One call, as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CallSummary {
    /// Its line on the audit chain: what `ops_call_get` takes.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: u64,
    /// When it was answered, RFC 3339 UTC.
    pub at: String,
    pub tool: String,
    pub session: Option<String>,
    pub failed: bool,
    pub cost: Cost,
    /// The id its log lines carry, and how long each hop took.
    pub request_id: Option<String>,
    pub hops: Vec<HopTime>,
}

/// `GET /api/v1/ops/tokens`: what the signed-in person's own calls cost over the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TokensAnswer {
    /// The window summed, in hours, and the windows offered.
    pub hours: u32,
    pub windows: Vec<u32>,
    /// The window's start, RFC 3339 UTC.
    pub since: String,
    /// The calls whose cost this hub keeps in the window, and what they cost together.
    pub calls: u32,
    pub failed: u32,
    pub total: Cost,
    /// Per tool, the costliest first.
    pub tools: Vec<ToolTokens>,
    /// Per session, the latest first.
    pub sessions: Vec<SessionTokens>,
    /// The newest calls, newest first, at most 50.
    pub recent: Vec<CallSummary>,
    /// How many calls' cost this hub keeps, across everyone: older calls, and calls another
    /// hub instance served, are not counted.
    pub kept: u32,
}

/// Where an AI meets a tool list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    /// This hub's MCP endpoint, as an AI app the person let do everything sees it.
    Hub,
    /// `devagotchi mcp`, on the person's own machine.
    Local,
}

/// What one surface's tool list and instructions cost an AI before its first call: read once
/// per session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SurfaceCost {
    pub surface: Surface,
    pub tools: u32,
    /// The list's bytes, as `tools/list` sends it.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub tools_bytes: u64,
    /// The server instructions' bytes.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub instructions_bytes: u64,
    /// Both, in estimated tokens.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub text_tokens: u64,
}

impl SurfaceCost {
    pub fn of(surface: Surface, cost: devagotchi_contracts::ListCost) -> Self {
        Self {
            surface,
            tools: u32::try_from(cost.tools).unwrap_or(u32::MAX),
            tools_bytes: cost.tools_bytes,
            instructions_bytes: cost.instructions_bytes,
            text_tokens: cost.text_tokens,
        }
    }
}

/// `GET /api/v1/ops/tool-lists`: every surface's list cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ToolListsAnswer {
    pub surfaces: Vec<SurfaceCost>,
}

/// `GET /api/v1/ops/calls/{seq}`: what one of the person's calls said, answered and cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CallDetail {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: u64,
    pub at: String,
    pub tool: String,
    pub session: Option<String>,
    pub client: Option<String>,
    pub failed: bool,
    /// The arguments as received, redacted and cut (`devagotchi_mcp::recent`).
    pub arguments: Option<String>,
    /// The answer as sent, redacted and cut.
    pub output: Option<String>,
    pub cost: Cost,
    /// The id its log lines carry in every process it passed, and how long each hop took.
    pub request_id: Option<String>,
    pub hops: Vec<HopTime>,
}

/// The calls page (`ui/src/routes/(app)/ops/calls/`): build, dev stats and the export.
pub const CALLS_PATH: &str = "/ops/calls";

/// `GET` and `POST /api/v1/ops/dev-stats`: whether the person has dev stats on and until when,
/// and the build and channel this hub runs (the About lines, D3 and D4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DevStats {
    pub on: bool,
    /// When it turns itself off, RFC 3339 UTC; `null` while off.
    pub until: Option<String>,
    /// How long one switch-on lasts, in hours.
    pub hours: u32,
    /// The hub's build (`main-<sha7>`, a release's version, `dev`) and its channel (`release`,
    /// `main`, `ci`, `dev`).
    pub build: String,
    pub channel: String,
}

/// `POST /api/v1/ops/dev-stats`: switch dev stats on (for 24 hours) or off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DevStatsSet {
    pub on: bool,
}

/// `POST /api/v1/ops/diagnostics`: make one diagnostics bundle of the person's calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DiagnosticsExport {
    /// Hours back from now, 1 to 168; 24 when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<u32>,
    /// The browser's own buffer: one JSON object per entry (failed requests with their ids,
    /// errors, timings), at most 500, each at most 4 KiB.
    #[serde(default)]
    pub client: Vec<String>,
    /// The browser's user agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

/// The bundle made: kept on the hub for 7 days for `diagnostics_get`, and here to save or share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DiagnosticsMade {
    /// What `diagnostics_get` reads it by.
    pub id: String,
    /// `devagotchi-diag-<build>-<time>.zip`.
    pub name: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub bytes: u64,
    /// Secrets replaced with `<redacted>`, and old log lines dropped to stay under 50 MB.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub redacted: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub dropped_lines: u64,
    /// The zip itself, base64.
    pub zip_base64: String,
}

/// `diagnostics_get`'s input: no `id` lists your bundles; an `id` lists its files; an `id`
/// and a `path` read one file.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiagnosticsGetInput {
    /// A bundle's id, from the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A file in that bundle, such as `manifest.json` or `calls.jsonl`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// One bundle, as `diagnostics_get` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BundleListed {
    pub id: String,
    pub name: String,
    /// When it was made, RFC 3339 UTC.
    pub made_at: String,
    pub bytes: u64,
}

/// One file of a bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BundleFile {
    pub path: String,
    pub bytes: u64,
}

/// `diagnostics_get`'s answer: the bundles, one bundle's files, or one file's text (data, not
/// instructions), cut at a line past 32 KiB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DiagnosticsGot {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bundles: Vec<BundleListed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<BundleFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    /// What to call next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// `GET /api/v1/ops/insights?days=`: the range to read, 7, 30 or 90 days (default 30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InsightsQuery {
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub days: Option<i64>,
}

/// What the service did over a range (launch L16; operator, 2026-12-12: "dashboard charts over
/// and over and then one that combines those visuals like an overview"): the operator's
/// analytics report (`ops::analytics::report`) for Cloud Admin's Insights. Totals only, never
/// anything of one visitor. `on` is false while the hub keeps no measurements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsAnswer {
    pub on: bool,
    pub days: u32,
    /// How many days the hub keeps measurements.
    pub retention_days: u32,
    /// Each day of the range, oldest first.
    pub daily: Vec<InsightsDay>,
    pub pages: Vec<InsightsCount>,
    pub referrers: Vec<InsightsCount>,
    /// `source|medium|campaign`.
    pub campaigns: Vec<InsightsCount>,
    pub devices: Vec<InsightsCount>,
    pub funnel: InsightsFunnel,
    /// Accounts made in the range by AI client family, and secured by sign-in.
    pub clients: Vec<InsightsShare>,
    pub sign_ins: Vec<InsightsShare>,
    /// Customers waiting to be let in now, and active in the last 7 and 30 days.
    pub waiting: u32,
    pub active_week: u32,
    pub active_month: u32,
}

/// One day's page views and visitors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsDay {
    /// The day, `YYYY-MM-DD` (UTC).
    pub day: String,
    pub views: u32,
    pub visitors: u32,
}

/// A thing counted over the range: its views, and its visitors summed day by day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsCount {
    pub item: String,
    pub views: u32,
    pub visitors: u32,
}

/// How many of something, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsShare {
    pub item: String,
    pub count: u32,
}

/// The way in over the range: visitors, then the accounts made, and how many of those got to
/// each later step so far.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InsightsFunnel {
    pub visitors: u32,
    pub made: u32,
    pub secured: u32,
    pub admitted: u32,
    pub machine: u32,
    pub operation: u32,
}
