//! `get_recent_tool_calls` and `get_usage_stats` through `devagotchi mcp`: the calls of this
//! connection, kept in memory as they are made (the newest 1000), so an AI whose context was
//! cut can see its last steps: the tool, what it acted on, how it went, and its arguments and
//! output, secrets redacted and each cut to its bound (`crate::recent`). Through a hub the
//! same tools read the hub's audit instead.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use devagotchi_contracts::{
    BridgeError, CallCost, MAX_RECENT_CALLS, RecentCalls, RecentCallsInput, ToolCall, UsageInput,
    UsageStats, UsageTally, describe, since_text, utc_rfc3339,
};
use rmcp::model::{CallToolResponse, CallToolResult, JsonObject};
use rmcp::{Json, handler::server::wrapper::Parameters, tool, tool_router};

use super::BridgeAdapter;

/// Calls kept: the oldest is dropped past this.
const KEPT: usize = 1000;
/// Longest target kept (a long command line is cut).
const TARGET_CHARS: usize = 120;

#[derive(Clone, Default)]
pub(super) struct History(Arc<Mutex<VecDeque<ToolCall>>>);

impl History {
    fn calls(&self) -> std::sync::MutexGuard<'_, VecDeque<ToolCall>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Keep one finished call of `tool` with `arguments`, under its `request_id` (the id its
    /// log lines carry); answers its outcome.
    pub(super) fn record(
        &self,
        tool: &str,
        arguments: Option<&JsonObject>,
        answer: &Result<CallToolResponse, rmcp::ErrorData>,
        cost: CallCost,
        request_id: &str,
    ) -> String {
        let outcome = outcome(tool, answer);
        if matches!(tool, "get_recent_tool_calls" | "get_usage_stats") {
            return outcome;
        }
        let call = ToolCall {
            at: utc_rfc3339(std::time::SystemTime::now()),
            tool: tool.into(),
            machine: None,
            target: arguments.and_then(target),
            outcome: outcome.clone(),
            arguments: crate::recent::arguments(arguments),
            output: crate::recent::output(answer),
            cost: Some(cost),
            request_id: Some(request_id.to_string()),
        };
        let mut calls = self.calls();
        if calls.len() == KEPT {
            calls.pop_front();
        }
        calls.push_back(call);
        outcome
    }
}

/// What a call acted on, from its arguments: the first of a path, an address, a job, a PID,
/// a setting, a command line.
fn target(arguments: &JsonObject) -> Option<String> {
    let text = |key: &str| match arguments.get(key)? {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Number(number) => Some(number.to_string()),
        _ => None,
    };
    let found = [
        "path",
        "source",
        "url",
        "operation_id",
        "pid",
        "key",
        "command",
    ]
    .into_iter()
    .find_map(text)
    .or_else(|| {
        let paths = arguments.get("paths")?.as_array()?;
        let first = paths.first()?.as_str()?;
        Some(match paths.len() {
            1 => first.to_string(),
            more => format!("{first} and {} more", more - 1),
        })
    })?;
    Some(match found.char_indices().nth(TARGET_CHARS) {
        Some((cut, _)) => format!("{}…", &found[..cut]),
        None => found,
    })
}

/// `ok`, `running` for a command `run` left going, or the error's code.
fn outcome(tool: &str, answer: &Result<CallToolResponse, rmcp::ErrorData>) -> String {
    let result: &CallToolResult = match answer {
        Ok(CallToolResponse::Complete(result)) => result,
        Ok(_) => return "ok".into(),
        Err(_) => return "invalid_request".into(),
    };
    let payload = crate::outputs::payload(result);
    let field = |key: &str| payload.as_ref().and_then(|value| value.get(key));
    if result.is_error == Some(true) {
        return field("code")
            .and_then(|code| code.as_str())
            .unwrap_or("error")
            .into();
    }
    // Any answer may carry `next` (how to read on); only `run`'s state says a command runs.
    let state = field("state").and_then(|state| state.as_str());
    if tool == "run" && matches!(state, Some("running" | "accepted")) {
        return "running".into();
    }
    "ok".into()
}

