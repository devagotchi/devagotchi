use devagotchi_contracts::{
    BridgeResult, DocxMode, MAX_XML_DEPTH, REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_LIMIT,
};

use super::*;
use crate::docx::edit::{Edit, Edited, edit};

fn edit_part(bytes: &[u8], part: &str, old: &str, new: &str) -> BridgeResult<Edited> {
    edit(
        bytes,
        &Edit {
            part: part.into(),
            old_xml: old.into(),
            new_xml: new.into(),
            expected_replacements: 1,
        },
    )
}

#[test]
fn an_edit_reads_back_and_changes_only_the_bytes_it_replaced() {
    let before = hand_made();
    let edited = edit_part(
        &before,
        "document",
        "<w:t>Report</w:t>",
        "<w:t>Summary</w:t>",
    )
    .unwrap();
    assert_eq!((edited.part.as_str(), edited.replacements), ("document", 1));
    // Every other byte of the part is the part's own: the CRLF after the declaration and the
    // line breaks between the blocks included.
    assert_eq!(
        part(&edited.bytes, "word/document.xml"),
        document_xml().replace("<w:t>Report</w:t>", "<w:t>Summary</w:t>")
    );
    let outline = read_all(&edited.bytes, DocxMode::Outline);
    assert_eq!(outline.outline[0].text, "Summary");
    assert_eq!(outline.outline[0].style.as_deref(), Some("Heading1"));
}

/// Lines copied from the view, indentation and all, go back as the part's own bytes.
#[test]
fn lines_copied_from_the_view_replace_whole_elements() {
    let before = hand_made();
    let view = read_all(&before, DocxMode::Xml).lines.unwrap();
    let start = view
        .find("    <w:p>\n      <w:r>\n        <w:t>Tail</w:t>")
        .unwrap();
    let end = start + view[start..].find("    </w:p>\n").unwrap() + "    </w:p>".len();
    let old = &view[start..end];
    let new =
        format!("{old}\n    <w:p>\n      <w:r>\n        <w:t>More</w:t>\n      </w:r>\n    </w:p>");
    let edited = edit_part(&before, "document", old, &new).unwrap();
    let tail = "<w:p><w:r><w:t>Tail</w:t></w:r></w:p>";
    assert_eq!(
        part(&edited.bytes, "word/document.xml"),
        document_xml().replace(
            tail,
            &format!("{tail}<w:p><w:r><w:t>More</w:t></w:r></w:p>")
        )
    );
}

#[test]
fn an_edit_keeps_untouched_styles_and_every_other_part_byte_for_byte() {
    let before = hand_made();
    let after = edit_part(&before, "document", "<w:t>Tail</w:t>", "<w:t>End</w:t>")
        .unwrap()
        .bytes;
    let mut original = zip::ZipArchive::new(std::io::Cursor::new(before.as_slice())).unwrap();
    let mut changed = zip::ZipArchive::new(std::io::Cursor::new(after.as_slice())).unwrap();
    let names = Package::open(&before).unwrap().names().unwrap();
    assert!(names.iter().any(|name| name == "word/styles.xml"));
    for name in &names {
        if name == "word/document.xml" {
            continue;
        }
        let raw = |archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>| {
            let file = archive.by_name(name).unwrap();
            let fields = (file.crc32(), file.compressed_size(), file.compression());
            let start = file.data_start().unwrap();
            (fields, start)
        };
        let ((before_fields, before_at), (after_fields, after_at)) =
            (raw(&mut original), raw(&mut changed));
        assert_eq!(before_fields, after_fields, "{name} changed");
        let size = before_fields.1 as usize;
        assert_eq!(
            before[before_at as usize..before_at as usize + size],
            after[after_at as usize..after_at as usize + size],
            "{name}'s compressed bytes changed"
        );
    }
    assert_eq!(part(&after, "word/styles.xml"), styles_xml());
    assert_eq!(names.len(), changed.len());
}

