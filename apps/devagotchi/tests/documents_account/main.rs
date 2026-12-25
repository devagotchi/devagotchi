//! `read_pdf`, `write_pdf` and `edit_pdf` (and the Excel and Word threes) through an
//! account's grant, end to end: the broker's
//! remote envelope (`PrepareFiles`, `ExecuteFiles`, as a hub with its own accounts sends them;
//! the documents plan's DOC6), the real render child (`devagotchi render`) and the commit.
//! Every path a job names is in the call the grant is asked for, markdown images included; a
//! grant that does not cover one refuses before anything renders; a write leaves a receipt a
//! retry answers from, never a second render. The hub's half (selection, scopes, revocation,
//! the version gate) is `apps/hub/src/agenticff/http/tests/access_documents.rs`.
//!
//! Linux, macOS and Windows, where the broker itself is (`services/machines/machine-engine/src/lib.rs`).

#![cfg(any(target_os = "linux", target_os = "macos", windows))]

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use devagotchi_contracts::{
    API_VERSION, BridgeResult, FileIntent, FileInvocation, FileOperation, FileOutcome, FileStep,
    GrantActor, GrantAuthority, GrantBinding, GrantCall, GrantItem, GrantLevel, GrantOrigin,
    GrantSelector, PdfEditInput, PdfOperation, PdfPageImage, PdfReadInput, PdfWriteInput,
    RemoteReply, RemoteRequest, RemoteWireRequest, ResponseBody, XlsxCell, XlsxDates,
    XlsxEditInput, XlsxReadInput, XlsxValues, XlsxWriteInput,
};
use devagotchi_machine_engine::broker::Broker;

// Shared with `documents_broker/main.rs`.
#[path = "../pdf_broker/mod.rs"]
mod pdf_broker;
use pdf_broker::{broker, png};

