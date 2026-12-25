//! `get_recent_tool_calls` and `get_usage_stats` through a hub: the caller's own calls, read
//! from the hub's audit of every routed call (`ops::audit`), so they reach across sessions
//! and AI clients signed in as the same subject. Only the caller's own: another subject's
//! calls are never shown, and a name the caller gave that is none of its machines (another's
//! machine, a board) is never counted as a machine. A call's arguments and output come from
//! this hub's memory of its newest calls (`ops::audit::details`), redacted and cut; an older
//! call, or one another hub instance served, has none.

use devagotchi_contracts::{
    BridgeError, MAX_RECENT_CALLS, RecentCalls, ToolCall, UsageInput, UsageStats, UsageTally,
    describe, since_text,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::clients::mcp::Hub;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecentCallsInput {
    /// Only calls of this tool, such as `run` or `read_file`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// Only calls to this machine, by its name from `machines`.
    #[serde(default)]
    pub machine: Option<String>,
    /// Only calls at or after this time, RFC 3339 (`2026-11-30T09:00:00Z`, or with an offset
    /// such as `+01:00`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// Most calls to return, newest first, 1..=500 (default 50).
    #[serde(default = "devagotchi_contracts::default_recent_calls")]
    pub max_results: u32,
}

/// An audit row's `broker` is the name the call gave: one of the caller's machines, or a
/// board's project, or a name that reached nothing. Only the caller's own machines are shown
/// as machines; any other name is part of what the call acted on.
fn place(broker: String, target: String, machines: &[String]) -> (Option<String>, Option<String>) {
    if machines.contains(&broker) {
        return (
            Some(broker),
            Some(target).filter(|target| !target.is_empty()),
        );
    }
    let named: Vec<String> = [broker, target]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    (
        None,
        Some(named.join(" ")).filter(|target| !target.is_empty()),
    )
}

#[tool_router(router = history_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "get_recent_tool_calls",
        description = describe::GET_RECENT_TOOL_CALLS,
        title = "Your recent calls",
        annotations(title = "Your recent calls", read_only_hint = true, open_world_hint = false)
    )]
    async fn get_recent_tool_calls(
        &self,
        Parameters(input): Parameters<RecentCallsInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<RecentCalls>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let most = input.max_results;
        if !(1..=MAX_RECENT_CALLS).contains(&most) {
            return Err(Json(BridgeError::new(
                "invalid_request",
                format!("max_results must be 1..={MAX_RECENT_CALLS}"),
            )));
        }
        let since = input
            .since
            .as_deref()
            .map(since_text)
            .transpose()
            .map_err(|message| Json(BridgeError::new("invalid_request", message)))?;
        let (rows, matched) = self
            .audit
            .calls_of(
                &subject.id,
                input.tool.as_deref(),
                input.machine.as_deref(),
                since.as_deref(),
                most,
            )
            .await
            .map_err(Json)?;
        let machines = self.machine_names(&subject).await;
        let calls = rows
            .into_iter()
            .map(|row| {
                let detail = self.audit.detail(row.seq);
                let (machine, target) = place(row.broker, row.operation_id, &machines);
                ToolCall {
                    at: row.at,
                    tool: row.tool,
                    machine,
                    target,
                    outcome: row.outcome,
                    arguments: detail.as_ref().and_then(|d| d.arguments.clone()),
                    output: detail.as_ref().and_then(|d| d.output.clone()),
                    request_id: detail.as_ref().and_then(|d| d.request_id.clone()),
                    cost: detail.and_then(|d| d.cost),
                }
            })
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
        context: RequestContext<RoleServer>,
    ) -> Result<Json<UsageStats>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let rows = self.audit.usage_of(&subject.id).await.map_err(Json)?;
        let machines = self.machine_names(&subject).await;
        let mut tally = UsageTally::default();
        for (tool, cost) in self.audit.costs_of(&subject.id) {
            tally.measure(&tool, &cost);
        }
        for row in &rows {
            let machine =
                Some(row.broker.as_str()).filter(|name| machines.iter().any(|own| own == name));
            tally.add(
                &row.tool,
                machine,
                &row.outcome,
                row.calls,
                &row.first_at,
                &row.last_at,
            );
        }
        let mut stats = tally.finish(
            "every call you made through this hub, from every session and AI client signed in as you; costs for the calls this hub still keeps",
        );
        stats.tool_list = Some(self.list_cost(&context));
        Ok(Json(stats))
    }
}
