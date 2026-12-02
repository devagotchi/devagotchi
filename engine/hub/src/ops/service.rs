//! Ops' decisions for the token devtools page (token economy TOK6): which window is asked
//! for, and what the kept calls of one person cost in it, summed by tool and by session. Pure:
//! the handlers (`http.rs`) hand it the person's kept calls (`ops::audit::details`) and the
//! time, and it reads nothing else.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use devagotchi_contracts::BridgeError;

use super::audit::details::Detail;
use super::model::{
    CallDetail, CallSummary, Cost, DEFAULT_WINDOW, HopTime, RECENT, SessionTokens, TokensAnswer,
    ToolTokens, WINDOWS,
};

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The window asked for, in hours: one of [`WINDOWS`], or [`DEFAULT_WINDOW`] when none is.
pub fn window(hours: Option<u32>) -> Result<u32, BridgeError> {
    match hours {
        None => Ok(DEFAULT_WINDOW),
        Some(hours) if WINDOWS.contains(&hours) => Ok(hours),
        Some(hours) => Err(BridgeError::new(
            "invalid_request",
            format!(
                "hours is one of {}, not {hours}",
                WINDOWS.map(|w| w.to_string()).join(", ")
            ),
        )),
    }
}

/// What `calls` (one person's kept calls, by their line, oldest first) cost in the `hours`
/// before `now`. `kept`: how many calls' detail this hub keeps in all.
pub fn tokens(calls: &[(u64, Detail)], hours: u32, now: SystemTime, kept: usize) -> TokensAnswer {
    let since = devagotchi_contracts::utc_rfc3339(
        now.checked_sub(Duration::from_secs(u64::from(hours) * 3600))
            .unwrap_or(SystemTime::UNIX_EPOCH),
    );
    // Every line is written as `utc_rfc3339` writes it, so the text orders as the time does.
    let within: Vec<&(u64, Detail)> = calls
        .iter()
        .filter(|(_, detail)| detail.at >= since)
        .collect();
    let mut total = Cost::default();
    let mut failed = 0;
    let mut tools: BTreeMap<&str, ToolTokens> = BTreeMap::new();
    let mut sessions: BTreeMap<Option<&str>, SessionTokens> = BTreeMap::new();
    for (_, detail) in &within {
        let cost = detail.cost.map(Cost::from).unwrap_or_default();
        total.add(&cost);
        failed += u32::from(detail.failed);
        let tool = tools
            .entry(detail.tool.as_str())
            .or_insert_with(|| ToolTokens {
                tool: detail.tool.clone(),
                calls: 0,
                failed: 0,
                cost: Cost::default(),
            });
        tool.calls += 1;
        tool.failed += u32::from(detail.failed);
        tool.cost.add(&cost);
        let session = sessions
            .entry(detail.session.as_deref())
            .or_insert_with(|| SessionTokens {
                session: detail.session.clone(),
                client: detail.client.clone(),
                calls: 0,
                first_at: detail.at.clone(),
                last_at: detail.at.clone(),
                cost: Cost::default(),
            });
        session.calls += 1;
        session.cost.add(&cost);
        if detail.at < session.first_at {
            session.first_at = detail.at.clone();
        }
        if detail.at > session.last_at {
            session.last_at = detail.at.clone();
        }
        if session.client.is_none() {
            session.client = detail.client.clone();
        }
    }
    let mut tools: Vec<ToolTokens> = tools.into_values().collect();
    tools.sort_by(|a, b| {
        b.cost
            .tokens()
            .cmp(&a.cost.tokens())
            .then(b.calls.cmp(&a.calls))
            .then(a.tool.cmp(&b.tool))
    });
    let mut sessions: Vec<SessionTokens> = sessions.into_values().collect();
    sessions.sort_by(|a, b| b.last_at.cmp(&a.last_at));
    let recent = within
        .iter()
        .rev()
        .take(RECENT)
        .map(|(seq, detail)| CallSummary {
            seq: *seq,
            at: detail.at.clone(),
            tool: detail.tool.clone(),
            session: detail.session.clone(),
            failed: detail.failed,
            cost: detail.cost.map(Cost::from).unwrap_or_default(),
            request_id: detail.request_id.clone(),
            hops: detail.hops.iter().cloned().map(HopTime::from).collect(),
        })
        .collect();
    TokensAnswer {
        hours,
        windows: WINDOWS.to_vec(),
        since,
        calls: count(within.len()),
        failed,
        total,
        tools,
        sessions,
        recent,
        kept: count(kept),
    }
}

/// One kept call, as its detail shows it.
pub fn call_detail(seq: u64, detail: Detail) -> CallDetail {
    CallDetail {
        seq,
        at: detail.at,
        tool: detail.tool,
        session: detail.session,
        client: detail.client,
        failed: detail.failed,
        arguments: detail.arguments,
        output: detail.output,
        cost: detail.cost.map(Cost::from).unwrap_or_default(),
        request_id: detail.request_id,
        hops: detail.hops.into_iter().map(HopTime::from).collect(),
    }
}
