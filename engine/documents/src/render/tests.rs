use super::*;
use devagotchi_contracts::MAX_DOCUMENT_BYTES;

fn answer_to(input: &[u8]) -> Answer {
    let mut output = Vec::new();
    serve(&mut &input[..], &mut output).unwrap();
    let (answer, files) = frame::read::<Answer>(&mut &output[..]).unwrap();
    assert!(files.is_empty());
    answer
}

fn job_frame(job: &Job, files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut bytes = Vec::new();
    frame::write(&mut bytes, job, files).unwrap();
    bytes
}

fn refusal(answer: Answer) -> String {
    match answer {
        Answer::Refused { code, message } => {
            assert_eq!(code, "render_failed");
            message
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_probe_answers_this_builds_version() {
    assert_eq!(
        answer_to(&job_frame(&Job::Probe {}, &[])),
        Answer::Probe {
            version: env!("CARGO_PKG_VERSION").into()
        }
    );
}

#[test]
fn a_frame_carries_its_named_files_back_in_order() {
    let bytes = job_frame(&Job::Probe {}, &[("document", b"one"), ("source", b"")]);
    let (job, files) = frame::read::<Job>(&mut &bytes[..]).unwrap();
    assert_eq!(job, Job::Probe {});
    assert_eq!(
        files,
        [
            ("document".to_owned(), b"one".to_vec()),
            ("source".to_owned(), Vec::new())
        ]
    );
}

#[test]
fn a_frame_cut_anywhere_is_refused_never_a_panic() {
    let bytes = job_frame(&Job::Probe {}, &[("document", b"some bytes")]);
    for cut in 0..bytes.len() {
        let message = refusal(answer_to(&bytes[..cut]));
        assert!(!message.is_empty(), "cut at {cut}");
    }
}

#[test]
fn bytes_after_the_frame_are_refused() {
    let mut bytes = job_frame(&Job::Probe {}, &[]);
    bytes.push(0);
    assert!(refusal(answer_to(&bytes)).contains("after its last file"));
}

#[test]
fn a_header_length_past_its_bound_is_refused_before_it_is_read() {
    let mut bytes = frame::MAGIC.to_vec();
    bytes.extend((frame::MAX_HEADER_BYTES + 1).to_le_bytes());
    assert!(refusal(answer_to(&bytes)).contains("header"));
    let mut bytes = frame::MAGIC.to_vec();
    bytes.extend(u32::MAX.to_le_bytes());
    assert!(refusal(answer_to(&bytes)).contains("header"));
}

/// A header that claims huge files is refused from the header alone: nothing that large is
/// in the stream, and nothing that large is allocated.
#[test]
fn file_lengths_past_their_bounds_are_refused_from_the_header() {
    let header = |files: serde_json::Value| {
        let header = serde_json::json!({"body": {"job": "probe"}, "files": files});
        let header = serde_json::to_vec(&header).unwrap();
        let mut bytes = frame::MAGIC.to_vec();
        bytes.extend((header.len() as u32).to_le_bytes());
        bytes.extend(header);
        bytes
    };
    let one = header(serde_json::json!([{"name": "a", "len": MAX_DOCUMENT_BYTES + 1}]));
    assert!(refusal(answer_to(&one)).contains("at most"));
    let all = header(serde_json::json!([
        {"name": "a", "len": MAX_DOCUMENT_BYTES},
        {"name": "b", "len": MAX_DOCUMENT_BYTES},
        {"name": "c", "len": 1}
    ]));
    assert!(refusal(answer_to(&all)).contains("hold"));
    let many: Vec<_> = (0..=frame::MAX_FILES)
        .map(|i| serde_json::json!({"name": format!("f{i}"), "len": 0}))
        .collect();
    assert!(refusal(answer_to(&header(many.into()))).contains("files"));
    let repeated = header(serde_json::json!([{"name": "a", "len": 0}, {"name": "a", "len": 0}]));
    assert!(refusal(answer_to(&repeated)).contains("repeated"));
}

#[test]
fn an_unknown_job_or_field_is_refused() {
    for header in [
        serde_json::json!({"body": {"job": "spin"}, "files": []}),
        serde_json::json!({"body": {"job": "probe", "extra": 1}, "files": []}),
        serde_json::json!({"body": {"job": "probe"}, "files": [], "extra": 1}),
        serde_json::json!({"body": {"job": "probe"}}),
    ] {
        let header = serde_json::to_vec(&header).unwrap();
        let mut bytes = frame::MAGIC.to_vec();
        bytes.extend((header.len() as u32).to_le_bytes());
        bytes.extend(header);
        assert!(refusal(answer_to(&bytes)).contains("not a job"));
    }
}

#[test]
fn a_frame_that_would_break_a_bound_is_not_written() {
    let names: Vec<String> = (0..=frame::MAX_FILES).map(|i| format!("f{i}")).collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b""[..])).collect();
    let mut bytes = Vec::new();
    assert!(frame::write(&mut bytes, &Job::Probe {}, &files).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn the_cli_refuses_arguments() {
    assert_eq!(cli(vec!["--now".into()]), ExitCode::from(64));
}
