//! Dev stats and diagnostics on the hub (`.ai/archive/hub-ops/dev-build-and-diagnostics.md`, D3 to
//! D6): who has dev stats on, until when, and the diagnostics bundles people made.
//!
//! - **Owns:** nothing in Postgres. Who has dev stats on and the bundles made live in this
//!   hub's memory, beside the calls' details (`ops::audit::details`): a restart turns dev stats
//!   off and forgets the bundles, which a person makes again in one step.
//! - **Serves:** `GET`/`POST /api/v1/ops/dev-stats` and `POST /api/v1/ops/diagnostics`
//!   (`http`), for the UI's `/ops/calls`; the MCP tool `diagnostics_get` (`mcp`).
//! - **Settings:** none; dev stats is each person's own switch, on for [`DEV_STATS_FOR`].
//! - **Depends on:** `devagotchi_diagnostics` (the bundle, redaction, the hub's JSON-lines log),
//!   `ops::audit::details` (the calls with their hops and cost).

pub mod http;
pub mod mcp;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use devagotchi_diagnostics::bundle::{self, Content};
use serde_json::json;

use super::audit::details::Detail;

/// How long one switch-on of dev stats lasts: a forgotten switch does not fill a disk.
pub const DEV_STATS_FOR: Duration = Duration::from_secs(24 * 3600);
/// How long a bundle is kept for `diagnostics_get`, and how many at most across everyone.
pub const BUNDLE_KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 3600);
pub const BUNDLES_KEPT: usize = 16;
/// The browser's buffer a bundle takes: entries, and bytes per entry.
pub const CLIENT_LINES: usize = 500;
pub const CLIENT_LINE_BYTES: usize = 4096;

/// This hub's build (`engine/hub/build.rs`, `DEVAGOTCHI_BUILD`), and its channel.
pub const BUILD: &str = env!("DEVAGOTCHI_BUILD");
pub fn channel() -> &'static str {
    devagotchi_diagnostics::bundle::channel(BUILD)
}

/// Where this hub's own diagnostics come from: its log folder and its config file.
#[derive(Debug, Clone, Default)]
pub struct Sources {
    pub logs: Option<PathBuf>,
    pub config: Option<PathBuf>,
}

/// One bundle a person made.
#[derive(Debug, Clone)]
pub struct Kept {
    pub id: String,
    pub subject: String,
    pub name: String,
    pub made: SystemTime,
    pub bytes: Arc<Vec<u8>>,
    pub redacted: u64,
    pub dropped_lines: u64,
}

#[derive(Default)]
pub struct Diagnostics {
    dev_stats: Mutex<HashMap<String, SystemTime>>,
    bundles: Mutex<VecDeque<Kept>>,
    sources: OnceLock<Sources>,
}

/// What one export asks for, once checked.
pub struct Asked {
    pub hours: u64,
    pub client: Vec<String>,
    pub user_agent: Option<String>,
    /// Whether the person runs this hub: then the hub's whole log and its settings go in;
    /// otherwise only the log lines of the person's own calls.
    pub operator: bool,
}

impl Diagnostics {
    /// Where the hub's log and config are; set once, at start.
    pub fn set_sources(&self, sources: Sources) {
        let _ = self.sources.set(sources);
    }

    /// When `subject`'s dev stats turn off, while they are on.
    pub fn dev_stats_until(&self, subject: &str, now: SystemTime) -> Option<SystemTime> {
        let mut on = self.dev_stats.lock().unwrap_or_else(|p| p.into_inner());
        match on.get(subject) {
            Some(until) if *until > now => Some(*until),
            Some(_) => {
                on.remove(subject);
                None
            }
            None => None,
        }
    }

    pub fn dev_stats_on(&self, subject: &str) -> bool {
        self.dev_stats_until(subject, SystemTime::now()).is_some()
    }

    /// Switch `subject`'s dev stats on for [`DEV_STATS_FOR`] from `now`, or off. When the last
    /// person turns it off, the hub's debug window closes too.
    pub fn set_dev_stats(&self, subject: &str, on: bool, now: SystemTime) -> Option<SystemTime> {
        let mut all = self.dev_stats.lock().unwrap_or_else(|p| p.into_inner());
        if on {
            let until = now + DEV_STATS_FOR;
            all.insert(subject.to_string(), until);
            Some(until)
        } else {
            all.remove(subject);
            if all.values().all(|until| *until <= now) {
                devagotchi_diagnostics::trace::debug_off();
            }
            None
        }
    }

    /// `subject`'s bundles still kept, newest first.
    pub fn bundles_of(&self, subject: &str, now: SystemTime) -> Vec<Kept> {
        let mut kept = self.bundles.lock().unwrap_or_else(|p| p.into_inner());
        kept.retain(|bundle| bundle.made + BUNDLE_KEPT_FOR > now);
        kept.iter()
            .rev()
            .filter(|bundle| bundle.subject == subject)
            .cloned()
            .collect()
    }

