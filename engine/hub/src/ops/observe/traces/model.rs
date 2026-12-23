//! A request's trace as the hub keeps it and Cloud Admin › Service › A request reads it
//! (`observe_request_get`): its spans (the request, its MCP tool call, each query, each outside
//! call, a machine's hops) on one time line from the request's start, and its log lines in order,
//! scrubbed as the log is. No IO here.

use std::time::Instant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How long a trace is kept, in seconds, and the most kept.
pub const KEPT_FOR: u64 = 72 * 3600;
pub const MOST_KEPT: u64 = 20_000;
/// The most spans and log lines one trace keeps; past them, counted as dropped.
pub const MOST_SPANS: usize = 400;
pub const MOST_LINES: usize = 400;
/// A request this slow is kept whatever the sample, in seconds.
pub const SLOW: f64 = 1.0;
/// The span every request is, at the root of its trace (`observe::http::requests`).
pub const ROOT: &str = "http.request";
/// The span fields a trace keeps, by name: bounded words and numbers, never an argument.
pub const FIELDS: &[&str] = &[
    "http.request.method",
    "http.route",
    "http.response.status_code",
    "error.code",
    "tool",
    "outcome",
];

/// What a span is, for the waterfall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum SpanKind {
    /// The HTTP request itself.
    Request,
    /// An MCP tool call.
    Tool,
    /// A statement the store ran.
    Query,
    /// A call to an outside provider's API.
    Outside,
    /// A hop a machine's call took (link, machine, ipc, broker, render), timed as a whole.
    Hop,
    /// Any other span of the hub's.
    Span,
}

/// A word and its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Field {
    pub name: String,
    pub value: String,
}

/// One span, from the request's start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SpanView {
    pub name: String,
    pub kind: SpanKind,
    pub start_ms: f64,
    pub duration_ms: f64,
    /// How deep under the request (0 is the request).
    pub depth: u32,
    pub fields: Vec<Field>,
    /// A hop timed as a whole by the process it ran in: where it starts within its parent is not
    /// recorded, so it is drawn centred in the hop around it.
    pub whole: bool,
}

/// One log line, from the request's start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct LineView {
    pub at_ms: f64,
    pub level: String,
    pub target: String,
    pub message: String,
    pub fields: Vec<Field>,
}

/// `GET /api/v1/observe/requests/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RequestQuery {
    pub id: String,
}

/// Why a trace was kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum KeptBecause {
    /// It was refused or failed.
    Error,
    /// It took a second or more.
    Slow,
    /// It fell in the sample.
    Sampled,
    /// Its account was at level 2.
    Advanced,
    /// The hub was at level 3.
    Debug,
}

impl KeptBecause {
    pub fn as_str(self) -> &'static str {
        match self {
            KeptBecause::Error => "error",
            KeptBecause::Slow => "slow",
            KeptBecause::Sampled => "sampled",
            KeptBecause::Advanced => "advanced",
            KeptBecause::Debug => "debug",
        }
    }

    pub fn parse(text: &str) -> KeptBecause {
        match text {
            "error" => KeptBecause::Error,
            "slow" => KeptBecause::Slow,
            "advanced" => KeptBecause::Advanced,
            "debug" => KeptBecause::Debug,
            _ => KeptBecause::Sampled,
        }
    }
}

/// One request's trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RequestAnswer {
    pub request_id: String,
    pub at: String,
    pub duration_ms: f64,
    pub method: String,
    /// The route template, none for a path no route matched.
    pub route: Option<String>,
    pub status: u16,
    pub kept: KeptBecause,
    /// The account it served, when the reader may open that account's requests (its id only).
    pub account: Option<String>,
    /// Spans in the order they started.
    pub spans: Vec<SpanView>,
    /// Log lines in the order they were logged.
    pub lines: Vec<LineView>,
    /// Spans and lines past the most a trace keeps.
    pub dropped: u32,
    /// How long traces are kept.
    pub kept_hours: u32,
}

