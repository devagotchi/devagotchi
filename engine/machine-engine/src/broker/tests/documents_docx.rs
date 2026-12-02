//! The Word jobs in the broker, as the PDF and Excel ones (`documents.rs`): every path through
//! the grant, an existing file, a changed one and a malformed request refused before a child
//! starts. The program named here does not exist, so a job that did start would be
//! `render_failed`; the real `devagotchi render` runs them end to end in
//! `runtime/devagotchi/tests/documents_broker/main.rs`.

use super::*;

fn docx_write(path: &Path, markdown: Option<&str>, source: Option<&Path>) -> RequestBody {
    RequestBody::DocxWrite(DocxWriteInput {
        path: path.display().to_string(),
        markdown: markdown.map(str::to_owned),
        source_path: source.map(|source| source.display().to_string()),
        title: None,
        author: None,
        overwrite: false,
        expected_sha256: None,
        deadline_ms: 5_000,
    })
}

fn docx_edit(
    path: &Path,
    output: Option<&Path>,
    old_xml: &str,
    expected_sha256: Option<String>,
) -> RequestBody {
    RequestBody::DocxEdit(DocxEditInput {
        path: path.display().to_string(),
        part: "document".into(),
        old_xml: old_xml.into(),
        new_xml: "<w:t>b</w:t>".into(),
        expected_replacements: 1,
        output_path: output.map(|output| output.display().to_string()),
        overwrite: false,
        expected_sha256,
        deadline_ms: 5_000,
    })
}

fn docx_read(path: &Path, length: u32) -> RequestBody {
    RequestBody::DocxRead(DocxReadInput {
        path: path.display().to_string(),
        mode: DocxMode::Outline,
        part: "document".into(),
        offset: 0,
        length,
        deadline_ms: 5_000,
    })
}

#[tokio::test]
async fn word_paths_guards_and_inputs_are_refused_before_any_job_starts() {
    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let broker = open_broker(&directory, &[]);
    broker.render_with(
        directory.path().join("no-such-program.exe"),
        Vec::new(),
        Vec::new(),
    );
    let inside = directory.path().join("a.docx");
    std::fs::write(&inside, b"PK").unwrap();
    let foreign = outside.path().join("b.docx");
    std::fs::write(&foreign, b"PK").unwrap();
    let notes = outside.path().join("notes.md");
    std::fs::write(&notes, b"# notes").unwrap();
    let picture = outside.path().join("p.png");
    std::fs::write(&picture, b"png").unwrap();
    let shows_foreign = format!("![p]({})", picture.display().to_string().replace('\\', "/"));
    for request in [
        docx_read(&foreign, 10),
        docx_write(&outside.path().join("new.docx"), Some("# a"), None),
        docx_write(&directory.path().join("new.docx"), None, Some(&notes)),
        docx_write(
            &directory.path().join("img.docx"),
            Some(&shows_foreign),
            None,
        ),
        docx_edit(&inside, Some(&outside.path().join("out.docx")), "a", None),
        docx_edit(&foreign, None, "a", None),
    ] {
        let refused = broker.handle(request).await.unwrap_err();
        assert_eq!(refused.code, "path_outside_workspace", "{refused}");
    }
    let exists = broker
        .handle(docx_write(&inside, Some("# a"), None))
        .await
        .unwrap_err();
    assert_eq!(exists.code, "already_exists", "{exists}");
    let stale = broker
        .handle(docx_edit(&inside, None, "a", Some("0".repeat(64))))
        .await
        .unwrap_err();
    assert_eq!(stale.code, "changed_since_read", "{stale}");
    let local = directory.path().join("notes.md");
    std::fs::write(&local, b"# notes").unwrap();
    for request in [
        // Both markdown and a source, and neither.
        docx_write(&directory.path().join("c.docx"), Some("# a"), Some(&local)),
        docx_write(&directory.path().join("d.docx"), None, None),
        // Nothing to find.
        docx_edit(&inside, None, " \n ", None),
    ] {
        let refused = broker.handle(request).await.unwrap_err();
        assert_eq!(refused.code, "invalid_request", "{refused}");
    }
    let too_long = broker
        .handle(docx_read(&inside, MAX_DOCX_READ_ITEMS + 1))
        .await
        .unwrap_err();
    assert_eq!(too_long.code, REFUSAL_DOCUMENT_LIMIT, "{too_long}");
    // Inside the grant, the same broker does start its (missing) child.
    let started = broker
        .handle(docx_write(
            &directory.path().join("e.docx"),
            None,
            Some(&local),
        ))
        .await
        .unwrap_err();
    assert_eq!(started.code, "render_failed", "{started}");
}
