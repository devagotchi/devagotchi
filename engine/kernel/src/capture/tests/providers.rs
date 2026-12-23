//! What each AI harness sends: every configured provider's events translate without guessing the
//! model's vendor, mismatched payloads and paths outside the checkout are refused, and replays are
//! scoped to their harness and session.

use super::*;

#[test]
fn all_configured_provider_events_translate_without_model_vendor_guessing() {
    let (_temp, repo, _, _) = setup();
    let expected = [
        AiEventKind::SessionStart,
        AiEventKind::UserPrompt,
        AiEventKind::ToolBefore,
        AiEventKind::ToolAfter,
        AiEventKind::TurnEnd,
        AiEventKind::SessionEnd,
    ];
    for harness in [AiHarness::ClaudeCode, AiHarness::Codex, AiHarness::Copilot] {
        let names = if harness == AiHarness::Copilot {
            [
                "sessionStart",
                "userPromptSubmitted",
                "preToolUse",
                "postToolUse",
                "agentStop",
                "sessionEnd",
            ]
        } else {
            [
                "SessionStart",
                "UserPromptSubmit",
                "PreToolUse",
                "PostToolUse",
                "Stop",
                "SessionEnd",
            ]
        };
        for (name, kind) in names.into_iter().zip(expected) {
            let raw = if harness == AiHarness::Copilot {
                json!({"sessionId":"copilot-1","cwd":repo,"model":"claude-in-copilot","timestamp":1794300000000u64})
            } else {
                json!({"session_id":"native-1","hook_event_name":name,"cwd":repo,"model":"native-model"})
            };
            let normalized =
                normalize(harness, name, raw.clone(), &repo, Capture::Content).unwrap();
            assert_eq!(normalized.kind, kind);
            assert_eq!(normalized.harness, harness);
            assert_eq!(normalized.content, Some(raw));
        }
    }
    assert_eq!(
        normalize(
            AiHarness::Copilot,
            "errorOccurred",
            json!({"sessionId":"c"}),
            &repo,
            Capture::Metadata
        )
        .unwrap()
        .kind,
        AiEventKind::Error
    );
}

#[test]
fn provider_payload_mismatches_and_outside_cwd_are_explicit_errors() {
    let (temp, repo, _, _) = setup();
    for (harness, name, raw) in [
        (
            AiHarness::Copilot,
            "sessionStart",
            json!({"session_id":"wrong-schema"}),
        ),
        (
            AiHarness::Copilot,
            "SessionStart",
            json!({"sessionId":"wrong-event"}),
        ),
        (
            AiHarness::ClaudeCode,
            "SessionStart",
            json!({"session_id":"x","hook_event_name":"Stop"}),
        ),
        (
            AiHarness::Codex,
            "SessionStart",
            json!({"session_id":"x","cwd":temp.path()}),
        ),
        (AiHarness::Manual, "SessionStart", json!({"session_id":"x"})),
        (
            AiHarness::Codex,
            "Stop",
            json!({"session_id":"x","cwd":"relative"}),
        ),
        (
            AiHarness::Codex,
            "Stop",
            json!({"session_id":"x","model":false}),
        ),
    ] {
        assert!(normalize(harness, name, raw, &repo, Capture::Metadata).is_err());
    }
}

#[test]
fn replay_scope_is_harness_and_session_and_native_invocations_are_not_falsely_deduplicated() {
    let (_temp, repo, _, mut store) = setup();
    enable(&mut store, Capture::Metadata);
    for (harness, session) in [
        (AiHarness::Codex, "s"),
        (AiHarness::Copilot, "s"),
        (AiHarness::Codex, "other"),
    ] {
        let mut item = event("same-id");
        item.harness = harness;
        item.session_id = session.into();
        store.append(&item).unwrap();
    }
    for _ in 0..2 {
        let item = normalize(
            AiHarness::Codex,
            "Stop",
            json!({"session_id":"s"}),
            &repo,
            Capture::Metadata,
        )
        .unwrap();
        store.append(&item).unwrap();
    }
    assert_eq!(store.verify().unwrap(), 5);
}
