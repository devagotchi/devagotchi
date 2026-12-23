//! Errors and refusals as the hub keeps them and Cloud Admin › Service › Errors reads them
//! (`observe_errors_get`): each with its code, where (a route template or an MCP tool), its status,
//! when, and the request id that finds its trace. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The ranges offered, in hours.
pub const RANGES: [u32; 3] = [1, 24, 168];
/// How long an error is kept, in milliseconds, and the most kept.
pub const KEPT_FOR_MS: u64 = 14 * 86_400 * 1000;
pub const MOST_KEPT: u64 = 200_000;
/// The newest errors an answer lists, and the codes its timeline draws (the rest are `other`).
pub const MOST_ROWS: u64 = 200;
pub const MOST_SERIES: usize = 5;
/// What the timeline calls the codes past [`MOST_SERIES`].
pub const OTHER: &str = "other";

/// One error as it is recorded, where it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorRecord {
    pub at_ms: u64,
    pub request_id: String,
    /// `http` or `mcp`.
    pub surface: &'static str,
    /// The route template, or the MCP tool; `none` for a path no route matched.
    pub place: String,
    pub code: String,
    pub domain: String,
    pub status: u16,
    pub account: Option<String>,
    pub tenant: Option<String>,
}

/// `GET /api/v1/observe/errors?hours=&request=`: 1, 24 or 168 hours (default 24), or the errors of
/// one request id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ErrorsQuery {
    pub hours: Option<u32>,
    pub request: Option<String>,
}

/// The errors over the range, or of the request asked for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ErrorsAnswer {
    pub hours: u32,
    pub step_seconds: u32,
    /// Every error in the range, and those that were the hub's own failure (5xx).
    pub total: u32,
    pub failures: u32,
    /// Each code where it happened, the most first.
    pub codes: Vec<CodeCount>,
    /// The codes the timeline draws, then `other`.
    pub series: Vec<String>,
    pub points: Vec<ErrorPoint>,
    /// The newest errors (at most 200), newest first.
    pub rows: Vec<ErrorRow>,
    /// Rows whose request id is withheld: a customer's whose requests the reader may not open.
    pub withheld: u32,
    /// The request id searched for, when one was.
    pub request: Option<String>,
    /// How long errors are kept, in days.
    pub kept_days: u32,
}

/// One code in one domain, on one surface.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CodeCount {
    pub code: String,
    pub domain: String,
    pub surface: String,
    pub count: u32,
    /// The newest (RFC 3339).
    pub last_at: String,
}

/// One step of the range: how many of each series' code.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ErrorPoint {
    pub at: String,
    /// In the order of `series`.
    pub counts: Vec<u32>,
}

/// One error.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ErrorRow {
    pub at: String,
    /// None when withheld.
    pub request_id: Option<String>,
    pub surface: String,
    pub place: String,
    pub code: String,
    pub domain: String,
    pub status: u16,
    /// The account it served, when the reader may open that account's requests (its id only).
    pub account: Option<String>,
    /// Whether its trace may be asked for (A request): the reader may open it.
    pub opens: bool,
}

/// The domain a route template belongs to: `/api/v1/<domain>/…`, else its first segment
/// (`auth`, `oauth`, `mcp`), else `web`.
pub fn domain_of(route: &str) -> String {
    let mut parts = route.trim_start_matches('/').split('/');
    let first = parts.next().unwrap_or_default();
    let named = if first == "api" {
        parts.nth(1).unwrap_or(first)
    } else {
        first
    };
    let named: String = named
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>()
        .replace('-', "_")
        .to_ascii_lowercase();
    if named.is_empty() || named.len() > 48 {
        "web".into()
    } else {
        named
    }
}

/// Whether `code` is one a row keeps: a plain word (lowercase, digits, `_`, `.`), at most 64.
fn plain(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 64
        && code
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.')
}

/// A refusal's code as kept: the code the answer named, else the status's own (`http_404`).
pub fn code_of(named: Option<&str>, status: u16) -> String {
    match named {
        Some(code) if plain(code) => code.to_string(),
        _ => format!("http_{status}"),
    }
}

/// A tool call's error code as kept: the code its answer named, else `error`.
pub fn tool_code(named: Option<&str>) -> String {
    match named {
        Some(code) if plain(code) => code.to_string(),
        _ => "error".into(),
    }
}
