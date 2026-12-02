//! `read_file` and `get_file_info` on a document through an account's grant (the documents
//! plan's DOC7), as the document jobs in `documents_account/main.rs`: each is admitted as the
//! read of its one path, and runs in the real render child.

use devagotchi_contracts::{FileInfoInput, ShownAs};

use super::*;

#[tokio::test]
async fn a_document_read_through_a_grant_is_a_read_of_its_one_path() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    let pdf = workspace.join("minutes.pdf");
    let write = invocation(
        "write-minutes",
        FileOperation::PdfWrite(PdfWriteInput {
            path: pdf.display().to_string(),
            markdown: Some("# Minutes\n\nThe committee met on Tuesday.\n".into()),
            source_path: None,
            title: None,
            author: None,
            overwrite: false,
            expected_sha256: None,
            deadline_ms: 60_000,
        }),
    );
    let (_, authority) = prepared(&broker, &write).await;
    executed(&broker, &authority, &write).await.unwrap();

    let read = invocation(
        "read-minutes",
        FileOperation::Read(
            serde_json::from_value(serde_json::json!({"path": pdf.display().to_string()})).unwrap(),
        ),
    );
    let (call, authority) = prepared(&broker, &read).await;
    assert_eq!(call.paths, [shown(&pdf)]);
    let (outcome, replayed) = executed(&broker, &authority, &read).await.unwrap();
    assert!(!replayed);
    let ResponseBody::Shown(content) = outcome.into_result().unwrap() else {
        panic!("expected a document shown");
    };
    assert_eq!(content.parts[0].shown_as, ShownAs::Text);
    assert!(
        content.parts[0]
            .text
            .as_deref()
            .unwrap()
            .contains("committee")
    );

    let info = invocation(
        "info-minutes",
        FileOperation::Info(FileInfoInput {
            path: pdf.display().to_string(),
            sha256: false,
        }),
    );
    let (call, authority) = prepared(&broker, &info).await;
    assert_eq!(call.paths, [shown(&pdf)]);
    let (outcome, _) = executed(&broker, &authority, &info).await.unwrap();
    let ResponseBody::Info(info) = outcome.into_result().unwrap() else {
        panic!("expected file information");
    };
    assert_eq!(info.document.unwrap().pages, Some(1));

    // A grant for another path refuses before anything renders.
    let again = invocation(
        "read-minutes-narrowed",
        FileOperation::Read(
            serde_json::from_value(serde_json::json!({"path": pdf.display().to_string()})).unwrap(),
        ),
    );
    let (_, mut narrowed) = prepared(&broker, &again).await;
    std::fs::write(workspace.join("other.pdf"), b"%PDF").unwrap();
    narrowed.binding.effective.selector.paths = Some(vec![shown(&workspace.join("other.pdf"))]);
    let refused = executed(&broker, &narrowed, &again).await.unwrap_err();
    assert_eq!(refused.code, "outside_grant", "{refused}");
}
