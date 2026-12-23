//! What the hub keeps of its own measurements, and what Cloud Admin › Service › Health reads of
//! them (`observe_health_get`): one row a minute (or an hour) a metric and a set of attributes, and
//! the arithmetic on them (histograms added, a quantile read from their buckets, how many fell
//! under a threshold). No IO here.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The ranges offered, in hours: the last hour, day and week.
pub const RANGES: [u32; 3] = [1, 24, 168];
/// How long minute rows and hour rows are kept, in seconds.
pub const MINUTES_KEPT: i64 = 2 * 86_400;
pub const HOURS_KEPT: i64 = 35 * 86_400;
/// How long after an hour ends it is rolled up: its last minute is written by then.
pub const SETTLE: i64 = 120;
/// The most routes, tools, tables and hosts an answer lists.
pub const MOST_ROWS: usize = 40;

/// What a row measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A histogram: its count, sum and bucket counts over its bounds.
    Histogram,
    /// A counter: its increase over the row's time.
    Sum,
    /// A level (a gauge, a pool's count): its value then.
    Level,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Histogram => "histogram",
            Kind::Sum => "sum",
            Kind::Level => "level",
        }
    }

    pub fn parse(text: &str) -> Option<Kind> {
        match text {
            "histogram" => Some(Kind::Histogram),
            "sum" => Some(Kind::Sum),
            "level" => Some(Kind::Level),
            _ => None,
        }
    }
}

/// One metric's measurements for one set of attributes over a minute or an hour.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The minute's (or hour's) start, Unix seconds.
    pub at: i64,
    pub metric: String,
    /// The attributes, as JSON with its keys in order ([`series`]).
    pub series: String,
    pub kind: Kind,
    pub count: u64,
    pub sum: f64,
    pub bounds: Vec<f64>,
    pub buckets: Vec<u64>,
    /// A counter's increase, or a level's value (the last, in an hour row). A level's `sum` and
    /// `count` are its values over the row's minutes and how many, so `sum / count` is its mean.
    pub value: f64,
}

impl Row {
    /// Another row of the same metric and series added to this one: a histogram's counts, sum
    /// and buckets (when its bounds are the same), a counter's increase.
    pub fn add(&mut self, other: &Row) {
        self.count += other.count;
        self.sum += other.sum;
        self.value += other.value;
        if self.bounds == other.bounds && self.buckets.len() == other.buckets.len() {
            for (mine, theirs) in self.buckets.iter_mut().zip(&other.buckets) {
                *mine += theirs;
            }
        } else if self.buckets.is_empty() {
            self.bounds.clone_from(&other.bounds);
            self.buckets.clone_from(&other.buckets);
        }
    }

    /// Its attributes, by name.
    pub fn attributes(&self) -> BTreeMap<String, String> {
        serde_json::from_str(&self.series).unwrap_or_default()
    }
}

/// Attributes as a row's series: JSON with its keys in order, so one set is always one text.
pub fn series(attributes: &BTreeMap<String, String>) -> String {
    serde_json::to_string(attributes).unwrap_or_else(|_| "{}".into())
}

/// Numbers as a row keeps them: `1,2,3`.
pub fn encode<T: std::fmt::Display>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// Numbers from a row; a word that is no number is left out.
pub fn decode<T: std::str::FromStr>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect()
}

/// The `q` quantile (0 to 1) of a histogram, in its unit, read as Prometheus's
/// `histogram_quantile` does: linearly within the bucket it falls in; the last bucket (over the
/// highest bound) answers that bound. None for an empty histogram.
pub fn quantile(bounds: &[f64], buckets: &[u64], q: f64) -> Option<f64> {
    let total: u64 = buckets.iter().sum();
    if total == 0 {
        return None;
    }
    let rank = q.clamp(0.0, 1.0) * total as f64;
    let mut seen = 0u64;
    for (index, count) in buckets.iter().enumerate() {
        let before = seen;
        seen += count;
        if (seen as f64) >= rank && *count > 0 {
            let lower = if index == 0 { 0.0 } else { bounds[index - 1] };
            let Some(upper) = bounds.get(index).copied() else {
                return bounds.last().copied();
            };
            let within = (rank - before as f64) / *count as f64;
            return Some(lower + (upper - lower) * within.clamp(0.0, 1.0));
        }
    }
    bounds.last().copied()
}

/// How many of a histogram's measurements were at most `threshold`, which must be one of its
/// bounds (the objectives' thresholds are: `observe::model::SECONDS`); None when it is not.
pub fn under(bounds: &[f64], buckets: &[u64], threshold: f64) -> Option<u64> {
    let at = bounds
        .iter()
        .position(|bound| (bound - threshold).abs() < 1e-9)?;
    Some(buckets.iter().take(at + 1).sum())
}

/// Unix seconds as RFC 3339 UTC, as every answer here says a time.
pub fn rfc3339(secs: u64) -> String {
    devagotchi_contracts::utc_rfc3339(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
}

/// Seconds as milliseconds, to a tenth.
pub fn ms(seconds: Option<f64>) -> Option<f64> {
    seconds.map(|seconds| (seconds * 10_000.0).round() / 10.0)
}

/// `GET /api/v1/observe/health?hours=`: 1, 24 or 168 (default 24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct HealthQuery {
    pub hours: Option<u32>,
}

