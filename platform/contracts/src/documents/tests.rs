use super::*;

#[test]
fn the_serde_defaults_are_the_named_defaults() {
    assert_eq!(default_render_deadline_ms(), DEFAULT_RENDER_DEADLINE_MS);
    assert_eq!(default_render_memory_mib(), DEFAULT_RENDER_MEMORY_MIB);
}

#[test]
fn a_document_at_the_size_bound_fits_its_child_several_times_over() {
    let memory = DEFAULT_RENDER_MEMORY_MIB * 1024 * 1024;
    assert!(MAX_DOCUMENT_BYTES * 8 <= memory, "room for the parser");
    // The smallest memory an operator may set still holds the largest document twice.
    assert!(MAX_DOCUMENT_BYTES * 2 <= MIN_RENDER_MEMORY_MIB * 1024 * 1024);
}

#[test]
fn a_held_document_request_never_outlasts_the_longest_deadline() {
    assert_eq!(MAX_RENDER_DEADLINE_MS, 120_000);
    assert!(DEFAULT_RENDER_DEADLINE_MS * 2 <= MAX_RENDER_DEADLINE_MS);
}

#[test]
fn every_shared_refusal_code_is_distinct_snake_case() {
    let codes = [
        REFUSAL_DOCUMENT_TOO_LARGE,
        REFUSAL_DOCUMENT_DAMAGED,
        REFUSAL_DOCUMENT_ENCRYPTED,
        REFUSAL_DOCUMENT_LIMIT,
        REFUSAL_FORMAT_UNSUPPORTED,
        REFUSAL_RENDER_FAILED,
        REFUSAL_RENDER_TIMEOUT,
        REFUSAL_FONTS_MISSING,
        REFUSAL_FONTS_DAMAGED,
    ];
    for code in codes {
        assert!(
            code.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "{code}"
        );
    }
    let mut unique = codes.to_vec();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), codes.len());
}

fn request(json: serde_json::Value) -> crate::RequestBody {
    serde_json::from_value(json).unwrap()
}

#[test]
fn a_pdf_request_holds_for_its_deadline_and_names_its_file() {
    let read = request(serde_json::json!({"method": "pdf_read", "params": {"path": "a.pdf"}}));
    assert_eq!(
        read.held_for(),
        std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
    );
    assert_eq!(read.target(), "a.pdf");
    assert!(read.caller().is_none());
    let crate::RequestBody::PdfRead(input) = &read else {
        panic!("{read:?}")
    };
    assert_eq!(input.offset, 0);
    assert_eq!(input.length, DEFAULT_PDF_READ_PAGES);
    assert!(input.include_metadata);
    // A deadline past the bound holds no longer than the bound; one under it, no shorter
    // than the least a child needs.
    let long = request(serde_json::json!({"method": "pdf_write",
        "params": {"path": "b.pdf", "markdown": "# B", "deadline_ms": u64::MAX}}));
    assert_eq!(
        long.held_for(),
        std::time::Duration::from_millis(MAX_RENDER_DEADLINE_MS)
    );
    let short = request(serde_json::json!({"method": "pdf_edit",
        "params": {"path": "c.pdf", "output_path": "d.pdf", "operations": [], "deadline_ms": 1}}));
    assert_eq!(
        short.held_for(),
        std::time::Duration::from_millis(MIN_RENDER_DEADLINE_MS)
    );
    assert_eq!(short.target(), "c.pdf -> d.pdf");
}

