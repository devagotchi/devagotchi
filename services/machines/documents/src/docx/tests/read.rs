use devagotchi_contracts::{
    DocxBlockKind, DocxMode, MAX_DOCX_READ_ITEMS, MAX_XML_DEPTH, REFUSAL_DOCUMENT_DAMAGED,
    REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_DOCUMENT_LIMIT, REFUSAL_FORMAT_UNSUPPORTED,
};

use super::*;

#[test]
fn a_written_document_reads_back_as_its_outline_its_text_and_its_xml() {
    let bytes = written(
        "# Title\n\nHello **bold** world.\n\n- one\n- two\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    );
    let outline = read_all(&bytes, DocxMode::Outline);
    assert_eq!(outline.parts, ["document"]);
    let shown: Vec<(u32, DocxBlockKind, Option<&str>, &str)> = outline
        .outline
        .iter()
        .map(|block| {
            (
                block.index,
                block.kind,
                block.style.as_deref(),
                block.text.as_str(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (0, DocxBlockKind::Heading, Some("Heading1"), "Title"),
            (1, DocxBlockKind::Paragraph, None, "Hello bold world."),
            (2, DocxBlockKind::ListItem, Some("ListParagraph"), "one"),
            (3, DocxBlockKind::ListItem, Some("ListParagraph"), "two"),
            (
                4,
                DocxBlockKind::Table,
                Some("TableGrid"),
                "| a | b |\n| 1 | 2 |"
            ),
        ]
    );
    assert_eq!(
        (outline.from, outline.total, outline.next_offset),
        (0, 5, None)
    );
    let text = read_all(&bytes, DocxMode::Text);
    assert_eq!(
        text.lines.as_deref(),
        Some("# Title\nHello bold world.\n- one\n- two\n| a | b |\n| 1 | 2 |\n")
    );
    let xml = read_all(&bytes, DocxMode::Xml);
    let lines = xml.lines.unwrap();
    assert!(
        lines.contains("\n        <w:t xml:space=\"preserve\">Title</w:t>\n"),
        "{lines}"
    );
    assert_eq!(xml.total as usize, lines.lines().count());
}

/// The Go bridge's docx test, ported: create, outline, a replace, and a miss.
#[test]
fn the_go_bridges_create_outline_replace_test_passes() {
    let bytes = written("# Title\n\nHello **bold** world.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n");
    let outline = read_all(&bytes, DocxMode::Outline);
    assert_eq!(outline.outline[0].style.as_deref(), Some("Heading1"));
    assert_eq!(outline.outline[0].text, "Title");
    assert!(outline.outline[2].text.contains("| 1 | 2 |"));
    let edit = |bytes: &[u8], old: &str, new: &str| {
        crate::docx::edit::edit(
            bytes,
            &crate::docx::edit::Edit {
                part: "document".into(),
                old_xml: old.into(),
                new_xml: new.into(),
                expected_replacements: 1,
            },
        )
    };
    let edited = edit(
        &bytes,
        "<w:t xml:space=\"preserve\">Title</w:t>",
        "<w:t xml:space=\"preserve\">New</w:t>",
    )
    .unwrap();
    let missed = edit(&edited.bytes, "nope", "x").unwrap_err();
    assert_eq!(missed.code, "edit_mismatch");
    let outline = read_all(&edited.bytes, DocxMode::Outline);
    assert_eq!(outline.outline[0].text, "New");
    assert_eq!(outline.outline[0].style.as_deref(), Some("Heading1"));
}

/// The Go bridge's outline counted only the paragraphs it printed, so after an empty one its
/// index no longer named the document's block.
#[test]
fn the_outline_index_counts_empty_paragraphs() {
    let outline = read_all(&hand_made(), DocxMode::Outline);
    let indexes: Vec<u32> = outline.outline.iter().map(|block| block.index).collect();
    assert_eq!(indexes, [0, 2, 3, 4, 5]);
    assert_eq!(outline.outline[3].kind, DocxBlockKind::Table);
    assert_eq!(outline.outline[4].text, "Tail");
}

/// The Go bridge printed a field's code beside its result, and deleted text as if it stood.
#[test]
fn field_codes_and_tracked_deletions_are_not_text() {
    let outline = read_all(&hand_made(), DocxMode::Outline);
    assert_eq!(outline.outline[1].text, "Total: 7 kept");
    assert_eq!(outline.outline[2].kind, DocxBlockKind::ListItem);
    assert_eq!(outline.outline[2].text, "first & only");
    let text = read_all(&hand_made(), DocxMode::Text).lines.unwrap();
    assert!(!text.contains("PAGE") && !text.contains("gone"), "{text}");
    assert!(text.starts_with("# Report\n\nTotal: 7 kept\n- first & only\n| a | b |\nTail\n"));
}

/// The Go bridge panicked on a negative offset.
#[test]
fn a_negative_offset_counts_from_the_end_and_never_panics() {
    let bytes = hand_made();
    let last = read(
        &bytes,
        &Ask {
            offset: -1,
            ..ask(DocxMode::Outline, "document")
        },
    )
    .unwrap();
    assert_eq!((last.from, last.outline.len()), (4, 1));
    assert_eq!(last.outline[0].text, "Tail");
    for offset in [i64::MIN, -1000, 1000, i64::MAX] {
        for mode in [DocxMode::Outline, DocxMode::Text, DocxMode::Xml] {
            let reading = read(
                &bytes,
                &Ask {
                    offset,
                    ..ask(mode, "document")
                },
            )
            .unwrap();
            assert!(reading.from <= reading.total, "{offset} {mode:?}");
        }
    }
    let windowed = read(
        &bytes,
        &Ask {
            offset: 1,
            length: 2,
            ..ask(DocxMode::Outline, "document")
        },
    )
    .unwrap();
    assert_eq!(windowed.outline.len(), 2);
    assert_eq!(windowed.next_offset, Some(3));
}

/// The reader shows every part an edit can change: the body, each header and each footer.
#[test]
fn headers_and_footers_are_parts_of_their_own() {
    let bytes = hand_made();
    let reading = read_all(&bytes, DocxMode::Outline);
    assert_eq!(reading.parts, ["document", "header1", "footer1"]);
    let header = read(&bytes, &ask(DocxMode::Text, "header1")).unwrap();
    assert_eq!(header.lines.as_deref(), Some("Confidential\n"));
    let footer = read(&bytes, &ask(DocxMode::Outline, "footer1")).unwrap();
    assert_eq!(footer.outline[0].text, "Page footer");
    let refused = read(&bytes, &ask(DocxMode::Text, "header2")).unwrap_err();
    assert_eq!(
        code(refused, "document, header1, footer1"),
        "invalid_request"
    );
}

#[test]
fn a_read_past_its_bounds_refuses_document_limit_naming_them() {
    let bytes = hand_made();
    for length in [0, MAX_DOCX_READ_ITEMS + 1] {
        let refused = read(
            &bytes,
            &Ask {
                length,
                ..ask(DocxMode::Outline, "document")
            },
        )
        .unwrap_err();
        assert_eq!(code(refused, "MAX_DOCX_READ_ITEMS"), REFUSAL_DOCUMENT_LIMIT);
    }
    let deep = MAX_XML_DEPTH as usize + 1;
    let nested = format!(
        "<w:document xmlns:w=\"{W}\"><w:body>{}{}</w:body></w:document>",
        "<w:x>".repeat(deep),
        "</w:x>".repeat(deep)
    );
    for mode in [DocxMode::Outline, DocxMode::Xml] {
        let refused = read(&hand_made_with(&nested), &ask(mode, "document")).unwrap_err();
        assert_eq!(code(refused, "MAX_XML_DEPTH"), REFUSAL_DOCUMENT_LIMIT);
    }
}

#[test]
fn a_damaged_document_refuses_document_damaged_never_panics() {
    let bytes = hand_made();
    for cut in [10, bytes.len() / 2, bytes.len() - 1] {
        let refused = read(&bytes[..cut], &ask(DocxMode::Outline, "document")).unwrap_err();
        assert_eq!(refused.code, REFUSAL_DOCUMENT_DAMAGED, "{refused}");
    }
    let broken = document_xml().replace("</w:tbl>", "</w:tr>");
    for mode in [DocxMode::Outline, DocxMode::Text, DocxMode::Xml] {
        let refused = read(&hand_made_with(&broken), &ask(mode, "document")).unwrap_err();
        assert_eq!(refused.code, REFUSAL_DOCUMENT_DAMAGED, "{refused}");
    }
    let unknown = document_xml().replace("&amp;", "&nbsp;");
    let refused = read(&hand_made_with(&unknown), &ask(DocxMode::Text, "document")).unwrap_err();
    assert_eq!(code(refused, "&nbsp;"), REFUSAL_DOCUMENT_DAMAGED);
    // No main document: not a Word package.
    let workbook = zipped(&[("_rels/.rels", "<Relationships xmlns=\"x\"/>")]);
    let refused = read(&workbook, &ask(DocxMode::Outline, "document")).unwrap_err();
    assert_eq!(refused.code, REFUSAL_DOCUMENT_DAMAGED);
}

#[test]
fn a_legacy_or_encrypted_document_is_named_as_such() {
    let mut compound = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    compound.extend([0u8; 64]);
    let refused = read(&compound, &ask(DocxMode::Outline, "document")).unwrap_err();
    assert_eq!(code(refused, ".doc"), REFUSAL_FORMAT_UNSUPPORTED);
    compound.extend("EncryptedPackage".encode_utf16().flat_map(u16::to_le_bytes));
    let refused = read(&compound, &ask(DocxMode::Outline, "document")).unwrap_err();
    assert_eq!(refused.code, REFUSAL_DOCUMENT_ENCRYPTED);
}
