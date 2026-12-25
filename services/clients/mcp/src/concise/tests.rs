use devagotchi_contracts::{FileEntry, OperationState, OperationView, OutputFrame};

use super::*;

fn view() -> OperationView {
    OperationView {
        operation_id: "op-1".into(),
        executable: "/bin/sh".into(),
        args: vec!["-c".into(), "make".into()],
        cwd: "/work".into(),
        deadline_ms: 1,
        state: OperationState::Running,
        created_at_ms: 1,
        updated_at_ms: 2,
        exit_code: None,
        detail: None,
        ownership_scope: "root process and its inherited process group".into(),
        cancellation_requested: false,
        output_complete: false,
        interactive: None,
    }
}

fn page(frames: Vec<OutputFrame>, has_more: bool) -> OutputPage {
    OutputPage {
        operation_id: "op-1".into(),
        frames,
        next_cursor: 2,
        gap: false,
        earliest_retained_sequence: 1,
        latest_sequence: 9,
        has_more,
        operation: view(),
    }
}

fn frame(sequence: u64, bytes: &[u8], text: &str) -> OutputFrame {
    OutputFrame {
        sequence,
        stream: "stdout".into(),
        bytes_base64: BASE64.encode(bytes),
        text: text.into(),
    }
}

#[test]
fn concise_output_drops_the_job_and_base64_beside_the_same_text_and_says_what_is_left() {
    let frames = vec![
        frame(1, b"hello\n", "hello\n"),
        // Not UTF-8: the text is a lossy view, so the bytes stay.
        frame(2, &[0xff, 0x41], "\u{fffd}A"),
    ];
    let concise = output(page(frames.clone(), true), AnswerDetail::Concise);
    assert!(concise.operation.is_none());
    assert_eq!(concise.frames[0].bytes_base64, "");
    assert_eq!(concise.frames[1].bytes_base64, BASE64.encode([0xff, 0x41]));
    let next = concise.next.as_deref().unwrap();
    assert!(
        next.contains("7 more frames") && next.contains("cursor 2"),
        "{next}"
    );
    let wire = serde_json::to_value(&concise).unwrap();
    assert!(wire["frames"][0].get("bytes_base64").is_none(), "{wire}");

    let full = output(page(frames, false), AnswerDetail::Full);
    assert!(full.operation.is_some());
    assert_eq!(full.frames[0].bytes_base64, BASE64.encode(b"hello\n"));
    assert_eq!(full.next, None, "nothing more to read");
}

#[test]
fn a_listing_cut_short_says_how_to_go_on_and_concise_drops_modified_times() {
    let listing = FileListing {
        path: "/work".into(),
        entries: vec![FileEntry {
            path: "a.rs".into(),
            kind: "file".into(),
            size: Some(4),
            modified_ms: Some(7),
            error: None,
            name_lossy: false,
        }],
        truncated: true,
        next_cursor: Some("a.rs".into()),
        next: None,
    };
    let concise = super::listing(listing.clone(), AnswerDetail::Concise);
    assert_eq!(concise.entries[0].modified_ms, None);
    assert!(concise.next.as_deref().unwrap().contains("cursor \"a.rs\""));
    let full = super::listing(listing, AnswerDetail::Full);
    assert_eq!(full.entries[0].modified_ms, Some(7));
}

#[test]
fn concise_matches_name_each_file_once_for_its_run() {
    let found = |path: &str, line: Option<u64>| SearchMatch {
        path: path.into(),
        kind: None,
        line,
        text: Some("x".into()),
        before: Vec::new(),
        after: Vec::new(),
    };
    let mut page = SearchPage {
        path: "/work".into(),
        matches: vec![
            found("a.rs", Some(1)),
            found("a.rs", Some(9)),
            found("b.rs", Some(2)),
            found("a.rs", Some(3)),
        ],
        files_searched: 2,
        files_skipped: 0,
        complete: false,
        stopped_by: Some("max_results".into()),
        next_cursor: Some("c".into()),
        next: None,
    };
    let full = search(page.clone(), AnswerDetail::Full);
    assert!(full.matches.iter().all(|m| !m.path.is_empty()));
    page = search(page, AnswerDetail::Concise);
    let paths: Vec<&str> = page.matches.iter().map(|m| m.path.as_str()).collect();
    assert_eq!(paths, ["a.rs", "", "b.rs", "a.rs"]);
    assert!(page.next.as_deref().unwrap().contains("glob"));
    let wire = serde_json::to_value(&page).unwrap();
    assert!(wire["matches"][1].get("path").is_none());
}

#[test]
fn a_file_not_read_to_its_end_says_how_much_is_left() {
    let content = FileContent {
        path: "/work/log".into(),
        size: 10_000,
        offset: 0,
        text: Some("x".into()),
        bytes_base64: None,
        next_offset: 8192,
        eof: false,
        modified_ms: Some(1),
        identity: Some("1:2".into()),
        sha256: None,
        start_line: Some(1),
        next_line: Some(120),
        total_lines: None,
    };
    let next = file_next(&content).unwrap();
    assert!(
        next.starts_with("1808 more bytes") && next.contains("start_line 120"),
        "{next}"
    );
    let batch = batch_file(content.clone(), AnswerDetail::Concise);
    assert_eq!((batch.modified_ms, batch.identity), (None, None));
    assert_eq!(
        file_next(&FileContent {
            eof: true,
            ..content
        }),
        None
    );
}