#[tool_router(router = history_router, vis = "pub(super)")]
impl BridgeAdapter {
    #[tool(
        name = "get_recent_tool_calls",
        description = describe::GET_RECENT_TOOL_CALLS,
        title = "Your recent calls",
        annotations(title = "Your recent calls", read_only_hint = true, open_world_hint = false)
    )]
    async fn get_recent_tool_calls(
        &self,
        Parameters(input): Parameters<RecentCallsInput>,
    ) -> Result<Json<RecentCalls>, Json<BridgeError>> {
        if !(1..=MAX_RECENT_CALLS).contains(&input.max_results) {
            return Err(Json(BridgeError::new(
                "invalid_request",
                format!("max_results must be 1..={MAX_RECENT_CALLS}"),
            )));
        }
        let since = match input.since.as_deref().map(since_text).transpose() {
            Ok(since) => since,
            Err(message) => return Err(Json(BridgeError::new("invalid_request", message))),
        };
        let calls = self.history.calls();
        let matching: Vec<&ToolCall> = calls
            .iter()
            .rev()
            .filter(|call| input.tool.as_ref().is_none_or(|tool| call.tool == *tool))
            .filter(|call| since.as_ref().is_none_or(|since| call.at >= *since))
            .collect();
        let matched = matching.len() as u64;
        let calls = matching
            .into_iter()
            .take(input.max_results as usize)
            .cloned()
            .collect();
        Ok(Json(RecentCalls::bounded(calls, matched)))
    }

    #[tool(
        name = "get_usage_stats",
        description = describe::GET_USAGE_STATS,
        title = "Your usage",
        annotations(title = "Your usage", read_only_hint = true, open_world_hint = false)
    )]
    async fn get_usage_stats(
        &self,
        Parameters(_): Parameters<UsageInput>,
    ) -> Result<Json<UsageStats>, Json<BridgeError>> {
        let mut tally = UsageTally::default();
        self.history
            .calls()
            .iter()
            .for_each(|call| tally.call(call));
        let mut stats = tally.finish("this connection's calls, since it started (the newest 1000)");
        stats.tool_list = Some(crate::cost::tool_list(
            &BridgeAdapter::router().list_all(),
            super::INSTRUCTIONS,
        ));
        Ok(Json(stats))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_the_first_thing_a_call_acted_on() {
        let args = |value: serde_json::Value| value.as_object().unwrap().clone();
        assert_eq!(
            target(&args(serde_json::json!({"path": "/a", "url": "x"}))).as_deref(),
            Some("/a")
        );
        assert_eq!(
            target(&args(serde_json::json!({"pid": 42}))).as_deref(),
            Some("42")
        );
        assert_eq!(
            target(&args(serde_json::json!({"paths": ["/a", "/b", "/c"]}))).as_deref(),
            Some("/a and 2 more")
        );
        let long = "x".repeat(200);
        assert_eq!(
            target(&args(serde_json::json!({"command": long})))
                .unwrap()
                .chars()
                .count(),
            121
        );
        assert_eq!(target(&args(serde_json::json!({"max_results": 5}))), None);
    }
}

#[cfg(test)]
mod details {
    use super::*;

    #[tokio::test]
    async fn a_call_keeps_its_redacted_details_and_since_narrows_by_time() {
        let adapter = BridgeAdapter::new(std::path::PathBuf::from("unused"));
        let arguments = serde_json::json!({"command": "export API_TOKEN=abc123 && run"});
        let answer: Result<CallToolResponse, rmcp::ErrorData> =
            Ok(CallToolResult::structured(serde_json::json!({"output": "done"})).into());
        adapter.history.record(
            "run",
            arguments.as_object(),
            &answer,
            CallCost::default(),
            "r-0123456789abcdef",
        );
        let recent = |since: Option<&str>| RecentCallsInput {
            tool: None,
            since: since.map(str::to_owned),
            max_results: 10,
        };
        let Json(all) = adapter
            .get_recent_tool_calls(Parameters(recent(None)))
            .await
            .unwrap_or_else(|Json(error)| panic!("{error:?}"));
        let kept = &all.calls[0];
        // The row carries the id the call's log lines carry (D1).
        assert_eq!(kept.request_id.as_deref(), Some("r-0123456789abcdef"));
        assert!(kept.arguments.as_deref().unwrap().contains("[redacted]"));
        assert!(!kept.arguments.as_deref().unwrap().contains("abc123"));
        assert_eq!(kept.output.as_deref(), Some(r#"{"output":"done"}"#));
        let Json(later) = adapter
            .get_recent_tool_calls(Parameters(recent(Some("2999-01-01T00:00:00Z"))))
            .await
            .unwrap_or_else(|Json(error)| panic!("{error:?}"));
        assert_eq!((later.matched, later.calls.len()), (0, 0));
        let Json(earlier) = adapter
            .get_recent_tool_calls(Parameters(recent(Some("2000-01-01T00:00:00+01:00"))))
            .await
            .unwrap_or_else(|Json(error)| panic!("{error:?}"));
        assert_eq!(earlier.matched, 1);
        let Err(Json(refused)) = adapter
            .get_recent_tool_calls(Parameters(recent(Some("yesterday"))))
            .await
        else {
            panic!("a bad since is refused");
        };
        assert_eq!(refused.code, "invalid_request");
    }
}
