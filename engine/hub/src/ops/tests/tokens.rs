//! What the token page's numbers are made of (`ops::service`): the window asked for, and one
//! person's kept calls summed by tool and by session in it. No store: the kept calls are given.

use std::time::{Duration, SystemTime};

use devagotchi_contracts::CallCost;

use crate::ops::audit::details::Detail;
use crate::ops::model::{DEFAULT_WINDOW, RECENT, WINDOWS};
use crate::ops::service;

/// Noon on 2 December 2026, UTC.
fn noon() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_212_800)
}

fn at(minutes_before: u64) -> String {
    devagotchi_contracts::utc_rfc3339(noon() - Duration::from_secs(minutes_before * 60))
}

fn call(tool: &str, session: Option<&str>, minutes_before: u64, text: u64, visual: u64) -> Detail {
    Detail {
        subject: "acct-sam".into(),
        tool: tool.into(),
        at: at(minutes_before),
        session: session.map(str::to_string),
        client: session.map(|_| "Claude".to_string()),
        failed: tool == "write_file",
        arguments: Some(r#"{"path":"/a"}"#.into()),
        output: Some("ok".into()),
        cost: Some(CallCost {
            answer_bytes: text * 4,
            argument_bytes: 13,
            duration_ms: 5,
            text_tokens: text,
            visual_tokens: visual,
        }),
        request_id: Some(format!("r-{tool}")),
        hops: vec![devagotchi_contracts::Hop {
            name: devagotchi_contracts::HOP_HUB.into(),
            micros: 5_000,
        }],
    }
}

#[test]
fn the_window_is_one_offered_or_the_default() {
    assert_eq!(service::window(None).unwrap(), DEFAULT_WINDOW);
    for hours in WINDOWS {
        assert_eq!(service::window(Some(hours)).unwrap(), hours);
    }
    let refused = service::window(Some(5)).unwrap_err();
    assert_eq!(refused.code, "invalid_request");
    assert!(
        refused.message.contains("1, 24, 168"),
        "{}",
        refused.message
    );
}

#[test]
fn calls_in_the_window_are_summed_by_tool_costliest_first_and_by_session_latest_first() {
    let calls: Vec<(u64, Detail)> = vec![
        // Two days ago: outside a day's window.
        (1, call("run", Some("aaa"), 48 * 60, 9_000, 0)),
        (2, call("read_file", Some("aaa"), 90, 2_000, 0)),
        (3, call("read_image", Some("aaa"), 40, 40, 1_568)),
        (4, call("read_file", Some("bbb"), 10, 1_000, 0)),
        (5, call("write_file", None, 5, 30, 0)),
    ];
    let answer = service::tokens(&calls, 24, noon(), 1000);
    assert_eq!((answer.hours, answer.calls, answer.failed), (24, 4, 1));
    assert_eq!(answer.windows, WINDOWS.to_vec());
    assert_eq!(answer.since, at(24 * 60));
    assert_eq!(answer.kept, 1000);
    assert_eq!(answer.total.text_tokens, 2_000 + 40 + 1_000 + 30);
    assert_eq!(answer.total.visual_tokens, 1_568);
    let tools: Vec<(&str, u32, u64)> = answer
        .tools
        .iter()
        .map(|tool| (tool.tool.as_str(), tool.calls, tool.cost.tokens()))
        .collect();
    assert_eq!(
        tools,
        [
            ("read_file", 2, 3_000),
            ("read_image", 1, 1_608),
            ("write_file", 1, 30)
        ]
    );
    assert_eq!(answer.tools[2].failed, 1);
    let sessions: Vec<(Option<&str>, u32)> = answer
        .sessions
        .iter()
        .map(|session| (session.session.as_deref(), session.calls))
        .collect();
    assert_eq!(sessions, [(None, 1), (Some("bbb"), 1), (Some("aaa"), 2)]);
    let aaa = &answer.sessions[2];
    assert_eq!(
        (aaa.first_at.as_str(), aaa.last_at.as_str()),
        (at(90).as_str(), at(40).as_str())
    );
    assert_eq!(aaa.client.as_deref(), Some("Claude"));
    assert_eq!(
        answer.recent.iter().map(|c| c.seq).collect::<Vec<_>>(),
        [5, 4, 3, 2],
        "newest first, the window's only"
    );
    // The last hour holds the three newest calls only.
    let hour = service::tokens(&calls, 1, noon(), 1000);
    assert_eq!(hour.calls, 3);
}

#[test]
fn the_recent_list_is_bounded_and_nothing_kept_is_an_empty_answer() {
    let many: Vec<(u64, Detail)> = (1..=(RECENT as u64 + 20))
        .map(|seq| (seq, call("run", Some("aaa"), 1, 10, 0)))
        .collect();
    let answer = service::tokens(&many, 24, noon(), 1000);
    assert_eq!(answer.recent.len(), RECENT);
    assert_eq!(answer.recent[0].seq, RECENT as u64 + 20);
    assert_eq!(answer.calls as usize, many.len());
    let empty = service::tokens(&[], 24, noon(), 1000);
    assert_eq!((empty.calls, empty.total.tokens()), (0, 0));
    assert!(empty.tools.is_empty() && empty.sessions.is_empty() && empty.recent.is_empty());
}

#[test]
fn a_calls_detail_carries_what_was_kept_and_its_cost() {
    let detail = service::call_detail(7, call("read_image", Some("aaa"), 1, 40, 1_568));
    assert_eq!(detail.seq, 7);
    assert_eq!(detail.tool, "read_image");
    assert_eq!(detail.cost.visual_tokens, 1_568);
    assert_eq!(detail.arguments.as_deref(), Some(r#"{"path":"/a"}"#));
    assert_eq!(detail.output.as_deref(), Some("ok"));
    assert_eq!(detail.client.as_deref(), Some("Claude"));
    // The hop timings stand beside the token numbers (D4).
    assert_eq!(detail.request_id.as_deref(), Some("r-read_image"));
    assert_eq!(detail.hops[0].name, "hub");
    assert_eq!(detail.hops[0].micros, 5_000);
}
