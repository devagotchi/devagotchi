use super::*;

/// A made-up token shaped like GitHub's: it grants nothing anywhere.
const PLANTED: &str = "ghp_PLANTEDplantedPLANTEDplanted01234567";

fn input(parts: Vec<(String, Content)>) -> Input {
    Input {
        build: "main-abc1234".into(),
        channel: "main".into(),
        made_by: "machine".into(),
        since: "2026-12-01T10:00:00.000Z".into(),
        until: "2026-12-02T10:00:00.000Z".into(),
        user_agent: None,
        parts,
        notes: vec!["no AgenticFF source yet".into()],
    }
}

#[test]
fn a_bundle_holds_its_readme_manifest_and_parts_with_a_planted_secret_redacted_and_counted() {
    let lines = vec![
        r#"{"ts":"2026-12-02T09:00:00.000Z","level":"info","request_id":"r-1","message":"ok"}"#
            .to_string(),
        format!(
            r#"{{"ts":"2026-12-02T09:01:00.000Z","level":"info","message":"cloned with {PLANTED}"}}"#
        ),
    ];
    let bundle = build(input(vec![
        ("machines/laptop/broker.jsonl".into(), Content::Lines(lines)),
        (
            "config.json".into(),
            Content::Json(serde_json::json!({"auth": {"client_secret": "x"}})),
        ),
    ]))
    .unwrap();
    assert_eq!(
        bundle.name,
        "devagotchi-diag-main-abc1234-20261202T100000Z.zip"
    );
    let names: Vec<String> = list(&bundle.bytes)
        .unwrap()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        [
            "README.md",
            "manifest.json",
            "machines/laptop/broker.jsonl",
            "config.json"
        ]
    );
    let (broker, cut) = read(&bundle.bytes, "machines/laptop/broker.jsonl", 1 << 20).unwrap();
    assert!(!cut);
    assert!(!broker.contains("PLANTED"), "{broker}");
    assert!(broker.contains("cloned with <redacted>"), "{broker}");
    assert!(broker.contains("\"request_id\":\"r-1\""), "{broker}");
    let (manifest, _) = read(&bundle.bytes, "manifest.json", 1 << 20).unwrap();
    let manifest: Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(manifest["redacted"]["token_prefix"], 1);
    assert_eq!(manifest["redacted"]["secret_field"], 1);
    assert_eq!(manifest["redacted_total"], 2);
    assert_eq!(manifest["schema_version"], SCHEMA_VERSION);
    assert_eq!(manifest["notes"][0], "no AgenticFF source yet");
    let (readme, _) = read(&bundle.bytes, "README.md", 1 << 20).unwrap();
    assert!(readme.contains("request_id"), "{readme}");
    assert!(readme.contains("machines/laptop/broker.jsonl"), "{readme}");
}

#[test]
fn a_bundle_past_its_bound_drops_the_oldest_lines_across_files_first() {
    let line = |minute: u32| {
        format!(
            r#"{{"ts":"2026-12-02T09:{minute:02}:00.000Z","pad":"{}"}}"#,
            "x".repeat(40)
        )
    };
    let mut parts = vec![
        (
            "a.jsonl".to_string(),
            Content::Lines(vec![line(1), line(4)]),
        ),
        (
            "b.jsonl".to_string(),
            Content::Lines(vec![line(2), line(3)]),
        ),
    ];
    let one = line(1).len() + 1;
    let dropped = hold_to(&mut parts, one * 2);
    assert_eq!(dropped, 2);
    let left = |at: usize| match &parts[at].1 {
        Content::Lines(lines) => lines.clone(),
        Content::Json(_) => unreachable!(),
    };
    assert_eq!(left(0), [line(4)]);
    assert_eq!(left(1), [line(3)]);
}

#[test]
fn reading_a_long_file_cuts_it_at_a_line() {
    let lines: Vec<String> = (0..100).map(|n| format!("{{\"n\":{n}}}")).collect();
    let bundle = build(input(vec![("hub.jsonl".into(), Content::Lines(lines))])).unwrap();
    let (text, cut) = read(&bundle.bytes, "hub.jsonl", 50).unwrap();
    assert!(cut);
    assert!(text.ends_with('\n') && text.len() <= 50, "{text:?}");
    assert!(read(&bundle.bytes, "nope.jsonl", 50).is_err());
}
