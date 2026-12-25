//! The Word jobs through an account's grant (the documents plan's DOC4), as the PDF and
//! Excel ones in `documents_account/main.rs`: the same remote envelopes, the real render child.

use devagotchi_contracts::{DocxEditInput, DocxMode, DocxReadInput, DocxWriteInput};

use super::*;

/// The Word jobs through an account's grant (DOC4): the markdown file and the image it shows
/// named to the grant; a grant that misses the image refuses before anything renders; a write
/// leaves a receipt; a read answers the outline; an edit in place keeps its guard.
#[tokio::test]
async fn word_jobs_name_their_paths_to_the_grant_and_a_write_leaves_a_receipt() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::create_dir_all(workspace.join("notes")).unwrap();
    std::fs::write(workspace.join("notes/dot.png"), png()).unwrap();
    std::fs::write(
        workspace.join("notes/report.md"),
        "# Report\n\n![a dot](dot.png)\n",
    )
    .unwrap();
    let report = workspace.join("report.docx");
    let writing = |key: &str| {
        invocation(
            key,
            FileOperation::DocxWrite(DocxWriteInput {
                path: report.display().to_string(),
                markdown: None,
                source_path: Some("notes/report.md".into()),
                title: None,
                author: None,
                overwrite: false,
                expected_sha256: None,
                deadline_ms: 60_000,
            }),
        )
    };
    let narrow = writing("write-report-narrowed");
    let (call, mut narrowed) = prepared(&broker, &narrow).await;
    let image = shown(&workspace.join("notes/dot.png"));
    assert!(call.paths.contains(&image), "{:?}", call.paths);
    assert!(
        call.paths
            .contains(&shown(&workspace.join("notes/report.md")))
    );
    // A grant that misses the image refuses, and nothing is written.
    narrowed.binding.effective.selector.paths = Some(
        call.paths
            .iter()
            .filter(|p| **p != image)
            .cloned()
            .collect(),
    );
    let refused = executed(&broker, &narrowed, &narrow).await.unwrap_err();
    assert_eq!(refused.code, "outside_grant", "{refused}");
    assert!(!report.exists());
    let write = writing("write-report");
    let (_, authority) = prepared(&broker, &write).await;
    let (outcome, replayed) = executed(&broker, &authority, &write).await.unwrap();
    assert!(!replayed);
    let ResponseBody::DocumentWritten(made) = outcome.into_result().unwrap() else {
        panic!("write_docx answers what it wrote")
    };
    let (_, again) = prepared(&broker, &write).await;
    let (outcome, replayed) = executed(&broker, &again, &write).await.unwrap();
    assert!(replayed);
    let ResponseBody::DocumentWritten(receipt) = outcome.into_result().unwrap() else {
        panic!("the receipt is what was written")
    };
    assert_eq!(receipt.sha256, made.sha256);

    let read = invocation(
        "read-report",
        FileOperation::DocxRead(DocxReadInput {
            path: "report.docx".into(),
            mode: DocxMode::Outline,
            part: "document".into(),
            offset: 0,
            length: 10,
            deadline_ms: 60_000,
        }),
    );
    let (call, authority) = prepared(&broker, &read).await;
    assert_eq!(call.paths, [report.display().to_string()]);
    let (outcome, _) = executed(&broker, &authority, &read).await.unwrap();
    let ResponseBody::Docx(content) = outcome.into_result().unwrap() else {
        panic!("read_docx answers the outline")
    };
    assert_eq!(content.outline[0].text, "Report");
    assert_eq!(content.outline[1].images, 1);
    assert_eq!(content.sha256, made.sha256);

    let edit = invocation(
        "edit-report",
        FileOperation::DocxEdit(DocxEditInput {
            path: "report.docx".into(),
            part: "document".into(),
            old_xml: ">Report</w:t>".into(),
            new_xml: ">Summary</w:t>".into(),
            expected_replacements: 1,
            output_path: None,
            overwrite: false,
            expected_sha256: Some(made.sha256.clone()),
            deadline_ms: 60_000,
        }),
    );
    let (_, authority) = prepared(&broker, &edit).await;
    let (outcome, _) = executed(&broker, &authority, &edit).await.unwrap();
    let ResponseBody::DocumentWritten(edited) = outcome.into_result().unwrap() else {
        panic!("edit_docx answers what it wrote")
    };
    assert_eq!(edited.replacements, Some(1));
    assert_ne!(edited.sha256, made.sha256);
}
