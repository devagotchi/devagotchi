//! `write_docx`: a new Word document from markdown, through the block model the PDF writer
//! reads too (`crate::markdown`). The parts are WordprocessingML text written here and zipped
//! with deflate; no part library. The DOC4 spike measured `ooxmlsdk =0.15.0` against these
//! parts (documents plan, DOC4): its build and binary cost bought nothing a writer of five
//! fixed parts and one body needs.

mod body;
mod image;
mod package;

use std::borrow::Cow;
use std::io::{Cursor, Write as _};

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, REFUSAL_DOCUMENT_DAMAGED,
    REFUSAL_DOCUMENT_TOO_LARGE,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::markdown;
use crate::pdf::world::Day;

pub use image::{Format, sniff};

/// What a write needs besides the markdown: the document's properties, the images it shows
/// (by the path the markdown names, with their bytes) and today's date.
pub struct Write<'a> {
    pub title: Option<&'a str>,
    pub author: Option<&'a str>,
    pub images: &'a [(String, Vec<u8>)],
    pub today: Day,
}

/// A written document's bytes.
#[derive(Debug)]
pub struct Written {
    pub bytes: Vec<u8>,
}

/// `text` escaped for element text or an attribute value, with what XML 1.0 cannot carry (the
/// control characters but tab, line feed and carriage return) left out.
pub(crate) fn escape(text: &str) -> Cow<'_, str> {
    let allowed = |ch: char| ch >= ' ' || matches!(ch, '\t' | '\n' | '\r');
    if text.chars().all(allowed) {
        return quick_xml::escape::escape(text);
    }
    let kept: String = text.chars().filter(|ch| allowed(*ch)).collect();
    Cow::Owned(quick_xml::escape::escape(&kept).into_owned())
}

fn failed(error: impl std::fmt::Display) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_DAMAGED,
        format!("the new document could not be written: {error}"),
    )
}

/// `markdown` as a new Word document.
pub fn write(markdown: &str, ask: &Write<'_>) -> BridgeResult<Written> {
    let blocks = markdown::parse(markdown)?;
    let mut body = body::Body::new(ask.images, package::fixed_relationships());
    body.blocks(&blocks, None, 0)?;
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{}" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>{}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/></w:sectPr></w:body></w:document>"#,
        package::W,
        body.out
    );
    let formats: Vec<Format> = body.media.iter().map(|media| media.format).collect();
    let mut parts: Vec<(String, Cow<'_, [u8]>)> = vec![
        (
            "[Content_Types].xml".into(),
            Cow::Owned(package::content_types(&formats).into_bytes()),
        ),
        (
            "_rels/.rels".into(),
            Cow::Owned(package::package_relationships().into_bytes()),
        ),
        (
            "docProps/core.xml".into(),
            Cow::Owned(package::core(ask.title, ask.author, ask.today).into_bytes()),
        ),
        (
            "word/document.xml".into(),
            Cow::Owned(document.into_bytes()),
        ),
        (
            "word/_rels/document.xml.rels".into(),
            Cow::Owned(package::document_relationships(&body.relationships).into_bytes()),
        ),
        (
            "word/styles.xml".into(),
            Cow::Owned(package::styles().into_bytes()),
        ),
        (
            "word/numbering.xml".into(),
            Cow::Owned(package::numbering(&body.lists).into_bytes()),
        ),
        (
            "word/settings.xml".into(),
            Cow::Owned(package::settings().into_bytes()),
        ),
    ];
    for media in &body.media {
        parts.push((
            format!("word/media/{}", media.file),
            Cow::Borrowed(ask.images[media.index].1.as_slice()),
        ));
    }
    let modified = DateTime::from_date_and_time(
        u16::try_from(ask.today.year)
            .unwrap_or(1980)
            .clamp(1980, 2107),
        ask.today.month,
        ask.today.day,
        0,
        0,
        0,
    )
    .unwrap_or_default();
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in &parts {
        // An image is already compressed: stored, it costs nothing to read back.
        let method = if name.starts_with("word/media/") {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        let options = SimpleFileOptions::default()
            .compression_method(method)
            .last_modified_time(modified);
        out.start_file(name.as_str(), options).map_err(failed)?;
        out.write_all(bytes).map_err(failed)?;
    }
    let bytes = out.finish().map_err(failed)?.into_inner();
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the document would be {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                bytes.len()
            ),
        ));
    }
    Ok(Written { bytes })
}
