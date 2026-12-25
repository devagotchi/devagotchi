//! The Word verbs, each with the canonical three (`.ai/machines/patterns/documents.md`): a round trip, a
//! bound one past its `MAX_*`, and damage that refuses `document_damaged` rather than
//! panicking; the Go bridge's docx test ported; and a test for each of its Word bugs (a
//! negative offset panicked, edits reached headers and footers the reader could not show,
//! nothing checked the XML after a replace, the outline index skipped empty paragraphs, field
//! codes and tracked deletions showed in the outline). Every document here is made by the
//! tests themselves: with this crate's writer, or zipped by hand from the parts below
//! (`services/machines/documents/fixtures/README.md`).

mod edit;
mod read;
mod write;

use std::io::Write as _;

use devagotchi_contracts::{BridgeError, DocxMode};

use super::read::{Ask, Reading, read};
use super::write::{Write, write};
use crate::package::Package;
use crate::pdf::world::Day;

pub(super) const TODAY: Day = Day {
    year: 2026,
    month: 12,
    day: 2,
};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A package of `parts`, zipped with deflate in the order given.
pub(super) fn zipped(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, text) in parts {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        out.start_file(*name, options).unwrap();
        out.write_all(text.as_bytes()).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// The body of the hand-made document: a heading, an empty paragraph, a paragraph with a
/// field (its code `PAGE`, its result `7`) and a tracked deletion (`gone`) beside an
/// insertion, a list item, a table and a last paragraph; whitespace between the blocks and a
/// CRLF after the declaration, as some writers leave them.
pub(super) fn document_xml() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<w:document xmlns:w=\"{W}\" xmlns:r=\"{R}\"><w:body>\n\
<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t>Report</w:t></w:r></w:p>\n\
<w:p/>\n\
<w:p><w:r><w:t xml:space=\"preserve\">Total: </w:t></w:r><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>7</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r><w:del w:id=\"1\" w:author=\"a\"><w:r><w:delText>gone</w:delText></w:r></w:del><w:ins w:id=\"2\" w:author=\"a\"><w:r><w:t xml:space=\"preserve\"> kept</w:t></w:r></w:ins></w:p>\n\
<w:p><w:pPr><w:pStyle w:val=\"ListParagraph\"/><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr><w:tabs><w:tab w:val=\"left\" w:pos=\"720\"/></w:tabs></w:pPr><w:r><w:t>first &amp; only</w:t></w:r></w:p>\n\
<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/></w:tblPr><w:tr><w:tc><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>b</w:t></w:r></w:p></w:tc></w:tr></w:tbl>\n\
<w:p><w:r><w:t>Tail</w:t></w:r></w:p>\n\
<w:sectPr><w:headerReference w:type=\"default\" r:id=\"rId8\"/><w:footerReference w:type=\"default\" r:id=\"rId9\"/></w:sectPr></w:body></w:document>"
    )
}

/// A style part with what an edit must keep byte for byte.
pub(super) fn styles_xml() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"{W}\"><w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:rPr><w:b/><w:color w:val=\"2F5496\"/></w:rPr></w:style></w:styles>"
    )
}

/// The hand-made document: [`document_xml`] with a header, a footer and [`styles_xml`].
pub(super) fn hand_made() -> Vec<u8> {
    hand_made_with(&document_xml())
}

/// The hand-made document with `document` as its body part.
pub(super) fn hand_made_with(document: &str) -> Vec<u8> {
    let types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>";
    let root = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>";
    let rels = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{R}/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId9\" Type=\"{R}/footer\" Target=\"footer1.xml\"/><Relationship Id=\"rId8\" Type=\"{R}/header\" Target=\"header1.xml\"/><Relationship Id=\"rId7\" Type=\"{R}/hyperlink\" Target=\"https://example.com/\" TargetMode=\"External\"/></Relationships>"
    );
    let header =
        format!("<w:hdr xmlns:w=\"{W}\"><w:p><w:r><w:t>Confidential</w:t></w:r></w:p></w:hdr>");
    let footer =
        format!("<w:ftr xmlns:w=\"{W}\"><w:p><w:r><w:t>Page footer</w:t></w:r></w:p></w:ftr>");
    zipped(&[
        ("[Content_Types].xml", types),
        ("_rels/.rels", root),
        ("word/document.xml", document),
        ("word/_rels/document.xml.rels", &rels),
        ("word/styles.xml", &styles_xml()),
        ("word/header1.xml", &header),
        ("word/footer1.xml", &footer),
    ])
}

/// A document written by this crate from `markdown`, with no images.
pub(super) fn written(markdown: &str) -> Vec<u8> {
    write(
        markdown,
        &Write {
            title: Some("T"),
            author: Some("A"),
            images: &[],
            today: TODAY,
        },
    )
    .unwrap()
    .bytes
}

/// A read of `part` in `mode`, from the start, 200 at most.
pub(super) fn ask(mode: DocxMode, part: &str) -> Ask {
    Ask {
        mode,
        part: part.to_owned(),
        offset: 0,
        length: 200,
    }
}

/// `bytes` read whole in `mode`.
pub(super) fn read_all(bytes: &[u8], mode: DocxMode) -> Reading {
    read(bytes, &ask(mode, "document")).unwrap()
}

/// The part `name` of the package `bytes`, as text.
pub(super) fn part(bytes: &[u8], name: &str) -> String {
    String::from_utf8(
        Package::open(bytes)
            .unwrap()
            .read_part(name)
            .unwrap()
            .unwrap(),
    )
    .unwrap()
}

/// The code of a refusal, with its message checked to name `named`.
pub(super) fn code(refused: BridgeError, named: &str) -> String {
    assert!(
        refused.message.contains(named),
        "{named} not in {:?}",
        refused.message
    );
    refused.code
}
