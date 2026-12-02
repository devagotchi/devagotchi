//! `read_pdf`, `write_pdf` and `edit_pdf`, `read_xlsx`, `write_xlsx` and `edit_xlsx`, and
//! `read_docx`, `write_docx` and `edit_docx`, end to end: a broker whose render child is this binary (`devagotchi render`), its grant, the
//! font pack committed in the repository, and the commit. The broker's own refusals
//! (deadline, memory cap, the gate) are tested with a
//! stand-in child in `engine/machine-engine/src/broker/tests/documents.rs`; this proves the
//! real child answers what the broker asks.
//!
//! Linux and Windows only, as the broker itself is (`engine/machine-engine/src/lib.rs`): macOS
//! builds and tests the crates around it, and has no broker yet.

#![cfg(any(target_os = "linux", windows))]

use std::path::Path;

use devagotchi_contracts::{
    DocumentWritten, DocxContent, DocxEditInput, DocxMode, DocxReadInput, DocxWriteInput,
    PdfContent, PdfEditInput, PdfOperation, PdfPageImage, PdfReadInput, PdfWriteInput, RequestBody,
    ResponseBody, XlsxCell, XlsxContent, XlsxDates, XlsxEditInput, XlsxReadInput, XlsxSheetRows,
    XlsxValues, XlsxWriteInput,
};
use devagotchi_machine_engine::broker::Broker;

#[path = "../pdf_broker/mod.rs"]
mod pdf_broker;
use pdf_broker::{broker, png};

mod read_file;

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

// The Excel jobs, the same way (the documents plan's DOC3).

async fn read_xlsx(broker: &Broker, path: &str, range: Option<&str>) -> XlsxContent {
    let answer = broker
        .handle(RequestBody::XlsxRead(XlsxReadInput {
            path: path.into(),
            sheet: None,
            range: range.map(str::to_owned),
            offset: 0,
            length: 100,
            values: XlsxValues::Both,
            dates: XlsxDates::Iso,
            deadline_ms: 60_000,
        }))
        .await
        .unwrap();
    match answer {
        ResponseBody::Xlsx(content) => content,
        other => panic!("{}", other.kind()),
    }
}

fn edit_xlsx(path: &str, range: &str, value: f64, expected_sha256: Option<String>) -> RequestBody {
    RequestBody::XlsxEdit(XlsxEditInput {
        path: path.into(),
        range: range.into(),
        rows: vec![vec![Some(XlsxCell::Number(value))]],
        literal_strings: false,
        output_path: None,
        overwrite: false,
        expected_sha256,
        deadline_ms: 60_000,
    })
}

#[tokio::test]
async fn a_workbook_is_written_read_and_edited_through_the_broker_and_its_child() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    let made = written(
        broker
            .handle(RequestBody::XlsxWrite(XlsxWriteInput {
                path: "book.xlsx".into(),
                sheets: vec![
                    XlsxSheetRows {
                        name: "Totals".into(),
                        rows: vec![
                            vec![
                                Some(XlsxCell::Text("a".into())),
                                Some(XlsxCell::Number(2.0)),
                            ],
                            vec![
                                Some(XlsxCell::Text("b".into())),
                                Some(XlsxCell::Text("=B1*3".into())),
                            ],
                        ],
                    },
                    XlsxSheetRows {
                        name: "Notes".into(),
                        rows: vec![vec![Some(XlsxCell::Text("Καλημέρα, Привет".into()))]],
                    },
                ],
                source_path: None,
                literal_strings: false,
                overwrite: false,
                expected_sha256: None,
                deadline_ms: 60_000,
            }))
            .await
            .unwrap(),
    );
    assert!(made.created);
    assert_eq!(
        (made.sheets, made.cells, made.pages),
        (Some(2), Some(5), None)
    );
    let content = read_xlsx(&broker, "book.xlsx", None).await;
    assert_eq!(content.sha256, made.sha256);
    assert_eq!(content.sheet, "Totals");
    let order: Vec<_> = content.sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(order, ["Totals", "Notes"]);
    assert_eq!(content.formulas[0].formula, "=B1*3");
    assert_eq!(
        read_xlsx(&broker, "book.xlsx", Some("Notes")).await.rows,
        "\"Καλημέρα, Привет\""
    );

    // In place, guarded by what was read; a stale checksum changes nothing.
    let stale = broker
        .handle(edit_xlsx(
            "book.xlsx",
            "Totals!B1",
            5.0,
            Some("0".repeat(64)),
        ))
        .await
        .unwrap_err();
    assert_eq!(stale.code, "changed_since_read", "{stale}");
    let changed = written(
        broker
            .handle(edit_xlsx(
                "book.xlsx",
                "Totals!B1",
                5.0,
                Some(made.sha256.clone()),
            ))
            .await
            .unwrap(),
    );
    assert!(!changed.created);
    assert_eq!(changed.cells, Some(1));
    let after = read_xlsx(&broker, "book.xlsx", Some("Totals!A1:B1")).await;
    assert_eq!(after.rows, "a,5");
    assert_eq!(after.sha256, changed.sha256);

    // From a CSV file, into a new workbook; a damaged workbook is refused, never a crash.
    std::fs::write(workspace.join("rows.csv"), "id,name\n1,\"x, y\"\n").unwrap();
    let from_csv = written(
        broker
            .handle(RequestBody::XlsxWrite(XlsxWriteInput {
                path: "imported.xlsx".into(),
                sheets: vec![XlsxSheetRows {
                    name: "Imported".into(),
                    rows: Vec::new(),
                }],
                source_path: Some("rows.csv".into()),
                literal_strings: false,
                overwrite: false,
                expected_sha256: None,
                deadline_ms: 60_000,
            }))
            .await
            .unwrap(),
    );
    assert_eq!(from_csv.cells, Some(4));
    let imported = read_xlsx(&broker, "imported.xlsx", None).await;
    assert_eq!(
        (imported.sheet.as_str(), imported.rows.as_str()),
        ("Imported", "id,name\n1,\"x, y\"")
    );
    std::fs::write(workspace.join("broken.xlsx"), b"PK\x03\x04 not a workbook").unwrap();
    let damaged = broker
        .handle(RequestBody::XlsxRead(XlsxReadInput {
            path: "broken.xlsx".into(),
            sheet: None,
            range: None,
            offset: 0,
            length: 10,
            values: XlsxValues::Cached,
            dates: XlsxDates::Iso,
            deadline_ms: 60_000,
        }))
        .await
        .unwrap_err();
    assert_eq!(damaged.code, "document_damaged", "{damaged}");
}

