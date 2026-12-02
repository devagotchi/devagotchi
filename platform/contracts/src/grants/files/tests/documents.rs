//! The Excel and Word jobs as file operations (the documents plan's DOC3 and DOC4, pattern
//! D10): the paths each declares, its action, its guard, its remote file access version and
//! how long it holds.
use super::*;

// The Excel jobs are remote file access 3 (the documents plan's DOC3, pattern D10).

#[test]
fn an_excel_job_declares_its_paths_and_needs_its_guard() {
    let read = FileOperation::XlsxRead(operation(json!({"path":"/work/a.xlsx","range":"S!A1"})));
    let write = |input: serde_json::Value| FileOperation::XlsxWrite(operation(input));
    let edit = |input: serde_json::Value| FileOperation::XlsxEdit(operation(input));
    assert_eq!(read.paths(), ["/work/a.xlsx"]);
    assert_eq!(read.action(), GrantAction::FileRead);
    read.require_guard().unwrap();
    let from_csv = write(json!({"path":"/work/b.xlsx","source_path":"/work/rows.csv"}));
    assert_eq!(from_csv.paths(), ["/work/b.xlsx", "/work/rows.csv"]);
    assert_eq!(from_csv.action(), GrantAction::FileWrite);
    from_csv.require_guard().unwrap();
    let into = edit(
        json!({"path":"/work/a.xlsx","range":"S!B2","rows":[[1, "x", null, true]],
        "output_path":"/work/c.xlsx"}),
    );
    assert_eq!(into.paths(), ["/work/a.xlsx", "/work/c.xlsx"]);
    into.require_guard().unwrap();
    for operation in [&read, &from_csv, &into] {
        // A broker that speaks 2 (the PDF jobs) cannot read an Excel job: it needs 3.
        assert_eq!(operation.version(), REMOTE_FILE_ACCESS_XLSX);
        assert_eq!(
            operation.held_for(),
            std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
        );
    }
    let a = "a".repeat(64);
    edit(json!({"path":"/w/a.xlsx","range":"S","rows":[[1]],"expected_sha256":a}))
        .require_guard()
        .unwrap();
    write(json!({"path":"/w/a.xlsx","overwrite":true,"expected_sha256":a}))
        .require_guard()
        .unwrap();
    for unguarded in [
        // In place without the checksum of what was read; into a file it would overwrite;
        // replacing a workbook without its checksum, or with part of one.
        edit(json!({"path":"/w/a.xlsx","range":"S","rows":[[1]]})),
        edit(
            json!({"path":"/w/a.xlsx","range":"S","rows":[[1]],"output_path":"/w/b.xlsx","overwrite":true}),
        ),
        write(json!({"path":"/w/a.xlsx","overwrite":true})),
        write(json!({"path":"/w/a.xlsx","overwrite":true,"expected_sha256":"part"})),
    ] {
        let refused = unguarded.require_guard().unwrap_err();
        assert_eq!(refused.code, "file_guard_required", "{unguarded:?}");
        assert!(refused.message.contains("read_xlsx"), "{refused}");
    }
    // The request reads back as it was sent, cells and all.
    let back = into.clone().request();
    assert_eq!(
        FileOperation::from_request(back).unwrap().paths(),
        into.paths()
    );
}

// The Word jobs are remote file access 4 (the documents plan's DOC4, pattern D10).

#[test]
fn a_word_job_declares_its_paths_and_needs_its_guard() {
    let read = FileOperation::DocxRead(operation(json!({"path":"/work/a.docx","mode":"xml"})));
    let write = |input: serde_json::Value| FileOperation::DocxWrite(operation(input));
    let edit = |input: serde_json::Value| FileOperation::DocxEdit(operation(input));
    assert_eq!(read.paths(), ["/work/a.docx"]);
    assert_eq!(read.action(), GrantAction::FileRead);
    read.require_guard().unwrap();
    let from_file = write(json!({"path":"/work/b.docx","source_path":"/work/notes.md"}));
    assert_eq!(from_file.paths(), ["/work/b.docx", "/work/notes.md"]);
    assert_eq!(from_file.action(), GrantAction::FileWrite);
    from_file.require_guard().unwrap();
    let into = edit(
        json!({"path":"/work/a.docx","part":"header1","old_xml":"<w:t>a</w:t>",
        "new_xml":"<w:t>b</w:t>","output_path":"/work/c.docx"}),
    );
    assert_eq!(into.paths(), ["/work/a.docx", "/work/c.docx"]);
    assert_eq!(into.action(), GrantAction::FileWrite);
    into.require_guard().unwrap();
    for operation in [&read, &from_file, &into] {
        // A broker that speaks 3 (the Excel jobs) cannot read a Word job: it needs 4.
        assert_eq!(operation.version(), REMOTE_FILE_ACCESS_DOCX);
        assert_eq!(
            operation.held_for(),
            std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
        );
    }
    let a = "a".repeat(64);
    edit(json!({"path":"/w/a.docx","old_xml":"x","new_xml":"y","expected_sha256":a}))
        .require_guard()
        .unwrap();
    write(json!({"path":"/w/a.docx","overwrite":true,"expected_sha256":a,"markdown":"# a"}))
        .require_guard()
        .unwrap();
    for unguarded in [
        // In place without the checksum of what was read; into a file it would overwrite;
        // replacing a document without its checksum, or with part of one.
        edit(json!({"path":"/w/a.docx","old_xml":"x","new_xml":"y"})),
        edit(
            json!({"path":"/w/a.docx","old_xml":"x","new_xml":"y","output_path":"/w/b.docx","overwrite":true}),
        ),
        write(json!({"path":"/w/a.docx","overwrite":true,"markdown":"# a"})),
        write(json!({"path":"/w/a.docx","overwrite":true,"expected_sha256":"part"})),
    ] {
        let refused = unguarded.require_guard().unwrap_err();
        assert_eq!(refused.code, "file_guard_required", "{unguarded:?}");
        assert!(refused.message.contains("read_docx"), "{refused}");
    }
    let back = into.clone().request();
    assert_eq!(
        FileOperation::from_request(back).unwrap().paths(),
        into.paths()
    );
}

// `read_file` and `get_file_info` on a document are remote file access 5 (DOC7).

#[test]
fn a_document_read_is_a_read_of_its_one_path_that_needs_version_5_and_holds_for_a_render() {
    let shown = FileOperation::Read(operation(
        json!({"path":"/work/a.PDF","as":"images","line_count":2}),
    ));
    assert_eq!(shown.paths(), ["/work/a.PDF"]);
    assert_eq!(shown.action(), GrantAction::FileRead);
    shown.require_guard().unwrap();
    let facts = FileOperation::Info(operation(json!({"path":"/work/b.xlsx"})));
    for operation in [&shown, &facts] {
        // A broker that speaks 4 would answer a PDF's bytes: it needs 5.
        assert_eq!(operation.version(), REMOTE_FILE_ACCESS_DOCUMENT_FILES);
        assert_eq!(
            operation.held_for(),
            std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
        );
    }
    // Any other file is read as before, by a broker of any version, and sends no `as`.
    let plain = FileOperation::Read(operation(json!({"path":"/work/pdf/notes.txt"})));
    assert_eq!(plain.version(), REMOTE_FILE_ACCESS_FIRST);
    assert!(plain.held_for().is_zero());
    let wire = serde_json::to_value(&plain).unwrap();
    assert_eq!(wire["params"].get("as"), None);
    assert_eq!(wire["params"].get("range"), None);
}
