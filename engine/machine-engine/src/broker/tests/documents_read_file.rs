//! `read_file` and `get_file_info` on a document in the broker (the documents plan's DOC7):
//! routed to the render child, every path through the grant, a malformed window refused before
//! a child starts, and any other file read as before. The program named here does not exist,
//! so a job that did start is `render_failed`; the real child runs them end to end in
//! `runtime/devagotchi/tests/documents_broker/read_file.rs`.

use super::*;

fn read(path: &Path, extra: serde_json::Value) -> RequestBody {
    let mut input = serde_json::json!({"path": path.display().to_string()});
    input
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    RequestBody::FileRead(serde_json::from_value(input).unwrap())
}

#[tokio::test]
async fn a_document_read_goes_to_the_child_through_the_grant_and_other_files_do_not() {
    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let broker = open_broker(&directory, &[]);
    broker.render_with(
        directory.path().join("no-such-program.exe"),
        Vec::new(),
        Vec::new(),
    );
    let pdf = directory.path().join("a.pdf");
    std::fs::write(&pdf, b"%PDF-1.7").unwrap();
    let book = directory.path().join("b.xlsx");
    std::fs::write(&book, b"PK").unwrap();
    let foreign = outside.path().join("c.docx");
    std::fs::write(&foreign, b"PK").unwrap();
    let refused = broker
        .handle(read(&foreign, serde_json::json!({})))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "path_outside_workspace", "{refused}");
    for request in [
        read(&pdf, serde_json::json!({"start_line": 1})),
        read(&pdf, serde_json::json!({"range": "S!A1"})),
        read(&book, serde_json::json!({"as": "images"})),
        read(&book, serde_json::json!({"offset": -1})),
    ] {
        let refused = broker.handle(request).await.unwrap_err();
        assert_eq!(refused.code, "invalid_request", "{refused}");
    }
    let too_long = broker
        .handle(read(&book, serde_json::json!({"line_count": 1001})))
        .await
        .unwrap_err();
    assert_eq!(too_long.code, REFUSAL_DOCUMENT_LIMIT, "{too_long}");
    // Inside the grant, the document goes to its (missing) child, never read as bytes.
    let started = broker
        .handle(read(&pdf, serde_json::json!({})))
        .await
        .unwrap_err();
    assert_eq!(started.code, "render_failed", "{started}");
    // get_file_info still answers the file, and says why the document could not be read.
    let info = broker
        .handle(RequestBody::FileInfo(FileInfoInput {
            path: pdf.display().to_string(),
            sha256: false,
        }))
        .await
        .unwrap();
    let ResponseBody::Info(info) = info else {
        panic!("{}", info.kind());
    };
    assert_eq!(info.size, 8);
    let unreadable = info.document.unwrap().unreadable.unwrap();
    assert!(unreadable.starts_with("render_failed: "), "{unreadable}");
    // Any other file, even one that holds a PDF, reads as before.
    let text = directory.path().join("a.pdf.txt");
    std::fs::write(&text, b"%PDF-1.7").unwrap();
    match broker
        .handle(read(&text, serde_json::json!({"as": "images"})))
        .await
        .unwrap()
    {
        ResponseBody::File(content) => assert_eq!(content.text.as_deref(), Some("%PDF-1.7")),
        other => panic!("{}", other.kind()),
    }
}