/// The service's health over the range, from the hub's own measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct HealthAnswer {
    pub hours: u32,
    /// How long each point of a timeline covers.
    pub step_seconds: u32,
    /// The first minute measured in the range (RFC 3339), none before anything was.
    pub since: Option<String>,
    pub now: String,
    /// Every HTTP request the hub answered in the range.
    pub requests: Traffic,
    /// The range, step by step, oldest first.
    pub timeline: Vec<HealthPoint>,
    /// Each route template and method, the most requests first.
    pub routes: Vec<RouteHealth>,
    /// Each MCP tool, the most calls first.
    pub tools: Vec<ToolHealth>,
    /// The service's objectives over their own window (28 days).
    pub objectives: Vec<Objective>,
    pub database: DatabaseHealth,
    /// Each outside provider's API, by its host, the most calls first.
    pub outside: Vec<OutsideHealth>,
    pub process: ProcessHealth,
    pub build: String,
    pub channel: String,
    /// What this process could not keep since it started because the store was slow or away:
    /// minutes of measurements, errors and traces.
    pub dropped: Dropped,
}

/// What was dropped, by kind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Dropped {
    pub minutes: u32,
    pub errors: u32,
    pub traces: u32,
}

/// Requests: how many, how many failed (5xx) or were refused (4xx), and how long they took.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Traffic {
    pub requests: u32,
    pub per_minute: f64,
    pub errors: u32,
    pub refused: u32,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub p99_ms: Option<f64>,
}

/// One step of the range.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct HealthPoint {
    /// The step's start (RFC 3339).
    pub at: String,
    pub requests: u32,
    pub errors: u32,
    pub refused: u32,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub tool_calls: u32,
    pub tool_errors: u32,
}

/// One route template and method.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RouteHealth {
    /// The template the router matched (`/api/v1/ops/installs`), or `none` for a path no route
    /// matched.
    pub route: String,
    pub method: String,
    pub traffic: Traffic,
}

/// One MCP tool: answered by the hub itself or through a machine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ToolHealth {
    pub tool: String,
    /// `hub` or `machine`.
    pub via: String,
    pub calls: u32,
    pub errors: u32,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub p99_ms: Option<f64>,
}

/// Whether an objective is kept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveState {
    /// Kept, with more than a quarter of its budget left.
    Met,
    /// Kept so far, with a quarter or less of its budget left.
    AtRisk,
    /// Its budget is spent.
    Missed,
    /// Too few calls in the window to say.
    #[default]
    TooFew,
    /// Not measured yet (the note says what it waits on).
    NotMeasured,
}

/// One service level objective (measurement.md): what share of an operation is to be good over
/// its window, how much was, and how much of its error budget is left.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Objective {
    pub id: String,
    /// What it is about, in plain words.
    pub name: String,
    /// What good is, in plain words (`under 300 ms`, `answered`).
    pub good_is: String,
    /// The share to be good (0.99).
    pub target: f64,
    pub days: u32,
    pub good: u32,
    pub total: u32,
    /// The share that was good.
    pub achieved: Option<f64>,
    /// The share of the error budget left (1 untouched, 0 spent, below 0 overspent).
    pub budget_left: Option<f64>,
    /// How fast the budget was spent over the last hour: 1 spends it exactly over the window.
    pub burn_hour: Option<f64>,
    pub state: ObjectiveState,
    pub note: String,
}

/// The store: its queries, the pool and the transactions run again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DatabaseHealth {
    pub queries: u32,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub p99_ms: Option<f64>,
    /// Each table and operation, the most time first.
    pub tables: Vec<TableHealth>,
    /// The pool's connections in use and idle, at the latest minute.
    pub pool_used: Option<f64>,
    pub pool_idle: Option<f64>,
    /// How long a caller waited for a connection.
    pub wait_p95_ms: Option<f64>,
    pub retried: u32,
    pub gave_up: u32,
}

/// One table and operation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TableHealth {
    /// The table, or `none` for a statement that names none (`BEGIN`).
    pub table: String,
    pub operation: String,
    pub queries: u32,
    pub p95_ms: Option<f64>,
    pub total_ms: f64,
}

/// One outside provider's API.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct OutsideHealth {
    pub host: String,
    pub calls: u32,
    /// Answered 4xx or 5xx, or never reached.
    pub errors: u32,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
}

/// The hub's processes: at the latest minute, every process's added up, and over the range.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ProcessHealth {
    /// Processes that measured in the last few minutes.
    pub processes: u32,
    /// Whether memory, CPU and open files are read where the hub runs (on Linux).
    pub platform: bool,
    pub memory_bytes: Option<f64>,
    /// CPU over the last five minutes, as a share of one core (100 is one core busy).
    pub cpu_percent: Option<f64>,
    pub open_files: Option<f64>,
    pub threads: Option<f64>,
    pub tasks: Option<f64>,
    /// Memory and CPU, step by step.
    pub memory: Vec<LevelPoint>,
    pub cpu: Vec<LevelPoint>,
}

/// A level at a step.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct LevelPoint {
    pub at: String,
    pub value: Option<f64>,
}
