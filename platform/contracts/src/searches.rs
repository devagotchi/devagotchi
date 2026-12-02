//! Search sessions (`search_start`, `search_read`, `search_stop`, `search_list`): one search
//! the broker runs in the background, held so its results are read a page at a time while it
//! goes on. `search_files` stays the stateless way: one page per call, a cursor in between,
//! nothing held. A session is the way for a search too large for a few pages, or to look at
//! the first results while the rest are still being found.
//!
//! Everything a session holds is bounded: at most [`MAX_HELD_SEARCHES`] searches, of which at
//! most [`MAX_RUNNING_SEARCHES`] run at once; at most `max_results` (up to
//! [`MAX_SESSION_RESULTS`]) matches each; and a search nobody has read for
//! [`SEARCH_IDLE_MS`] is stopped and dropped. A search belongs to the account that started
//! it, as an operation does: another account's searches are never listed or read.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{AnswerDetail, Caller, SearchMatch, SearchTarget};

/// Searches one broker holds at once, running or finished.
pub const MAX_HELD_SEARCHES: usize = 8;
/// Searches one broker runs at once.
pub const MAX_RUNNING_SEARCHES: usize = 4;
/// Most matches one search session keeps; it stops when it has them.
pub const MAX_SESSION_RESULTS: u32 = 10_000;
/// Matches a session keeps when the caller names no number.
pub const DEFAULT_SESSION_RESULTS: u32 = 1000;
/// A search nobody started or read for this long is stopped and dropped: 5 minutes.
pub const SEARCH_IDLE_MS: u64 = 5 * 60 * 1000;
/// Most matches one `search_start` or `search_read` answer carries.
pub const MAX_SEARCH_PAGE: u32 = 500;
/// Matches an answer carries when the caller names no number.
pub const DEFAULT_SEARCH_PAGE: u32 = 100;
/// Longest `search_start` waits for the first matches before it answers with what it has.
pub const SEARCH_FIRST_WAIT_MS: u64 = 2000;

pub fn default_session_results() -> u32 {
    DEFAULT_SESSION_RESULTS
}
pub fn default_search_page() -> u32 {
    DEFAULT_SEARCH_PAGE
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchStartInput {
    /// Directory to search (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// What to look for: plain text, or a regular expression with `regex`.
    pub pattern: String,
    /// `names` (default) or `contents`.
    #[serde(default)]
    pub target: SearchTarget,
    /// Read `pattern` as a regular expression (Rust syntax, like ripgrep's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub regex: bool,
    /// Match case exactly; by default case is ignored.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub case_sensitive: bool,
    /// Only files whose name matches this glob, such as `*.rs` or `*.{ts,tsx}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glob: Option<String>,
    /// Also search hidden files and what .gitignore excludes (both are skipped by default,
    /// as git and ripgrep skip them).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub include_ignored: bool,
    /// Lines of context before and after each content match, 0..=5.
    #[serde(default)]
    pub context_lines: u32,
    /// Most matches the search keeps before it stops, 1..=10000 (default 1000).
    #[serde(default = "default_session_results")]
    pub max_results: u32,
    /// Most matches this answer carries, 1..=500 (default 100); read the rest with
    /// search_read.
    #[serde(default = "default_search_page")]
    pub page_size: u32,
    /// `concise` (default) names a file once for its run of content matches; `full` on each.
    #[serde(default, skip_serializing_if = "AnswerDetail::is_concise")]
    pub detail: AnswerDetail,
    /// Set by the transport, never by an AI (see `StartInput::caller`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub caller: Option<Caller>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchReadInput {
    /// The search ID returned by search_start.
    pub search_id: String,
    /// The first match to return, counted from 0: the last answer's `next_offset` (default 0).
    #[serde(default)]
    pub offset: u64,
    /// Most matches this answer carries, 1..=500 (default 100).
    #[serde(default = "default_search_page")]
    pub page_size: u32,
    /// `concise` (default) names a file once for its run of content matches; `full` on each.
    #[serde(default, skip_serializing_if = "AnswerDetail::is_concise")]
    pub detail: AnswerDetail,
    /// Set by the transport, never by an AI (see `StartInput::caller`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub caller: Option<Caller>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchStopInput {
    /// The search ID returned by search_start.
    pub search_id: String,
    /// Set by the transport, never by an AI (see `StartInput::caller`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub caller: Option<Caller>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchListInput {
    /// Set by the transport, never by an AI (see `StartInput::caller`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub caller: Option<Caller>,
}

/// One page of a search session's matches, and how the search stands.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchResults {
    /// Pass to search_read, search_stop.
    pub search_id: String,
    /// The searched directory's canonical path.
    pub path: String,
    /// In the order they were found, from `offset`.
    pub matches: Vec<SearchMatch>,
    /// Where these matches start, counted from 0.
    pub offset: u64,
    /// Pass as `offset` to search_read for the matches after these.
    pub next_offset: u64,
    /// Matches found so far.
    pub found: u64,
    /// Files whose contents were read (contents searches), and files that could not be
    /// searched (unreadable, binary, or over 8 MiB).
    pub files_searched: u64,
    pub files_skipped: u64,
    /// Whether the search is still looking: read again later for more.
    pub running: bool,
    /// True when the whole tree was searched.
    pub complete: bool,
    /// Why it ended before the whole tree: `max_results`, `stopped` (search_stop), `idle`
    /// (nobody read it), or `error` (see `error`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_by: Option<String>,
    /// The search's own failure, when `stopped_by` is `error`: its code and message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// When more matches were found than this answer holds: how many, and how to read them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchSummary {
    pub search_id: String,
    pub path: String,
    pub pattern: String,
    pub target: SearchTarget,
    pub found: u64,
    pub running: bool,
    pub complete: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_by: Option<String>,
    /// When it started and when it was last started or read, ms since the epoch.
    pub started_at_ms: u64,
    pub read_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchList {
    /// The caller's account's searches, newest first.
    pub searches: Vec<SearchSummary>,
}

#[cfg(test)]
mod tests {
    use crate::RequestBody;
    use serde_json::json;

    #[test]
    fn a_search_session_request_is_closed_and_names_its_caller_slot() {
        let start: RequestBody = serde_json::from_value(json!({
            "method": "search_start",
            "params": {"path": "src", "pattern": "fn main"}
        }))
        .unwrap();
        assert_eq!(start.target(), "src");
        assert_eq!(start.held_for(), std::time::Duration::ZERO);
        let RequestBody::SearchStart(input) = &start else {
            panic!("{start:?}")
        };
        assert_eq!(
            (input.max_results, input.page_size),
            (super::DEFAULT_SESSION_RESULTS, super::DEFAULT_SEARCH_PAGE)
        );
        let mut read: RequestBody = serde_json::from_value(json!({
            "method": "search_read", "params": {"search_id": "s1", "offset": 3}
        }))
        .unwrap();
        assert_eq!(read.target(), "s1");
        let who = crate::Caller::hub("subject", "session");
        read.set_caller(&who);
        assert_eq!(read.caller(), Some(&who));
        for refused in [
            json!({"method": "search_stop", "params": {"search_id": "s", "force": true}}),
            json!({"method": "search_list", "params": {"all": true}}),
        ] {
            assert!(serde_json::from_value::<RequestBody>(refused).is_err());
        }
    }
}