/// The Go bridge fell through to the headers and footers when the body had no match, so an
/// edit reached a part the reader never showed. Here an edit changes the one part it names.
#[test]
fn an_edit_reaches_only_the_part_it_names() {
    let before = hand_made();
    let refused = edit_part(&before, "document", "Confidential", "Public").unwrap_err();
    assert_eq!(
        code(refused, "occurs 0 times in the part document"),
        "edit_mismatch"
    );
    let edited = edit_part(&before, "header1", "Confidential", "Public").unwrap();
    assert_eq!(edited.part, "header1");
    let header = read(&edited.bytes, &ask(DocxMode::Text, "header1")).unwrap();
    assert_eq!(header.lines.as_deref(), Some("Public\n"));
    assert_eq!(part(&edited.bytes, "word/document.xml"), document_xml());
    let refused = edit_part(&before, "header9", "Confidential", "Public").unwrap_err();
    assert_eq!(refused.code, "invalid_request");
}

/// The Go bridge wrote whatever the replace made; a new_xml that breaks the part is refused,
/// and nothing is made.
#[test]
fn a_malformed_new_xml_refuses_document_damaged() {
    let before = hand_made();
    for new in [
        "<w:t>Broken",
        "<w:t>a</w:p>",
        "<w:t>a &nbsp; b</w:t>",
        "<w:t a=1>a</w:t>",
    ] {
        let refused = edit_part(&before, "document", "<w:t>Report</w:t>", new).unwrap_err();
        assert_eq!(
            code(refused, "nothing was changed"),
            REFUSAL_DOCUMENT_DAMAGED,
            "{new}"
        );
    }
}

#[test]
fn a_miss_names_the_closest_line_and_a_count_says_how_many() {
    let before = hand_made();
    let refused = edit_part(&before, "document", "<w:t>Reprot</w:t>", "<w:t>x</w:t>").unwrap_err();
    assert_eq!(code(refused, "<w:t>Report</w:t>"), "edit_mismatch");
    let refused = edit_part(&before, "document", "<w:t>Report</w:t >", "<w:t>x</w:t>").unwrap_err();
    assert_eq!(code(refused, "closest"), "edit_mismatch");
    let twice = edit(
        &before,
        &Edit {
            part: "document".into(),
            old_xml: "<w:r>".into(),
            new_xml: "<w:r>".into(),
            expected_replacements: 1,
        },
    )
    .unwrap_err();
    assert_eq!(code(twice, "not 1"), "edit_mismatch");
    let every = edit(
        &before,
        &Edit {
            part: "document".into(),
            old_xml: "<w:t>a</w:t>".into(),
            new_xml: "<w:t>A</w:t>".into(),
            expected_replacements: 1,
        },
    )
    .unwrap();
    assert_eq!(every.replacements, 1);
    for (old, count) in [("", 1), ("  \n ", 1), ("<w:t>a</w:t>", 0)] {
        let refused = edit(
            &before,
            &Edit {
                part: "document".into(),
                old_xml: old.into(),
                new_xml: "x".into(),
                expected_replacements: count,
            },
        )
        .unwrap_err();
        assert_eq!(refused.code, "invalid_request", "{old:?}");
    }
}

#[test]
fn an_edit_past_its_bounds_refuses_document_limit_naming_them() {
    let deep = MAX_XML_DEPTH as usize;
    let nested = format!("{}{}", "<w:x>".repeat(deep), "</w:x>".repeat(deep));
    let refused = edit_part(&hand_made(), "document", "<w:t>Report</w:t>", &nested).unwrap_err();
    assert_eq!(code(refused, "MAX_XML_DEPTH"), REFUSAL_DOCUMENT_LIMIT);
}

#[test]
fn a_damaged_document_refuses_an_edit_document_damaged() {
    let bytes = hand_made();
    for cut in [10, bytes.len() / 2, bytes.len() - 1] {
        let refused = edit_part(&bytes[..cut], "document", "Tail", "End").unwrap_err();
        assert_eq!(refused.code, REFUSAL_DOCUMENT_DAMAGED, "{refused}");
    }
    let broken = hand_made_with(&document_xml().replace("</w:tbl>", "</w:tr>"));
    let refused = edit_part(&broken, "document", "Tail", "End").unwrap_err();
    assert_eq!(refused.code, REFUSAL_DOCUMENT_DAMAGED);
}