#[test]
fn a_pdf_request_refuses_an_unknown_field_and_round_trips() {
    for (method, params) in [
        ("pdf_read", serde_json::json!({"path": "a.pdf", "pages": 3})),
        (
            "pdf_write",
            serde_json::json!({"path": "a.pdf", "content": "x"}),
        ),
        (
            "pdf_edit",
            serde_json::json!({"path": "a.pdf", "operations": [{"op": "delete", "pages": [1], "all": true}]}),
        ),
    ] {
        let refused = serde_json::from_value::<crate::RequestBody>(
            serde_json::json!({"method": method, "params": params}),
        );
        assert!(refused.is_err(), "{method} accepted an unknown field");
    }
    let edit = serde_json::json!({"method": "pdf_edit", "params": {"path": "a.pdf", "operations": [
        {"op": "delete", "pages": [2]},
        {"op": "insert", "at": 1, "markdown": "# New"},
        {"op": "rotate", "pages": [1], "degrees": 90},
        {"op": "merge", "source_path": "b.pdf"}
    ], "deadline_ms": 5000}});
    let parsed = request(edit.clone());
    assert_eq!(serde_json::to_value(&parsed).unwrap(), edit);
}

#[test]
fn every_document_refusal_says_what_to_do_next() {
    let next = |code: &str| DocumentRefusal::of(crate::BridgeError::new(code, "no")).next;
    for code in [
        REFUSAL_DOCUMENT_TOO_LARGE,
        REFUSAL_DOCUMENT_DAMAGED,
        REFUSAL_DOCUMENT_ENCRYPTED,
        REFUSAL_DOCUMENT_LIMIT,
        REFUSAL_FORMAT_UNSUPPORTED,
        REFUSAL_RENDER_FAILED,
        REFUSAL_RENDER_TIMEOUT,
        REFUSAL_FONTS_MISSING,
        REFUSAL_FONTS_DAMAGED,
        crate::REFUSAL_FILE_BUSY,
    ] {
        assert!(next(code).is_some_and(|n| !n.is_empty()), "{code}");
    }
    // A refusal the family does not own keeps its code and message and adds nothing.
    let other = DocumentRefusal::of(crate::BridgeError::new("path_not_found", "gone"));
    assert_eq!(
        (other.code.as_str(), other.message.as_str()),
        ("path_not_found", "gone")
    );
    assert!(other.next.is_none());
}

#[test]
fn an_excel_request_holds_for_its_deadline_names_its_file_and_round_trips() {
    let read = request(serde_json::json!({"method": "xlsx_read", "params": {"path": "a.xlsx"}}));
    assert_eq!(
        read.held_for(),
        std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
    );
    assert_eq!(read.target(), "a.xlsx");
    let crate::RequestBody::XlsxRead(input) = &read else {
        panic!("{read:?}")
    };
    assert_eq!((input.offset, input.length), (0, DEFAULT_XLSX_READ_ROWS));
    assert_eq!(
        (input.values, input.dates),
        (XlsxValues::Cached, XlsxDates::Iso)
    );
    let edit = serde_json::json!({"method": "xlsx_edit", "params": {"path": "a.xlsx",
        "range": "'My sheet'!B2", "rows": [[1.5, "text", null, true, "=A1*2"]],
        "output_path": "b.xlsx", "deadline_ms": 5000}});
    let parsed = request(edit.clone());
    assert_eq!(parsed.target(), "a.xlsx -> b.xlsx");
    let crate::RequestBody::XlsxEdit(input) = &parsed else {
        panic!("{parsed:?}")
    };
    assert_eq!(
        input.rows[0],
        [
            Some(XlsxCell::Number(1.5)),
            Some(XlsxCell::Text("text".into())),
            None,
            Some(XlsxCell::Bool(true)),
            Some(XlsxCell::Text("=A1*2".into())),
        ]
    );
    assert_eq!(serde_json::to_value(&parsed).unwrap(), edit);
    for (method, params) in [
        (
            "xlsx_read",
            serde_json::json!({"path": "a.xlsx", "sheets": "all"}),
        ),
        (
            "xlsx_write",
            serde_json::json!({"path": "a.xlsx", "sheets": [{"name": "S", "cols": 2}]}),
        ),
        (
            "xlsx_edit",
            serde_json::json!({"path": "a.xlsx", "rows": [[1]]}),
        ),
        (
            "xlsx_read",
            serde_json::json!({"path": "a.xlsx", "values": "computed"}),
        ),
    ] {
        let refused = serde_json::from_value::<crate::RequestBody>(
            serde_json::json!({"method": method, "params": params}),
        );
        assert!(refused.is_err(), "{method} accepted {params}");
    }
}

