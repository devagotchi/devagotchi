use std::time::{Duration, SystemTime};

use devagotchi_contracts::{CallCost, Hop};

use super::mcp::got;
use super::*;
use crate::ops::model::DiagnosticsGetInput;

/// A made-up token shaped like GitHub's: it grants nothing anywhere.
const PLANTED: &str = "ghp_PLANTEDplantedPLANTEDplanted01234567";

fn call(at: &str, id: &str, output: &str) -> Detail {
    Detail {
        subject: "acct-sam".into(),
        tool: "run".into(),
        at: at.into(),
        session: None,
        client: None,
        failed: false,
        arguments: None,
        output: Some(output.into()),
        cost: Some(CallCost {
            text_tokens: 40,
            duration_ms: 12,
            ..Default::default()
        }),
        request_id: Some(id.into()),
        hops: vec![
            Hop {
                name: "hub".into(),
                micros: 12_000,
            },
            Hop {
                name: "link".into(),
                micros: 9_000,
            },
            Hop {
                name: "broker".into(),
                micros: 3_000,
            },
        ],
    }
}

#[test]
fn dev_stats_turns_itself_off_after_24_hours() {
    let diagnostics = Diagnostics::default();
    let now = SystemTime::now();
    assert_eq!(diagnostics.dev_stats_until("acct-sam", now), None);
    let until = diagnostics.set_dev_stats("acct-sam", true, now).unwrap();
    assert_eq!(until, now + DEV_STATS_FOR);
    assert_eq!(
        diagnostics.dev_stats_until("acct-sam", now + Duration::from_secs(3600)),
        Some(until)
    );
    assert_eq!(
        diagnostics.dev_stats_until("acct-ann", now),
        None,
        "each person's own"
    );
    assert_eq!(
        diagnostics.dev_stats_until("acct-sam", until),
        None,
        "off at 24 hours"
    );
    diagnostics.set_dev_stats("acct-sam", true, now);
    assert_eq!(diagnostics.set_dev_stats("acct-sam", false, now), None);
    assert!(!diagnostics.dev_stats_on("acct-sam"));
}

#[test]
fn an_export_holds_the_person_s_calls_with_their_hops_and_redacts_a_planted_secret() {
    let logs = tempfile::tempdir().unwrap();
    let today = devagotchi_contracts::utc_rfc3339(SystemTime::now());
    std::fs::write(
        logs.path().join(format!("hub.{}.jsonl", &today[..10])),
        format!(
            "{{\"ts\":\"{today}\",\"request_id\":\"r-mine\",\"message\":\"call\",\"note\":\"{PLANTED}\"}}\n\
             {{\"ts\":\"{today}\",\"request_id\":\"r-theirs\",\"message\":\"call\"}}\n"
        ),
    )
    .unwrap();
    let diagnostics = Diagnostics::default();
    diagnostics.set_sources(Sources {
        logs: Some(logs.path().to_path_buf()),
        config: None,
    });
    let now = SystemTime::now();
    let calls = vec![(7, call(&today, "r-mine", "ok"))];
    let asked = |operator| Asked {
        hours: 24,
        client: vec![r#"{"kind":"fetch_failed","request_id":"r-mine"}"#.into()],
        user_agent: Some("Mozilla/5.0 (Linux; Android 15)".into()),
        operator,
    };
    let kept = diagnostics
        .make("acct-sam", &calls, asked(false), now)
        .unwrap();
    assert!(kept.id.starts_with("d-"), "{}", kept.id);
    assert_eq!(kept.redacted, 1, "the planted token, counted");
    let read = |path: &str| {
        devagotchi_diagnostics::bundle::read(&kept.bytes, path, 1 << 20)
            .unwrap()
            .0
    };
    let calls_file = read("calls.jsonl");
    assert!(
        calls_file.contains("\"request_id\":\"r-mine\""),
        "{calls_file}"
    );
    assert!(calls_file.contains("\"name\":\"link\""), "{calls_file}");
    assert!(calls_file.contains("\"text_tokens\":40"), "{calls_file}");
    let hub = read("hub.jsonl");
    assert!(
        hub.contains("r-mine") && !hub.contains("r-theirs"),
        "only the person's own lines: {hub}"
    );
    assert!(!hub.contains("PLANTED"), "{hub}");
    assert!(read("client.jsonl").contains("fetch_failed"));
    for file in ["README.md", "manifest.json", "usage.json"] {
        assert!(!read(file).is_empty(), "{file}");
    }
    // The hub's operator gets its whole log.
    let whole = diagnostics
        .make("acct-sam", &calls, asked(true), now)
        .unwrap();
    let (hub, _) =
        devagotchi_diagnostics::bundle::read(&whole.bytes, "hub.jsonl", 1 << 20).unwrap();
    assert!(hub.contains("r-theirs"), "{hub}");
    // Both are kept for diagnostics_get, the newest first, and only for their person.
    let mine = diagnostics.bundles_of("acct-sam", now);
    assert_eq!(mine.len(), 2);
    assert_eq!(mine[0].id, whole.id);
    assert!(diagnostics.bundles_of("acct-ann", now).is_empty());
    assert!(
        diagnostics
            .bundles_of("acct-sam", now + BUNDLE_KEPT_FOR)
            .is_empty(),
        "7 days"
    );
}

#[test]
fn diagnostics_get_lists_bundles_then_files_then_reads_one() {
    let diagnostics = Diagnostics::default();
    let now = SystemTime::now();
    let today = devagotchi_contracts::utc_rfc3339(now);
    let kept = diagnostics
        .make(
            "acct-sam",
            &[(1, call(&today, "r-1", "ok"))],
            Asked {
                hours: 1,
                client: Vec::new(),
                user_agent: None,
                operator: false,
            },
            now,
        )
        .unwrap();
    let bundles = diagnostics.bundles_of("acct-sam", now);
    let listed = got(&bundles, DiagnosticsGetInput::default()).unwrap();
    assert_eq!(listed.bundles.len(), 1);
    assert_eq!(listed.bundles[0].id, kept.id);
    let files = got(
        &bundles,
        DiagnosticsGetInput {
            id: Some(kept.id.clone()),
            path: None,
        },
    )
    .unwrap();
    assert!(files.files.iter().any(|file| file.path == "README.md"));
    let readme = got(
        &bundles,
        DiagnosticsGetInput {
            id: Some(kept.id.clone()),
            path: Some("README.md".into()),
        },
    )
    .unwrap();
    assert!(readme.text.unwrap().contains("request_id"));
    let other = got(
        &bundles,
        DiagnosticsGetInput {
            id: Some("d-nope".into()),
            path: None,
        },
    );
    assert_eq!(other.unwrap_err().code, "bundle_not_kept");
    let path_only = got(
        &bundles,
        DiagnosticsGetInput {
            id: None,
            path: Some("README.md".into()),
        },
    );
    assert_eq!(path_only.unwrap_err().code, "invalid_request");
}
