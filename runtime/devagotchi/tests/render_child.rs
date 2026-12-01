//! `devagotchi render`, driven as the broker drives it: one job frame on stdin, one answer
//! frame on stdout (`.ai/patterns/documents.md`, D3). The frames themselves are tested in
//! `engine/documents/src/render/tests.rs`; this proves the one binary routes to them.

use std::io::Write;
use std::process::{Command, Stdio};

use devagotchi_documents::render::{Answer, Job, frame};

fn render(input: &[u8]) -> (std::process::ExitStatus, Vec<u8>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_devagotchi"))
        .arg("render")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input).unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    (out.status, out.stdout)
}

#[test]
fn the_binary_answers_a_probe_job_with_its_version() {
    let mut job = Vec::new();
    frame::write(&mut job, &Job::Probe {}, &[]).unwrap();
    let (status, stdout) = render(&job);
    assert!(status.success(), "{status}");
    let (answer, files) = frame::read::<Answer>(&mut &stdout[..]).unwrap();
    assert!(files.is_empty());
    assert_eq!(
        answer,
        Answer::Probe {
            version: env!("CARGO_PKG_VERSION").into()
        }
    );
}

#[test]
fn the_binary_answers_a_damaged_frame_with_a_refusal_not_a_crash() {
    let (status, stdout) = render(b"not a frame");
    assert!(status.success(), "{status}");
    let (answer, _) = frame::read::<Answer>(&mut &stdout[..]).unwrap();
    assert!(
        matches!(&answer, Answer::Refused { code, .. } if code == "render_failed"),
        "{answer:?}"
    );
}
