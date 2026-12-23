//! Document jobs in the broker (`.ai/machines/patterns/documents.md`, the canonical test): the grant
//! is checked before any job starts, a job past its deadline refuses `render_timeout`, one
//! past its memory cap `render_failed`, the broker answers the next call, and a `write_file`
//! during a render is not held up by it. The render child here is this test binary, started
//! again (`the_render_child_these_tests_start`) with [`MODE`] naming what it does; the real
//! `devagotchi render` is driven end to end in `runtime/devagotchi/tests/documents_broker/main.rs`.

use super::*;
use std::ffi::OsString;

/// What the child does: `spin` (never answers) or `allocate` (past any cap).
const MODE: &str = "DEVAGOTCHI_TEST_RENDER_CHILD";

fn child_test() -> String {
    let module = module_path!().split_once("::").unwrap().1;
    format!("{module}::the_render_child_these_tests_start")
}

/// A granted broker whose document jobs run this test binary as the child, in `mode`.
fn rendering(directory: &tempfile::TempDir, mode: &str, memory_mib: u64) -> Arc<Broker> {
    let mut config = limited_config(directory, &[], 8);
    config.documents.memory_mib = memory_mib;
    let broker = Broker::open(
        config,
        &devagotchi_ipc::private_test_state(directory.path()),
    )
    .unwrap();
    let args = [
        "--exact",
        &child_test(),
        "--ignored",
        "--nocapture",
        "--test-threads=1",
        "--quiet",
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    broker.render_with(
        std::env::current_exe().unwrap(),
        args,
        vec![(OsString::from(MODE), OsString::from(mode))],
    );
    broker
}

fn read_pdf(path: &Path, deadline_ms: u64) -> RequestBody {
    RequestBody::PdfRead(PdfReadInput {
        path: path.display().to_string(),
        offset: 0,
        length: 1,
        include_metadata: true,
        page_image: None,
        deadline_ms,
    })
}

fn write_text(path: &Path, text: &str) -> RequestBody {
    RequestBody::FileWrite(FileWriteInput {
        path: path.display().to_string(),
        text: Some(text.into()),
        bytes_base64: None,
        mode: WriteMode::Overwrite,
        expected_sha256: None,
        create_dirs: false,
    })
}

/// The broker is healthy after a job failed: a file write and a settings read answer.
async fn the_next_call_answers(broker: &Broker, directory: &tempfile::TempDir) {
    let note = directory.path().join("after.txt");
    assert!(matches!(
        broker
            .handle(write_text(&note, "still here"))
            .await
            .unwrap(),
        ResponseBody::Written(_)
    ));
    assert!(matches!(
        broker
            .handle(RequestBody::ConfigGet(ConfigGetInput {}))
            .await
            .unwrap(),
        ResponseBody::Config(_)
    ));
}

#[tokio::test]
async fn a_job_past_its_deadline_refuses_render_timeout_and_the_broker_answers_the_next_call() {
    let directory = tempfile::tempdir().unwrap();
    let broker = rendering(&directory, "spin", DEFAULT_RENDER_MEMORY_MIB);
    let pdf = directory.path().join("a.pdf");
    std::fs::write(&pdf, b"%PDF-1.7 the child never reads it").unwrap();
    let began = Instant::now();
    let refused = broker
        .handle(read_pdf(&pdf, MIN_RENDER_DEADLINE_MS))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "render_timeout", "{refused}");
    let took = began.elapsed();
    assert!(
        took >= Duration::from_millis(MIN_RENDER_DEADLINE_MS),
        "{took:?}"
    );
    assert!(took < Duration::from_secs(30), "{took:?}");
    the_next_call_answers(&broker, &directory).await;
}

