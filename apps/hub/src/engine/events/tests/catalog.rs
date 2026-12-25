use serde_json::json;

use crate::engine::events::model::{ActorKind, Event, EventActor, EventSubject, Kind, worded};

#[test]
fn every_kind_and_actor_kind_has_one_id() {
    for kind in Kind::ALL {
        assert_eq!(Kind::of(kind.id()), Some(kind));
        assert!(kind.id().contains('.'), "{}", kind.id());
    }
    assert_eq!(Kind::of("nothing.here"), None);
    let actors: Vec<_> = ActorKind::ALL.iter().map(|kind| kind.id()).collect();
    assert_eq!(actors, ["machine", "person", "ai", "system"]);
}

#[test]
fn the_words_are_written_from_the_facts_as_they_are_read() {
    let none = json!({});
    assert_eq!(
        Kind::MachineResponded.words("dabo", "", &none),
        "Machine dabo responded"
    );
    for (state, code, said) in [
        ("succeeded", Some(0), "Machine dabo responded: exit 0"),
        ("failed", Some(2), "Machine dabo responded: failed, exit 2"),
        ("timed_out", None, "Machine dabo responded: timed out"),
    ] {
        let facts = json!({ "operation": "op-1", "state": state, "exit_code": code });
        assert_eq!(Kind::MachineResponded.words("dabo", "", &facts), said);
    }
    assert_eq!(
        Kind::MachineOffline.words("web-1", "", &none),
        "Machine web-1 went offline"
    );
    assert_eq!(
        Kind::AiConnected.words("Claude", "", &none),
        "Claude connected"
    );
    assert_eq!(
        Kind::AskWaiting.words("Claude", "Install Codex on dabo", &none),
        "Waiting for you: Install Codex on dabo"
    );
    assert_eq!(
        Kind::AskWaiting
            .words("", &"x".repeat(900), &none)
            .chars()
            .count(),
        crate::engine::events::model::WORDS_MAX
    );
}

#[test]
fn a_row_is_worded_from_its_own_columns_and_an_unknown_kind_keeps_its_id() {
    let row = |kind: &str| Event {
        seq: 7,
        kind: kind.to_string(),
        actor: EventActor {
            kind: "ai".to_string(),
            id: "claude".to_string(),
            name: "Claude".to_string(),
        },
        subject: Some(EventSubject {
            id: "ask-1".to_string(),
            name: "Install Codex".to_string(),
        }),
        session: Some("0123456789ab".to_string()),
        client: Some("Claude".to_string()),
        facts: json!({}),
        words: String::new(),
        link: None,
        at: 1,
    };
    assert_eq!(
        worded(row("ask.waiting")).words,
        "Waiting for you: Install Codex"
    );
    assert_eq!(worded(row("retired.kind")).words, "retired.kind");
}