    /// Make `subject`'s bundle from its `calls` and this hub's log, and keep it.
    pub fn make(
        &self,
        subject: &str,
        calls: &[(u64, Detail)],
        asked: Asked,
        now: SystemTime,
    ) -> Result<Kept, String> {
        let since =
            devagotchi_contracts::utc_rfc3339(now - Duration::from_secs(asked.hours * 3600));
        let until = devagotchi_contracts::utc_rfc3339(now);
        let calls: Vec<&(u64, Detail)> = calls
            .iter()
            .filter(|(_, detail)| detail.at.as_str() >= since.as_str())
            .collect();
        let mut notes = vec![
            "Each machine's own broker and link logs are not fetched through its link: run `devagotchi diag export` on the machine and read that bundle beside this one.".to_string(),
            "AgenticFF's workflow and run logs are not in this bundle: AgenticFF has no diagnostics source yet (spec section 5).".to_string(),
        ];
        let sources = self.sources.get().cloned().unwrap_or_default();
        let mut parts = vec![
            (
                "calls.jsonl".to_string(),
                Content::Lines(
                    calls
                        .iter()
                        .map(|(seq, detail)| call_line(*seq, detail))
                        .collect(),
                ),
            ),
            ("usage.json".to_string(), Content::Json(usage(&calls))),
        ];
        match &sources.logs {
            Some(dir) => match devagotchi_diagnostics::logs::read(dir, "hub", &since) {
                Ok(lines) => {
                    let ids: std::collections::HashSet<&str> = calls
                        .iter()
                        .filter_map(|(_, detail)| detail.request_id.as_deref())
                        .collect();
                    let lines = if asked.operator {
                        lines
                    } else {
                        notes.push("Only the hub's log lines of your own calls are here: the rest are the hub operator's.".into());
                        lines
                            .into_iter()
                            .filter(|line| {
                                serde_json::from_str::<serde_json::Value>(line)
                                    .ok()
                                    .and_then(|value| {
                                        value["request_id"].as_str().map(str::to_string)
                                    })
                                    .is_some_and(|id| ids.contains(id.as_str()))
                            })
                            .collect()
                    };
                    parts.push(("hub.jsonl".into(), Content::Lines(lines)));
                }
                Err(error) => notes.push(format!("The hub's log could not be read: {error}")),
            },
            None => notes.push(
                "This hub keeps no JSON-lines log (it was started without a state directory)."
                    .into(),
            ),
        }
        let client: Vec<String> = asked
            .client
            .into_iter()
            .take(CLIENT_LINES)
            .filter(|line| line.len() <= CLIENT_LINE_BYTES)
            .collect();
        parts.push(("client.jsonl".into(), Content::Lines(client)));
        if asked.operator
            && let Some(config) = &sources.config
            && let Ok(text) = std::fs::read_to_string(config)
            && let Ok(value) = serde_json::from_str(&text)
        {
            parts.push(("config.json".into(), Content::Json(value)));
        }
        let made = bundle::build(bundle::Input {
            build: BUILD.into(),
            channel: channel().into(),
            made_by: "hub".into(),
            since,
            until,
            user_agent: asked.user_agent,
            parts,
            notes,
        })?;
        let kept = Kept {
            id: devagotchi_diagnostics::trace::new_request_id().replacen("r-", "d-", 1),
            subject: subject.to_string(),
            name: made.name,
            made: now,
            redacted: made.manifest["redacted_total"].as_u64().unwrap_or_default(),
            dropped_lines: made.manifest["dropped_lines"].as_u64().unwrap_or_default(),
            bytes: Arc::new(made.bytes),
        };
        let mut all = self.bundles.lock().unwrap_or_else(|p| p.into_inner());
        all.retain(|bundle| bundle.made + BUNDLE_KEPT_FOR > now);
        all.push_back(kept.clone());
        while all.len() > BUNDLES_KEPT {
            all.pop_front();
        }
        Ok(kept)
    }
}

/// One call as `calls.jsonl` has it: its id, tool, outcome, time, tokens and hops.
fn call_line(seq: u64, detail: &Detail) -> String {
    let cost = detail.cost.unwrap_or_default();
    json!({
        "ts": detail.at,
        "seq": seq,
        "request_id": detail.request_id,
        "tool": detail.tool,
        "outcome": if detail.failed { "error" } else { "ok" },
        "ms": cost.duration_ms,
        "text_tokens": cost.text_tokens,
        "visual_tokens": cost.visual_tokens,
        "answer_bytes": cost.answer_bytes,
        "hops": detail.hops,
    })
    .to_string()
}

/// Calls, failures and tokens per tool.
fn usage(calls: &[&(u64, Detail)]) -> serde_json::Value {
    let mut tools: BTreeMap<&str, (u64, u64, u64)> = BTreeMap::new();
    for (_, detail) in calls {
        let entry = tools.entry(detail.tool.as_str()).or_default();
        entry.0 += 1;
        entry.1 += u64::from(detail.failed);
        let cost = detail.cost.unwrap_or_default();
        entry.2 += cost.text_tokens + cost.visual_tokens;
    }
    json!({
        "calls": calls.len(),
        "tools": tools
            .into_iter()
            .map(|(tool, (calls, failed, tokens))| json!({"tool": tool, "calls": calls, "failed": failed, "tokens": tokens}))
            .collect::<Vec<_>>(),
    })
}