#[test]
fn a_word_request_holds_for_its_deadline_names_its_file_and_round_trips() {
    let read = request(serde_json::json!({"method": "docx_read", "params": {"path": "a.docx"}}));
    assert_eq!(
        read.held_for(),
        std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
    );
    assert_eq!(read.target(), "a.docx");
    let crate::RequestBody::DocxRead(input) = &read else {
        panic!("{read:?}")
    };
    assert_eq!(
        (input.mode, input.part.as_str(), input.offset, input.length),
        (DocxMode::Outline, "document", 0, DEFAULT_DOCX_READ_ITEMS)
    );
    let edit = serde_json::json!({"method": "docx_edit", "params": {"path": "a.docx",
        "part": "footer1", "old_xml": "<w:t>a</w:t>", "new_xml": "<w:t>b</w:t>",
        "expected_replacements": 2, "output_path": "b.docx", "deadline_ms": 5000}});
    let parsed = request(edit.clone());
    assert_eq!(parsed.target(), "a.docx -> b.docx");
    assert_eq!(serde_json::to_value(&parsed).unwrap(), edit);
    let crate::RequestBody::DocxEdit(input) = request(serde_json::json!({"method": "docx_edit",
        "params": {"path": "a.docx", "old_xml": "x", "new_xml": "y"}}))
    else {
        panic!("not an edit")
    };
    assert_eq!(
        (input.part.as_str(), input.expected_replacements),
        ("document", 1)
    );
    for (method, params) in [
        (
            "docx_read",
            serde_json::json!({"path": "a.docx", "mode": "html"}),
        ),
        (
            "docx_write",
            serde_json::json!({"path": "a.docx", "content": "# a"}),
        ),
        (
            "docx_edit",
            serde_json::json!({"path": "a.docx", "old_xml": "x"}),
        ),
    ] {
        let refused = serde_json::from_value::<crate::RequestBody>(
            serde_json::json!({"method": method, "params": params}),
        );
        assert!(refused.is_err(), "{method} accepted {params}");
    }
}

#[test]
fn visual_tokens_are_the_formula_and_text_tokens_a_quarter_of_the_characters() {
    // ⌈w/28⌉ × ⌈h/28⌉: one token per started 28 by 28 patch.
    assert_eq!(visual_tokens(28, 28), 1);
    assert_eq!(visual_tokens(29, 28), 2);
    assert_eq!(visual_tokens(924, 1308), 33 * 47);
    assert!(visual_tokens(924, 1308) <= MAX_VISUAL_TOKENS);
    assert_eq!(visual_tokens(1568, 1568), 56 * 56);
    assert_eq!(text_tokens(""), 0);
    assert_eq!(text_tokens("abcde"), 2);
    // Characters, not bytes: Greek is two bytes a letter.
    assert_eq!(text_tokens("αβγδ"), 1);
}

#[test]
fn a_document_is_known_by_its_extension_in_any_case_and_nothing_else_is() {
    assert_eq!(DocumentFormat::of("/w/a.pdf"), Some(DocumentFormat::Pdf));
    assert_eq!(
        DocumentFormat::of(r"C:\w\B.XLSX"),
        Some(DocumentFormat::Xlsx)
    );
    assert_eq!(DocumentFormat::of("~/c.Docx"), Some(DocumentFormat::Docx));
    for other in [
        "/w/a.txt",
        "/w/pdf",
        "/w.pdf/notes",
        r"C:\w.docx\a",
        "/w/a.xlsm",
        "x",
    ] {
        assert_eq!(DocumentFormat::of(other), None, "{other}");
    }
}