#[tokio::test]
async fn a_job_past_its_memory_cap_refuses_render_failed_and_the_broker_answers_the_next_call() {
    let directory = tempfile::tempdir().unwrap();
    let broker = rendering(&directory, "allocate", MIN_RENDER_MEMORY_MIB);
    let pdf = directory.path().join("a.pdf");
    std::fs::write(&pdf, b"%PDF-1.7").unwrap();
    let refused = broker
        .handle(read_pdf(&pdf, MAX_RENDER_DEADLINE_MS))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "render_failed", "{refused}");
    assert!(refused.message.contains("memory cap"), "{refused}");
    the_next_call_answers(&broker, &directory).await;
}

/// The gate is taken only to commit, so a file write lands while a document job renders.
#[tokio::test]
async fn a_write_file_during_a_render_is_not_held_up_by_it() {
    let directory = tempfile::tempdir().unwrap();
    let broker = rendering(&directory, "spin", DEFAULT_RENDER_MEMORY_MIB);
    let rendering = {
        let broker = Arc::clone(&broker);
        let out = directory.path().join("out.pdf");
        tokio::spawn(async move {
            broker
                .handle(RequestBody::PdfWrite(PdfWriteInput {
                    path: out.display().to_string(),
                    markdown: Some("# Slow".into()),
                    source_path: None,
                    title: None,
                    author: None,
                    overwrite: false,
                    expected_sha256: None,
                    deadline_ms: 10_000,
                }))
                .await
        })
    };
    // Each write takes the gate; none waits on the render, which runs for ten seconds.
    let began = Instant::now();
    for n in 0..5 {
        let note = directory.path().join(format!("during-{n}.txt"));
        assert!(matches!(
            broker.handle(write_text(&note, "written")).await.unwrap(),
            ResponseBody::Written(_)
        ));
    }
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
    assert!(
        !rendering.is_finished(),
        "the render ended before the writes were checked"
    );
    let refused = rendering.await.unwrap().unwrap_err();
    assert_eq!(refused.code, "render_timeout");
    assert!(!directory.path().join("out.pdf").exists());
}

/// Every path is resolved through the grant before the job: a refused path never starts a
/// child (the program named here does not exist, so a started job would be `render_failed`).
#[tokio::test]
async fn paths_outside_the_grant_are_refused_before_any_job_starts() {
    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let broker = open_broker(&directory, &[]);
    broker.render_with(
        directory.path().join("no-such-program.exe"),
        Vec::new(),
        Vec::new(),
    );
    let foreign = outside.path().join("b.pdf");
    std::fs::write(&foreign, b"%PDF-1.7").unwrap();
    let inside = directory.path().join("a.pdf");
    std::fs::write(&inside, b"%PDF-1.7").unwrap();
    let image = outside.path().join("i.png");
    std::fs::write(&image, b"png").unwrap();
    for request in [
        read_pdf(&foreign, 5_000),
        RequestBody::PdfWrite(PdfWriteInput {
            path: outside.path().join("new.pdf").display().to_string(),
            markdown: Some("x".into()),
            source_path: None,
            title: None,
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 5_000,
        }),
        RequestBody::PdfWrite(PdfWriteInput {
            path: directory.path().join("new.pdf").display().to_string(),
            // Markdown reads a backslash as an escape, so the path is written with slashes.
            markdown: Some(format!(
                "![leak]({})",
                image.display().to_string().replace('\\', "/")
            )),
            source_path: None,
            title: None,
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 5_000,
        }),
        RequestBody::PdfEdit(PdfEditInput {
            path: inside.display().to_string(),
            output_path: None,
            operations: vec![PdfOperation::Merge {
                source_path: foreign.display().to_string(),
            }],
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 5_000,
        }),
    ] {
        let refused = broker.handle(request).await.unwrap_err();
        assert_eq!(refused.code, "path_outside_workspace", "{refused}");
    }
    // Inside the grant, the same broker does start its (missing) child.
    let refused = broker.handle(read_pdf(&inside, 5_000)).await.unwrap_err();
    assert_eq!(refused.code, "render_failed", "{refused}");
}

