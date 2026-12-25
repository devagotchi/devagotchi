use devagotchi_contracts::{
    DocxBlockKind, DocxMode, MAX_DOCX_IMAGE_BYTES, MAX_MARKDOWN_DEPTH, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_FORMAT_UNSUPPORTED,
};

use super::*;
use crate::docx::xml::tokens;

/// A PNG's first bytes: the signature and a header saying `width` by `height`.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

fn write_with(
    markdown: &str,
    images: &[(String, Vec<u8>)],
) -> devagotchi_contracts::BridgeResult<Vec<u8>> {
    write(
        markdown,
        &Write {
            title: Some("Report <Q4> & \"more\""),
            author: Some("Ada"),
            images,
            today: TODAY,
        },
    )
    .map(|written| written.bytes)
}

#[test]
fn markdown_round_trips_through_word_with_its_structure() {
    let markdown = "# Title\n\n## Part ü Ωμέγα Кириллица\n\nText with *em*, `code`, ~~gone~~ and [a link](https://example.com/?a=1&b=2).\n\n3. third\n4. fourth\n   - inner\n\n```rust\nfn main() {\n\tprint!(\"<x>\");\n}\n```\n\n> quoted\n\n<!-- pagebreak -->\n\n| h1 | h2 |\n|:--|--:|\n| 1 | 2 |\n\n![a chart](chart.png)\n";
    let images = vec![("chart.png".to_owned(), png(1920, 1080))];
    let bytes = write_with(markdown, &images).unwrap();
    let outline = read_all(&bytes, DocxMode::Outline);
    let kinds: Vec<(DocxBlockKind, &str)> = outline
        .outline
        .iter()
        .map(|block| (block.kind, block.text.as_str()))
        .collect();
    assert_eq!(kinds[0], (DocxBlockKind::Heading, "Title"));
    assert_eq!(kinds[1], (DocxBlockKind::Heading, "Part ü Ωμέγα Кириллица"));
    assert_eq!(
        kinds[2],
        (
            DocxBlockKind::Paragraph,
            "Text with em, code, gone and a link."
        )
    );
    assert_eq!(kinds[3], (DocxBlockKind::ListItem, "third"));
    assert_eq!(kinds[4], (DocxBlockKind::ListItem, "fourth"));
    assert_eq!(kinds[5], (DocxBlockKind::ListItem, "inner"));
    assert_eq!(outline.outline[6].style.as_deref(), Some("Code"));
    assert_eq!(kinds[6].1, "fn main() {\n\tprint!(\"<x>\");\n}");
    assert_eq!(outline.outline[7].style.as_deref(), Some("Quote"));
    let table = outline
        .outline
        .iter()
        .find(|block| block.kind == DocxBlockKind::Table)
        .unwrap();
    assert_eq!(table.text, "| h1 | h2 |\n| 1 | 2 |");
    assert_eq!(outline.outline.last().unwrap().images, 1);
    let document = part(&bytes, "word/document.xml");
    // Real numbering: the numbered list starts at 3, the bullets one level in.
    let numbering = part(&bytes, "word/numbering.xml");
    assert!(
        numbering.contains("<w:startOverride w:val=\"3\"/>"),
        "{numbering}"
    );
    assert!(document.contains("<w:ilvl w:val=\"1\"/>"));
    assert!(document.contains("<w:br w:type=\"page\"/>"));
    assert!(document.contains("<w:tblHeader/>"));
    assert!(document.contains("<w:jc w:val=\"right\"/>"));
    // The image is embedded, scaled to the text's width (6.27 inches) with its proportions.
    let media = Package::open(&bytes)
        .unwrap()
        .read_part("word/media/image1.png")
        .unwrap()
        .unwrap();
    assert_eq!(media, images[0].1);
    assert!(
        document.contains("<wp:extent cx=\"5731510\" cy=\"3223974\"/>"),
        "{document}"
    );
    assert!(part(&bytes, "[Content_Types].xml").contains("Extension=\"png\""));
    let rels = part(&bytes, "word/_rels/document.xml.rels");
    assert!(rels.contains("Target=\"https://example.com/?a=1&amp;b=2\" TargetMode=\"External\""));
    let core = part(&bytes, "docProps/core.xml");
    assert!(core.contains("<dc:title>Report &lt;Q4&gt; &amp; &quot;more&quot;</dc:title>"));
    assert!(core.contains("2026-12-02T00:00:00Z"));
    // Every part is well-formed XML.
    let mut package = Package::open(&bytes).unwrap();
    for name in package.names().unwrap() {
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let text = String::from_utf8(package.read_part(&name).unwrap().unwrap()).unwrap();
            tokens(&text, &name).unwrap();
        }
    }
}

#[test]
fn headings_take_words_styles_and_text_that_is_not_xml_stays_text() {
    let bytes = written("# One\n\n###### Six\n\nA <b>tag</b> & an \u{1} control.\n");
    let outline = read_all(&bytes, DocxMode::Outline);
    assert_eq!(outline.outline[0].style.as_deref(), Some("Heading1"));
    assert_eq!(outline.outline[1].style.as_deref(), Some("Heading6"));
    assert_eq!(outline.outline[2].text, "A <b>tag</b> & an  control.");
    let styles = part(&bytes, "word/styles.xml");
    assert!(styles.contains("<w:name w:val=\"heading 6\"/>"));
    assert!(styles.contains("<w:outlineLvl w:val=\"5\"/>"));
}

#[test]
fn a_write_past_its_bounds_refuses_document_limit_naming_them() {
    let deep = format!("{}x\n", "> ".repeat(MAX_MARKDOWN_DEPTH + 1));
    let refused = write_with(&deep, &[]).unwrap_err();
    assert_eq!(code(refused, "MAX_MARKDOWN_DEPTH"), REFUSAL_DOCUMENT_LIMIT);
    let mut huge = png(10, 10);
    huge.resize(MAX_DOCX_IMAGE_BYTES as usize + 1, 0);
    let refused = write_with("![big](big.png)", &[("big.png".to_owned(), huge)]).unwrap_err();
    assert_eq!(
        code(refused, "MAX_DOCX_IMAGE_BYTES"),
        REFUSAL_DOCUMENT_LIMIT
    );
}

#[test]
fn an_image_that_is_not_one_refuses_and_names_it() {
    for bytes in [
        b"not an image".to_vec(),
        png(1, 1)[..12].to_vec(),
        vec![0xFF, 0xD8, 0xFF],
    ] {
        let refused =
            write_with("![x](x.png)", &[("x.png".to_owned(), bytes.clone())]).unwrap_err();
        assert_eq!(
            code(refused, "x.png"),
            REFUSAL_FORMAT_UNSUPPORTED,
            "{bytes:?}"
        );
    }
    // An image the job does not carry shows its alternative text.
    let bytes = written("![the alt](missing.png)");
    assert_eq!(
        read_all(&bytes, DocxMode::Outline).outline[0].text,
        "the alt"
    );
}
