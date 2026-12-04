use super::*;

fn call(at: &str, tool: &str, outcome: &str) -> ToolCall {
    ToolCall {
        at: at.into(),
        tool: tool.into(),
        machine: Some("laptop".into()),
        target: None,
        outcome: outcome.into(),
        arguments: None,
        output: None,
        cost: None,
        request_id: None,
    }
}

#[test]
fn a_since_reads_every_rfc3339_form_as_the_calls_own_text() {
    for (given, read) in [
        ("2026-11-16T09:30:00Z", "2026-11-16T09:30:00.000Z"),
        ("2026-11-16T09:30:00.123Z", "2026-11-16T09:30:00.123Z"),
        ("2026-11-16t10:30:00.5+01:00", "2026-11-16T09:30:00.500Z"),
        ("2026-11-16 04:30:00-05:00", "2026-11-16T09:30:00.000Z"),
        ("2024-02-29T00:00:00Z", "2024-02-29T00:00:00.000Z"),
    ] {
        assert_eq!(since_text(given).as_deref(), Ok(read), "{given}");
    }
    for refused in [
        "yesterday",
        "2026-11-16",
        "2026-11-16T09:30:00",
        "2026-13-01T00:00:00Z",
        "2026-11-16T25:00:00Z",
        "2026-11-16T09:30Z",
        "2026-11-16T09:30:00+0100",
    ] {
        assert!(since_text(refused).is_err(), "{refused}");
    }
}

#[test]
fn an_answer_keeps_details_newest_first_within_its_budget() {
    let mut calls: Vec<ToolCall> = (0..40)
        .map(|n| ToolCall {
            arguments: Some("a".repeat(MAX_CALL_ARGUMENTS_BYTES)),
            output: Some("o".repeat(MAX_CALL_OUTPUT_BYTES)),
            ..call(&format!("2026-11-16T10:00:{n:02}.000Z"), "run", "ok")
        })
        .collect();
    calls.push(call("2026-11-16T09:00:00.000Z", "run", "ok"));
    let answer = RecentCalls::bounded(calls, 41);
    let kept: usize = answer
        .calls
        .iter()
        .map(|c| {
            c.arguments.as_ref().map_or(0, String::len) + c.output.as_ref().map_or(0, String::len)
        })
        .sum();
    assert!(kept <= MAX_RECENT_DETAIL_BYTES);
    assert!(answer.calls[0].output.is_some(), "the newest keep theirs");
    assert!(answer.calls[39].output.is_none(), "the oldest lose theirs");
    let per_call = MAX_CALL_ARGUMENTS_BYTES + MAX_CALL_OUTPUT_BYTES;
    assert_eq!(
        answer.details_omitted,
        Some((40 - MAX_RECENT_DETAIL_BYTES / per_call) as u64)
    );
    assert_eq!(answer.calls.len(), 41, "every call is still listed");
}

#[test]
fn a_time_reads_as_rfc3339_utc() {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_millis(1_794_821_400_123);
    assert_eq!(utc_rfc3339(time), "2026-11-16T09:30:00.123Z");
}

#[test]
fn usage_counts_tools_machines_and_failures() {
    let calls = [
        call("2026-11-16T10:00:02.000Z", "run", "ok"),
        call("2026-11-16T10:00:01.000Z", "run", "running"),
        call("2026-11-16T10:00:03.000Z", "read_file", "path_not_found"),
    ];
    let mut tally = UsageTally::default();
    calls.iter().for_each(|call| tally.call(call));
    tally.add(
        "run",
        None,
        "timeout",
        2,
        "2026-11-16T09:00:00.000Z",
        "2026-11-16T09:30:00.000Z",
    );
    tally.measure(
        "run",
        &CallCost {
            answer_bytes: 40,
            ..CallCost::default()
        },
    );
    let stats = tally.finish("test");
    assert_eq!((stats.calls, stats.failed), (5, 3));
    assert_eq!(stats.measured, Some(1));
    assert_eq!(stats.tools[0].cost.map(|c| c.answer_bytes), Some(40));
    assert_eq!(stats.tools[1].measured, None, "read_file was not measured");
    assert_eq!(stats.first_at.as_deref(), Some("2026-11-16T09:00:00.000Z"));
    assert_eq!(stats.last_at.as_deref(), Some("2026-11-16T10:00:03.000Z"));
    assert_eq!(stats.tools[0].name, "run");
    assert_eq!((stats.tools[0].calls, stats.tools[0].failed), (4, Some(2)));
    assert_eq!(stats.machines[0].failed, Some(1));
    assert_eq!(
        (stats.failures[0].name.as_str(), stats.failures[0].calls),
        ("timeout", 2)
    );
}