fn origin() -> GrantOrigin {
    GrantOrigin {
        hub: "d".repeat(64),
        machine: "desk".into(),
        generation: "one".into(),
    }
}
fn actor() -> GrantActor {
    GrantActor {
        account: "owner".into(),
        principal: "@agent:owner:writer".into(),
        client: "conversation".into(),
    }
}
fn invocation(key: &str, operation: FileOperation) -> FileInvocation {
    FileInvocation {
        key: key.into(),
        intent: FileIntent::Operation { operation },
    }
}
async fn wire(broker: &Broker, remote: RemoteRequest) -> BridgeResult<RemoteReply> {
    broker
        .handle_remote(RemoteWireRequest {
            api_version: API_VERSION,
            remote,
        })
        .await
}
/// The call the broker asks the grant for, and an authority covering exactly that call.
async fn prepared(broker: &Broker, input: &FileInvocation) -> (GrantCall, GrantAuthority) {
    let RemoteReply::Prepared {
        operation_key,
        input_sha256,
        call,
        ..
    } = wire(
        broker,
        RemoteRequest::PrepareFiles {
            origin: origin(),
            actor: actor(),
            level: GrantLevel::Unsandboxed,
            invocation: input.clone(),
        },
    )
    .await
    .unwrap()
    else {
        panic!("expected prepared files")
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let authority = GrantAuthority {
        binding: GrantBinding {
            origin: origin(),
            account: actor().account,
            principal: actor().principal,
            admission_id: format!("admission-{operation_key}"),
            grant_id: "document-grant".into(),
            grant_version: 1,
            operation_key,
            input_sha256,
            lease_sha256: None,
            effective: GrantItem {
                capability: call.capability,
                sandbox_level: call.level,
                selector: GrantSelector {
                    paths: Some(call.paths.clone()),
                    ..Default::default()
                },
            },
        },
        issued_at: now,
        expires_at: now + 30_000,
    };
    (call, authority)
}
async fn executed(
    broker: &Broker,
    authority: &GrantAuthority,
    input: &FileInvocation,
) -> BridgeResult<(FileOutcome, bool)> {
    match wire(
        broker,
        RemoteRequest::ExecuteFiles {
            authority: authority.clone(),
            client: actor().client,
            invocation: input.clone(),
            step: FileStep::Operation {},
        },
    )
    .await?
    {
        RemoteReply::FileExecuted {
            outcome, replayed, ..
        } => Ok((outcome, replayed)),
        _ => panic!("expected executed files"),
    }
}
fn shown(path: &Path) -> String {
    dunce::canonicalize(path).unwrap().display().to_string()
}

#[tokio::test]
async fn every_path_a_job_names_is_granted_first_and_a_write_leaves_a_receipt() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::create_dir_all(workspace.join("notes/pics")).unwrap();
    std::fs::write(workspace.join("notes/pics/dot.png"), png()).unwrap();
    std::fs::write(
        workspace.join("notes/report.md"),
        "# Report\n\nThrough the account's grant.\n\n![a dot](pics/dot.png)\n",
    )
    .unwrap();
    let pdf = workspace.join("report.pdf");

    // The markdown file names an image: the broker reads it and names the image too.
    let write = invocation(
        "write-report",
        FileOperation::PdfWrite(PdfWriteInput {
            path: pdf.display().to_string(),
            markdown: None,
            source_path: Some("notes/report.md".into()),
            title: Some("The report".into()),
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 60_000,
        }),
    );
    let (call, authority) = prepared(&broker, &write).await;
    for named in [
        shown(&workspace.join("notes/report.md")),
        shown(&workspace.join("notes/pics/dot.png")),
    ] {
        assert!(call.paths.contains(&named), "{named} in {:?}", call.paths);
    }
    assert!(call.paths.contains(&pdf.display().to_string()));
    let (outcome, replayed) = executed(&broker, &authority, &write).await.unwrap();
    assert!(!replayed);
    let ResponseBody::DocumentWritten(made) = outcome.into_result().unwrap() else {
        panic!("write_pdf answers what it wrote")
    };
    assert!(made.created);
    assert_eq!(made.pages, Some(1));
    // A retry answers from the receipt: no second render, and the file is as it was.
    let (call_again, again) = prepared(&broker, &write).await;
    assert_eq!(call_again.paths, call.paths);
    let (outcome, replayed) = executed(&broker, &again, &write).await.unwrap();
    assert!(replayed);
    let ResponseBody::DocumentWritten(receipt) = outcome.into_result().unwrap() else {
        panic!("the receipt is what was written")
    };
    assert_eq!(receipt.sha256, made.sha256);

    // A page image writes: its file is named, and the receipt keeps no page text.
    let read = invocation(
        "read-with-image",
        FileOperation::PdfRead(PdfReadInput {
            path: "report.pdf".into(),
            offset: 0,
            length: 10,
            include_metadata: true,
            page_image: Some(PdfPageImage {
                page: 1,
                into: "page1.png".into(),
                width: 200,
            }),
            deadline_ms: 60_000,
        }),
    );
    let (call, authority) = prepared(&broker, &read).await;
    assert!(
        call.paths
            .contains(&workspace.join("page1.png").display().to_string())
    );
    let (outcome, _) = executed(&broker, &authority, &read).await.unwrap();
    let ResponseBody::Pdf(content) = outcome.into_result().unwrap() else {
        panic!("read_pdf answers the pages")
    };
    assert_eq!(content.sha256, made.sha256);
    assert!(content.pages[0].text.contains("Through"), "{content:?}");
    assert!(
        std::fs::read(workspace.join("page1.png"))
            .unwrap()
            .starts_with(b"\x89PNG")
    );
    let (_, again) = prepared(&broker, &read).await;
    let (outcome, replayed) = executed(&broker, &again, &read).await.unwrap();
    assert!(replayed);
    let ResponseBody::Pdf(receipt) = outcome.into_result().unwrap() else {
        panic!("the receipt of a page image")
    };
    assert!(receipt.pages.is_empty(), "{receipt:?}");
    assert!(receipt.page_image.is_some());

    // In place, guarded by what was read; every PDF it merges is named.
    let edit = invocation(
        "edit-in-place",
        FileOperation::PdfEdit(PdfEditInput {
            path: "report.pdf".into(),
            output_path: None,
            operations: vec![
                PdfOperation::Insert {
                    at: 1,
                    markdown: Some("# Cover".into()),
                    source_path: None,
                },
                PdfOperation::Merge {
                    source_path: "report.pdf".into(),
                },
            ],
            overwrite: false,
            expected_sha256: Some(made.sha256.clone()),
            deadline_ms: 60_000,
        }),
    );
    let (_, authority) = prepared(&broker, &edit).await;
    let (outcome, _) = executed(&broker, &authority, &edit).await.unwrap();
    let ResponseBody::DocumentWritten(edited) = outcome.into_result().unwrap() else {
        panic!("edit_pdf answers what it wrote")
    };
    assert_eq!(edited.pages, Some(3));
}

#[tokio::test]
async fn a_grant_that_misses_one_named_path_refuses_before_anything_renders() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::write(workspace.join("dot.png"), png()).unwrap();
    std::fs::write(workspace.join("other.png"), png()).unwrap();
    let pdf = workspace.join("out.pdf");
    let write = invocation(
        "write-image",
        FileOperation::PdfWrite(PdfWriteInput {
            path: pdf.display().to_string(),
            markdown: Some("# Out\n\n![a dot](dot.png)\n".into()),
            source_path: None,
            title: None,
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 60_000,
        }),
    );
    // The grant covers the PDF but not the image the markdown shows.
    let (call, mut authority) = prepared(&broker, &write).await;
    let image = shown(&workspace.join("dot.png"));
    assert!(call.paths.contains(&image), "{:?}", call.paths);
    authority.binding.effective.selector.paths = Some(
        call.paths
            .iter()
            .filter(|p| **p != image)
            .cloned()
            .collect(),
    );
    let refused = executed(&broker, &authority, &write).await.unwrap_err();
    assert_eq!(refused.code, "outside_grant", "{refused}");
    assert!(!pdf.exists());

    // A markdown file changed after its images were named: the paths no longer match.
    std::fs::write(workspace.join("notes.md"), "![a dot](dot.png)\n").unwrap();
    let from_file = invocation(
        "write-from-file",
        FileOperation::PdfWrite(PdfWriteInput {
            path: pdf.display().to_string(),
            markdown: None,
            source_path: Some("notes.md".into()),
            title: None,
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 60_000,
        }),
    );
    let (_, authority) = prepared(&broker, &from_file).await;
    std::fs::write(workspace.join("notes.md"), "![another](other.png)\n").unwrap();
    let refused = executed(&broker, &authority, &from_file).await.unwrap_err();
    assert_eq!(refused.code, "authority_mismatch", "{refused}");
    assert!(!pdf.exists());
}