// The Word jobs, the same way (the documents plan's DOC4).

async fn read_docx(broker: &Broker, path: &str, mode: DocxMode) -> DocxContent {
    let answer = broker
        .handle(RequestBody::DocxRead(DocxReadInput {
            path: path.into(),
            mode,
            part: "document".into(),
            offset: 0,
            length: 200,
            deadline_ms: 60_000,
        }))
        .await
        .unwrap();
    match answer {
        ResponseBody::Docx(content) => content,
        other => panic!("{}", other.kind()),
    }
}

fn edit_docx(path: &str, old: &str, new: &str, expected_sha256: Option<String>) -> RequestBody {
    RequestBody::DocxEdit(DocxEditInput {
        path: path.into(),
        part: "document".into(),
        old_xml: old.into(),
        new_xml: new.into(),
        expected_replacements: 1,
        output_path: None,
        overwrite: false,
        expected_sha256,
        deadline_ms: 60_000,
    })
}

#[tokio::test]
async fn a_word_document_is_written_read_and_edited_through_the_broker_and_its_child() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::write(workspace.join("chart.png"), png()).unwrap();
    let made = written(
        broker
            .handle(RequestBody::DocxWrite(DocxWriteInput {
                path: "report.docx".into(),
                markdown: Some(
                    "# Report\n\nΚαλημέρα, Привет.\n\n1. one\n2. two\n\n![chart](chart.png)\n"
                        .into(),
                ),
                source_path: None,
                title: Some("Report".into()),
                author: None,
                overwrite: false,
                expected_sha256: None,
                deadline_ms: 60_000,
            }))
            .await
            .unwrap(),
    );
    assert!(made.created);
    let outline = read_docx(&broker, "report.docx", DocxMode::Outline).await;
    assert_eq!(outline.sha256, made.sha256);
    assert_eq!(outline.outline[0].style.as_deref(), Some("Heading1"));
    assert_eq!(outline.outline[1].text, "Καλημέρα, Привет.");
    assert_eq!(outline.outline.last().unwrap().images, 1);
    let xml = read_docx(&broker, "report.docx", DocxMode::Xml).await;
    assert!(xml.lines.unwrap().contains(">Report</w:t>"));

    // In place, guarded by what was read; a stale checksum changes nothing.
    let old = "<w:t xml:space=\"preserve\">Report</w:t>";
    let new = "<w:t xml:space=\"preserve\">Summary</w:t>";
    let stale = broker
        .handle(edit_docx("report.docx", old, new, Some("0".repeat(64))))
        .await
        .unwrap_err();
    assert_eq!(stale.code, "changed_since_read", "{stale}");
    // A new_xml that would break the part is refused, and the file is as it was.
    let broken = broker
        .handle(edit_docx(
            "report.docx",
            old,
            "<w:t>Summary",
            Some(made.sha256.clone()),
        ))
        .await
        .unwrap_err();
    assert_eq!(broken.code, "document_damaged", "{broken}");
    let unchanged = read_docx(&broker, "report.docx", DocxMode::Outline).await;
    assert_eq!(unchanged.sha256, made.sha256);
    let changed = written(
        broker
            .handle(edit_docx(
                "report.docx",
                old,
                new,
                Some(made.sha256.clone()),
            ))
            .await
            .unwrap(),
    );
    assert!(!changed.created);
    assert_eq!(
        (changed.part.as_deref(), changed.replacements),
        (Some("document"), Some(1))
    );
    let after = read_docx(&broker, "report.docx", DocxMode::Text).await;
    assert!(after.lines.unwrap().starts_with("# Summary\n"));
    assert_eq!(after.sha256, changed.sha256);

    // A damaged document is refused, never a crash.
    std::fs::write(workspace.join("broken.docx"), b"PK\x03\x04 not a document").unwrap();
    let damaged = broker
        .handle(RequestBody::DocxRead(DocxReadInput {
            path: "broken.docx".into(),
            mode: DocxMode::Outline,
            part: "document".into(),
            offset: 0,
            length: 10,
            deadline_ms: 60_000,
        }))
        .await
        .unwrap_err();
    assert_eq!(damaged.code, "document_damaged", "{damaged}");
}