#[tokio::test]
async fn an_existing_file_and_a_changed_one_are_refused_before_any_job_starts() {
    let directory = tempfile::tempdir().unwrap();
    let broker = open_broker(&directory, &[]);
    broker.render_with(
        directory.path().join("no-such-program.exe"),
        Vec::new(),
        Vec::new(),
    );
    let pdf = directory.path().join("a.pdf");
    std::fs::write(&pdf, b"%PDF-1.7").unwrap();
    let refused = broker
        .handle(RequestBody::PdfWrite(PdfWriteInput {
            path: pdf.display().to_string(),
            markdown: Some("x".into()),
            source_path: None,
            title: None,
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 5_000,
        }))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "already_exists", "{refused}");
    let refused = broker
        .handle(RequestBody::PdfEdit(PdfEditInput {
            path: pdf.display().to_string(),
            output_path: None,
            operations: vec![PdfOperation::Delete { pages: vec![1] }],
            overwrite: false,
            expected_sha256: Some("0".repeat(64)),
            deadline_ms: 5_000,
        }))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "changed_since_read", "{refused}");
}

#[tokio::test]
async fn documents_switched_off_are_refused_and_left_out_of_capabilities() {
    let directory = tempfile::tempdir().unwrap();
    let mut config = limited_config(&directory, &[], 8);
    config.documents.enabled = false;
    let broker = Broker::open(
        config,
        &devagotchi_ipc::private_test_state(directory.path()),
    )
    .unwrap();
    let pdf = directory.path().join("a.pdf");
    std::fs::write(&pdf, b"%PDF-1.7").unwrap();
    let refused = broker.handle(read_pdf(&pdf, 5_000)).await.unwrap_err();
    assert_eq!(refused.code, "not_permitted");
    let ResponseBody::Capabilities(caps) = broker
        .handle(RequestBody::BrokerCapabilities(CapabilitiesInput {}))
        .await
        .unwrap()
    else {
        panic!("capabilities");
    };
    assert!(
        !caps
            .supported_requests
            .iter()
            .any(|m| ["pdf_", "xlsx_", "docx_"].iter().any(|p| m.starts_with(p)))
    );
}

fn xlsx_write(path: &Path, source: Option<&Path>, sheets: Vec<XlsxSheetRows>) -> RequestBody {
    RequestBody::XlsxWrite(XlsxWriteInput {
        path: path.display().to_string(),
        sheets,
        source_path: source.map(|source| source.display().to_string()),
        literal_strings: false,
        overwrite: false,
        expected_sha256: None,
        deadline_ms: 5_000,
    })
}

fn xlsx_edit(path: &Path, output: Option<&Path>, expected_sha256: Option<String>) -> RequestBody {
    RequestBody::XlsxEdit(XlsxEditInput {
        path: path.display().to_string(),
        range: "Sheet1!A1".into(),
        rows: vec![vec![Some(XlsxCell::Number(1.0))]],
        literal_strings: false,
        output_path: output.map(|output| output.display().to_string()),
        overwrite: false,
        expected_sha256,
        deadline_ms: 5_000,
    })
}