/// The Excel jobs through an account's grant (DOC3): every path named, the CSV source too; a
/// write leaves a receipt; a read answers the cells; an edit in place keeps its guard; and a
/// grant that misses the CSV refuses before anything runs.
#[tokio::test]
async fn excel_jobs_name_their_paths_to_the_grant_and_a_write_leaves_a_receipt() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::write(workspace.join("rows.csv"), "name,total\nAda,3\n").unwrap();
    let book = workspace.join("book.xlsx");
    let writing = |key: &str| {
        invocation(
            key,
            FileOperation::XlsxWrite(XlsxWriteInput {
                path: book.display().to_string(),
                sheets: Vec::new(),
                source_path: Some("rows.csv".into()),
                literal_strings: false,
                overwrite: false,
                expected_sha256: None,
                deadline_ms: 60_000,
            }),
        )
    };
    let narrow = writing("write-book-narrowed");
    let (call, mut narrowed) = prepared(&broker, &narrow).await;
    let csv = shown(&workspace.join("rows.csv"));
    assert!(call.paths.contains(&csv), "{:?}", call.paths);
    assert!(call.paths.contains(&book.display().to_string()));
    // A grant that misses the CSV refuses, and nothing is written.
    narrowed.binding.effective.selector.paths =
        Some(call.paths.iter().filter(|p| **p != csv).cloned().collect());
    let refused = executed(&broker, &narrowed, &narrow).await.unwrap_err();
    assert_eq!(refused.code, "outside_grant", "{refused}");
    assert!(!book.exists());
    let write = writing("write-book");
    let (_, authority) = prepared(&broker, &write).await;
    let (outcome, replayed) = executed(&broker, &authority, &write).await.unwrap();
    assert!(!replayed);
    let ResponseBody::DocumentWritten(made) = outcome.into_result().unwrap() else {
        panic!("write_xlsx answers what it wrote")
    };
    assert_eq!((made.sheets, made.cells), (Some(1), Some(4)));
    let (_, again) = prepared(&broker, &write).await;
    let (outcome, replayed) = executed(&broker, &again, &write).await.unwrap();
    assert!(replayed);
    let ResponseBody::DocumentWritten(receipt) = outcome.into_result().unwrap() else {
        panic!("the receipt is what was written")
    };
    assert_eq!(receipt.sha256, made.sha256);

    let read = invocation(
        "read-book",
        FileOperation::XlsxRead(XlsxReadInput {
            path: "book.xlsx".into(),
            sheet: None,
            range: Some("Sheet1!A1:B2".into()),
            offset: 0,
            length: 10,
            values: XlsxValues::Cached,
            dates: XlsxDates::Iso,
            deadline_ms: 60_000,
        }),
    );
    let (call, authority) = prepared(&broker, &read).await;
    assert_eq!(call.paths, [book.display().to_string()]);
    let (outcome, _) = executed(&broker, &authority, &read).await.unwrap();
    let ResponseBody::Xlsx(content) = outcome.into_result().unwrap() else {
        panic!("read_xlsx answers the cells")
    };
    assert_eq!(content.rows, "name,total\nAda,3");
    assert_eq!(content.sha256, made.sha256);

    let edit = invocation(
        "edit-book",
        FileOperation::XlsxEdit(XlsxEditInput {
            path: "book.xlsx".into(),
            range: "Sheet1!B2".into(),
            rows: vec![vec![Some(XlsxCell::Number(4.0))]],
            literal_strings: false,
            output_path: None,
            overwrite: false,
            expected_sha256: Some(made.sha256.clone()),
            deadline_ms: 60_000,
        }),
    );
    let (_, authority) = prepared(&broker, &edit).await;
    let (outcome, _) = executed(&broker, &authority, &edit).await.unwrap();
    let ResponseBody::DocumentWritten(edited) = outcome.into_result().unwrap() else {
        panic!("edit_xlsx answers what it wrote")
    };
    assert_eq!(edited.cells, Some(1));
    assert_ne!(edited.sha256, made.sha256);
}

mod read_file;
mod word;