/// One span or line as it is collected (microseconds from the request's start).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpanRecord {
    pub name: String,
    pub kind: SpanKind,
    pub start_us: u64,
    pub duration_us: u64,
    pub depth: u32,
    pub fields: Vec<(String, String)>,
    #[serde(default)]
    pub whole: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineRecord {
    pub at_us: u64,
    pub level: String,
    pub target: String,
    pub message: String,
    pub fields: Vec<(String, String)>,
}

/// A request's trace while it runs: kept in its root span.
#[derive(Debug)]
pub struct Draft {
    pub started: Instant,
    pub at_ms: u64,
    pub request_id: Option<String>,
    pub method: String,
    pub route: Option<String>,
    pub status: u16,
    pub code: Option<String>,
    pub account: Option<String>,
    pub tenant: Option<String>,
    /// Its account was at level 2 once it was known.
    pub advanced: bool,
    /// An MCP call in it answered with an error.
    pub failed: bool,
    /// Its answer streams (server-sent events): never kept for being slow.
    pub streams: bool,
    pub spans: Vec<SpanRecord>,
    pub lines: Vec<LineRecord>,
    pub dropped: u32,
}

impl Draft {
    pub fn new(at_ms: u64) -> Self {
        Self {
            started: Instant::now(),
            at_ms,
            request_id: None,
            method: String::new(),
            route: None,
            status: 0,
            code: None,
            account: None,
            tenant: None,
            advanced: false,
            failed: false,
            streams: false,
            spans: Vec::new(),
            lines: Vec::new(),
            dropped: 0,
        }
    }

    /// Microseconds from the request's start to `at`.
    pub fn offset(&self, at: Instant) -> u64 {
        u64::try_from(at.saturating_duration_since(self.started).as_micros()).unwrap_or(u64::MAX)
    }

    pub fn span(&mut self, span: SpanRecord) {
        if self.spans.len() < MOST_SPANS {
            self.spans.push(span);
        } else {
            self.dropped += 1;
        }
    }

    pub fn line(&mut self, line: LineRecord) {
        if self.lines.len() < MOST_LINES {
            self.lines.push(line);
        } else {
            self.dropped += 1;
        }
    }
}

/// A finished trace, as it is written.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub request_id: String,
    pub at_ms: u64,
    pub duration_us: u64,
    pub method: String,
    pub route: Option<String>,
    pub status: u16,
    pub account: Option<String>,
    pub tenant: Option<String>,
    pub kept: KeptBecause,
    pub spans: Vec<SpanRecord>,
    pub lines: Vec<LineRecord>,
    pub dropped: u32,
}

/// Why a finished request is kept, if it is: the hub at level 3, its account at level 2, an
/// error, slow, or the sample (by its id, so every process decides the same for it). A request
/// no route matched (the app's files) and the health probe are kept only for an error or a level.
pub fn keep(
    draft: &Draft,
    duration: f64,
    debug: bool,
    sample: f64,
    id: &str,
) -> Option<KeptBecause> {
    let quiet = draft
        .route
        .as_deref()
        .is_none_or(|route| route == "/healthz");
    let refused = draft.status >= 400
        && draft
            .code
            .as_deref()
            .is_some_and(|code| code != "not_found")
        && !(quiet && draft.status == 404);
    if debug {
        Some(KeptBecause::Debug)
    } else if draft.advanced {
        Some(KeptBecause::Advanced)
    } else if draft.status >= 500 || refused || draft.failed {
        Some(KeptBecause::Error)
    } else if quiet {
        None
    } else if duration >= SLOW && !draft.streams {
        Some(KeptBecause::Slow)
    } else if sampled(id, sample) {
        Some(KeptBecause::Sampled)
    } else {
        None
    }
}

/// Whether `id` falls in a sample of `share` (0 to 1): from its own hash, the same everywhere.
pub fn sampled(id: &str, share: f64) -> bool {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in id.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    (hash % 10_000) < (share.clamp(0.0, 1.0) * 10_000.0) as u64
}