/// The Excel jobs as the PDF ones: every path through the grant, an existing file, a changed
/// one and a malformed request refused before a child starts (the program named here does
/// not exist, so a started job would be `render_failed`).
#[tokio::test]
async fn excel_paths_guards_and_inputs_are_refused_before_any_job_starts() {
    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let broker = open_broker(&directory, &[]);
    broker.render_with(
        directory.path().join("no-such-program.exe"),
        Vec::new(),
        Vec::new(),
    );
    let inside = directory.path().join("a.xlsx");
    std::fs::write(&inside, b"PK").unwrap();
    let foreign = outside.path().join("b.xlsx");
    std::fs::write(&foreign, b"PK").unwrap();
    let csv = outside.path().join("rows.csv");
    std::fs::write(&csv, b"a,b\n").unwrap();
    let one = || {
        vec![XlsxSheetRows {
            name: "S".into(),
            rows: vec![vec![Some(XlsxCell::Bool(true))]],
        }]
    };
    for request in [
        RequestBody::XlsxRead(XlsxReadInput {
            path: foreign.display().to_string(),
            sheet: None,
            range: None,
            offset: 0,
            length: 10,
            values: XlsxValues::Cached,
            dates: XlsxDates::Iso,
            deadline_ms: 5_000,
        }),
        xlsx_write(&outside.path().join("new.xlsx"), None, one()),
        xlsx_write(&directory.path().join("new.xlsx"), Some(&csv), Vec::new()),
        xlsx_edit(&inside, Some(&outside.path().join("out.xlsx")), None),
        xlsx_edit(&foreign, None, None),
    ] {
        let refused = broker.handle(request).await.unwrap_err();
        assert_eq!(refused.code, "path_outside_workspace", "{refused}");
    }
    let exists = broker
        .handle(xlsx_write(&inside, None, one()))
        .await
        .unwrap_err();
    assert_eq!(exists.code, "already_exists", "{exists}");
    let stale = broker
        .handle(xlsx_edit(&inside, None, Some("0".repeat(64))))
        .await
        .unwrap_err();
    assert_eq!(stale.code, "changed_since_read", "{stale}");
    let local_csv = directory.path().join("rows.csv");
    std::fs::write(&local_csv, b"a,b\n").unwrap();
    let both = broker
        .handle(xlsx_write(
            &directory.path().join("c.xlsx"),
            Some(&local_csv),
            one(),
        ))
        .await
        .unwrap_err();
    assert_eq!(both.code, "invalid_request", "{both}");
    let unnamed = broker
        .handle(xlsx_write(
            &directory.path().join("d.xlsx"),
            None,
            Vec::new(),
        ))
        .await
        .unwrap_err();
    assert_eq!(unnamed.code, "invalid_request", "{unnamed}");
    // Inside the grant, the same broker does start its (missing) child.
    let started = broker
        .handle(xlsx_write(
            &directory.path().join("e.xlsx"),
            Some(&local_csv),
            Vec::new(),
        ))
        .await
        .unwrap_err();
    assert_eq!(started.code, "render_failed", "{started}");
}

/// Not a test of its own: the child the tests above start. Run alone it has no [`MODE`] and
/// fails, so it never passes without doing what it was started for.
#[test]
#[ignore = "the render child the documents tests start; it fails when run on its own"]
fn the_render_child_these_tests_start() {
    let mode = std::env::var(MODE)
        .unwrap_or_else(|_| panic!("{MODE} names what this child does; the tests above set it"));
    match mode.as_str() {
        "spin" => loop {
            std::hint::spin_loop();
        },
        #[cfg(not(target_os = "macos"))]
        "allocate" => {
            // Eight times the cap the test sets: refused under it (the allocation fails and
            // the process aborts), and only reserved, never touched, if the cap were missing.
            let held = std::hint::black_box(Vec::<u8>::with_capacity(
                (MIN_RENDER_MEMORY_MIB * 8 * 1024 * 1024) as usize,
            ));
            println!("allocated {} bytes", held.capacity());
        }
        // macOS caps the memory in use, not the address space (bounded/macos.rs): this child
        // uses what it takes, 16 MiB at a time, up to eight times the cap, and is killed on
        // the way.
        #[cfg(target_os = "macos")]
        "allocate" => {
            let mut held = Vec::new();
            for _ in 0..(MIN_RENDER_MEMORY_MIB * 8 / 16) {
                let mut chunk = vec![0u8; 16 * 1024 * 1024];
                chunk.fill(0xa5);
                held.push(std::hint::black_box(chunk));
            }
            println!("allocated {} chunks", held.len());
        }
        other => panic!("{MODE}={other} is not a mode"),
    }
}
