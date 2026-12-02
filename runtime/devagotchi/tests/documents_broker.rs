//! `read_pdf`, `write_pdf` and `edit_pdf` end to end: a broker whose render child is this
//! binary (`devagotchi render`), its grant, the font pack committed in the repository, and
//! the commit. The broker's own refusals (deadline, memory cap, the gate) are tested with a
//! stand-in child in `engine/machine-engine/src/broker/tests/documents.rs`; this proves the
//! real child answers what the broker asks.
//!
//! Linux and Windows only, as the broker itself is (`engine/machine-engine/src/lib.rs`): macOS
//! builds and tests the crates around it, and has no broker yet.

#![cfg(any(target_os = "linux", windows))]

use std::path::Path;

use devagotchi_contracts::{
    DocumentWritten, PdfContent, PdfEditInput, PdfOperation, PdfPageImage, PdfReadInput,
    PdfWriteInput, RequestBody, ResponseBody,
};
use devagotchi_machine_engine::broker::Broker;

mod pdf_broker;
use pdf_broker::{broker, png};

async fn read(broker: &Broker, path: &Path, page_image: Option<PdfPageImage>) -> PdfContent {
    let answer = broker
        .handle(RequestBody::PdfRead(PdfReadInput {
            path: path.display().to_string(),
            offset: 0,
            length: 10,
            include_metadata: true,
            page_image,
            deadline_ms: 60_000,
        }))
        .await
        .unwrap();
    match answer {
        ResponseBody::Pdf(content) => content,
        other => panic!("{}", other.kind()),
    }
}

fn written(answer: ResponseBody) -> DocumentWritten {
    match answer {
        ResponseBody::DocumentWritten(written) => written,
        other => panic!("{}", other.kind()),
    }
}

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[tokio::test]
async fn a_pdf_is_written_read_drawn_and_edited_through_the_broker_and_its_child() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::create_dir_all(workspace.join("notes/pics")).unwrap();
    std::fs::write(workspace.join("notes/pics/dot.png"), png()).unwrap();
    // The image path is relative to the markdown file, as a markdown viewer reads it.
    std::fs::write(
        workspace.join("notes/report.md"),
        "# Report\n\nΚαλημέρα and Привет, *as written*.\n\n![a dot](pics/dot.png)\n",
    )
    .unwrap();
    let pdf = workspace.join("report.pdf");
    let write = |overwrite| {
        RequestBody::PdfWrite(PdfWriteInput {
            path: pdf.display().to_string(),
            markdown: None,
            source_path: Some("notes/report.md".into()),
            title: Some("The report".into()),
            author: None,
            overwrite,
            expected_sha256: None,
            deadline_ms: 60_000,
        })
    };
    let made = written(broker.handle(write(false)).await.unwrap());
    assert!(made.created);
    assert_eq!(made.pages, Some(1));
    let refused = broker.handle(write(false)).await.unwrap_err();
    assert_eq!(refused.code, "already_exists", "{refused}");

    let content = read(
        &broker,
        &pdf,
        Some(PdfPageImage {
            page: 1,
            into: "page1.png".into(),
            width: 300,
        }),
    )
    .await;
    assert_eq!(content.sha256, made.sha256);
    assert_eq!(content.title.as_deref(), Some("The report"));
    let text = squeezed(&content.pages[0].text);
    assert!(text.contains("Καλημέρα and Привет, as written"), "{text}");
    let image = content.page_image.unwrap();
    assert_eq!(image.width, 300);
    assert!(std::fs::read(&image.path).unwrap().starts_with(b"\x89PNG"));
    // In place, guarded by what was read: a cover before page 1, then the original merged on.
    let edit = |expected: Option<String>| {
        RequestBody::PdfEdit(PdfEditInput {
            path: pdf.display().to_string(),
            output_path: None,
            operations: vec![
                PdfOperation::Insert {
                    at: 1,
                    markdown: Some("# Cover".into()),
                    source_path: None,
                },
                PdfOperation::Rotate {
                    pages: vec![2],
                    degrees: 90,
                },
            ],
            overwrite: false,
            expected_sha256: expected,
            deadline_ms: 60_000,
        })
    };
    let edited = written(
        broker
            .handle(edit(Some(content.sha256.clone())))
            .await
            .unwrap(),
    );
    assert_eq!(edited.pages, Some(2));
    assert!(!edited.created);
    let after = read(&broker, &pdf, None).await;
    assert_eq!(after.total_pages, 2);
    assert!(squeezed(&after.pages[0].text).starts_with("Cover"));
    assert!(squeezed(&after.pages[1].text).starts_with("Report"));
    // The same guard again is stale now.
    let refused = broker.handle(edit(Some(content.sha256))).await.unwrap_err();
    assert_eq!(refused.code, "changed_since_read", "{refused}");
    // Into a new file, merging the first version's pages from a copy.
    let merged = written(
        broker
            .handle(RequestBody::PdfEdit(PdfEditInput {
                path: pdf.display().to_string(),
                output_path: Some("merged.pdf".into()),
                operations: vec![PdfOperation::Merge {
                    source_path: pdf.display().to_string(),
                }],
                overwrite: false,
                expected_sha256: None,
                deadline_ms: 60_000,
            }))
            .await
            .unwrap(),
    );
    assert!(merged.created);
    assert_eq!(merged.pages, Some(4));
}
