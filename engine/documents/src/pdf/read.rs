//! `read_pdf`: a PDF's text page by page (lopdf), its title, author and encryption, and one
//! page drawn as a PNG (hayro). Every bound is checked before the work it bounds: the file's
//! size, each stream's inflated size, the page count, the pages asked for and the answer's
//! text, and the image's size.

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_PAGE_IMAGE_HEIGHT, MAX_PAGE_IMAGE_WIDTH, MAX_PDF_READ_PAGES,
    MAX_PDF_STREAM_BYTES, MAX_PDF_TEXT_BYTES, MIN_PAGE_IMAGE_WIDTH, PdfPage,
    REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_RENDER_FAILED,
};
use serde::{Deserialize, Serialize};

use super::{load, page_count};

/// What a read asks for: the request's paging and metadata choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The first page, counted from 0; negative from the end.
    pub offset: i64,
    /// Pages to read.
    pub length: u32,
    pub include_metadata: bool,
}

/// What a read found (the broker adds the path, the checksum and the image it wrote).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    pub total_pages: u32,
    pub from: u32,
    pub to: u32,
    pub pages: Vec<PdfPage>,
    pub next_offset: Option<i64>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub encrypted: bool,
}

fn limit(message: String) -> BridgeError {
    BridgeError::new(REFUSAL_DOCUMENT_LIMIT, message)
}

/// The request's own bounds, checked before any file is read: `length` and the image width.
pub fn check(length: u32, image_width: Option<u32>) -> BridgeResult<()> {
    if !(1..=MAX_PDF_READ_PAGES).contains(&length) {
        return Err(limit(format!(
            "length must be 1..={MAX_PDF_READ_PAGES} (MAX_PDF_READ_PAGES); it is {length}"
        )));
    }
    if let Some(width) = image_width
        && !(MIN_PAGE_IMAGE_WIDTH..=MAX_PAGE_IMAGE_WIDTH).contains(&width)
    {
        return Err(limit(format!(
            "page_image.width must be {MIN_PAGE_IMAGE_WIDTH}..={MAX_PAGE_IMAGE_WIDTH} (MAX_PAGE_IMAGE_WIDTH); it is {width}"
        )));
    }
    Ok(())
}

/// The text of the pages `ask` names in `bytes`, with the document's metadata.
pub fn read(bytes: &[u8], ask: Ask) -> BridgeResult<Reading> {
    check(ask.length, None)?;
    let document = load(bytes)?;
    let encrypted = document.was_encrypted() || document.is_encrypted();
    if document.is_encrypted() {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_ENCRYPTED,
            "the PDF is encrypted and does not open without a password",
        ));
    }
    let pages = document.get_pages();
    let total = page_count(&pages)?;
    let start = if ask.offset < 0 {
        i64::from(total).saturating_add(ask.offset).max(0)
    } else {
        ask.offset
    };
    let start = u32::try_from(start).unwrap_or(u32::MAX);
    let mut reading = Reading {
        total_pages: total,
        from: 0,
        to: 0,
        pages: Vec::new(),
        next_offset: None,
        title: None,
        author: None,
        encrypted,
    };
    if ask.include_metadata {
        (reading.title, reading.author) = (info(&document, b"Title"), info(&document, b"Author"));
    }
    let end = start.saturating_add(ask.length).min(total);
    let mut used = 0usize;
    for index in start..end {
        let number = index + 1;
        let (mut text, unreadable) = match document
            .extract_text_with_limit(&[number], MAX_PDF_STREAM_BYTES as usize)
        {
            Ok(text) => (text, None),
            Err(lopdf::Error::Decompress(error)) => {
                return Err(limit(format!(
                    "page {number}'s content inflates past {MAX_PDF_STREAM_BYTES} bytes (MAX_PDF_STREAM_BYTES): {error}"
                )));
            }
            Err(error) => (String::new(), Some(error.to_string())),
        };
        let mut truncated = false;
        if used + text.len() > MAX_PDF_TEXT_BYTES {
            if !reading.pages.is_empty() {
                break;
            }
            let mut cut = MAX_PDF_TEXT_BYTES;
            while !text.is_char_boundary(cut) {
                cut -= 1;
            }
            text.truncate(cut);
            truncated = true;
        }
        used += text.len();
        reading.pages.push(PdfPage {
            page: number,
            text,
            truncated,
            unreadable,
        });
    }
    if let (Some(first), Some(last)) = (reading.pages.first(), reading.pages.last()) {
        reading.from = first.page;
        reading.to = last.page;
        if last.page < total {
            reading.next_offset = Some(i64::from(last.page));
        }
    }
    Ok(reading)
}

/// A string of the document's information dictionary, when it has one.
fn info(document: &lopdf::Document, key: &[u8]) -> Option<String> {
    let info = document.trailer.get(b"Info").ok()?;
    let info = match info {
        lopdf::Object::Reference(id) => document.get_dictionary(*id).ok()?,
        lopdf::Object::Dictionary(dictionary) => dictionary,
        _ => return None,
    };
    let value = info.get(key).ok()?;
    let (_, value) = document.dereference(value).ok()?;
    let text = lopdf::decode_text_string(value).ok()?;
    let text = text.trim_matches(char::from(0)).trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// A drawn page: the PNG's bytes and its size in pixels.
#[derive(Debug)]
pub struct Drawn {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Page `page` (counted from 1) of `bytes`, drawn `width` pixels wide on white, as a PNG; a
/// page taller than `MAX_PAGE_IMAGE_HEIGHT` at that width is drawn narrower.
pub fn page_image(bytes: &[u8], page: u32, width: u32) -> BridgeResult<Drawn> {
    check(1, Some(width))?;
    // lopdf first: it applies the same bounds (size, streams, pages) and refusals as `read`.
    let document = load(bytes)?;
    if document.is_encrypted() {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_ENCRYPTED,
            "the PDF is encrypted and does not open without a password",
        ));
    }
    let total = page_count(&document.get_pages())?;
    if page == 0 || page > total {
        return Err(BridgeError::new(
            "invalid_request",
            format!("page_image.page must be 1..={total}; it is {page}"),
        ));
    }
    drop(document);
    let pdf = hayro::hayro_syntax::Pdf::new(bytes.to_vec()).map_err(|error| {
        BridgeError::new(
            REFUSAL_DOCUMENT_DAMAGED,
            format!("the PDF could not be drawn: {error:?}"),
        )
    })?;
    let pages = pdf.pages();
    let drawn = pages.get(page as usize - 1).ok_or_else(|| {
        BridgeError::new(
            REFUSAL_DOCUMENT_DAMAGED,
            format!("the PDF's page {page} could not be found to draw"),
        )
    })?;
    let (points_wide, points_high) = drawn.render_dimensions();
    if !(points_wide > 0.0 && points_high > 0.0) {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_DAMAGED,
            format!("page {page} has no size to draw"),
        ));
    }
    // hayro truncates the scaled size to whole pixels; half a pixel more lands on the width
    // asked rather than one short of it (595.28 points at 300 / 595.28 is 299.99...).
    let scale = ((width as f32 + 0.5) / points_wide)
        .min((MAX_PAGE_IMAGE_HEIGHT as f32 + 0.5) / points_high);
    let settings = hayro::PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: hayro::vello_cpu::color::palette::css::WHITE,
    };
    let pixmap = hayro::render(
        drawn,
        &hayro::RenderCache::new(),
        &hayro::hayro_interpret::InterpreterSettings::default(),
        &hayro::RenderSettings::default(),
        &settings,
    );
    let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    let png = pixmap.into_png().map_err(|error| {
        BridgeError::new(
            REFUSAL_RENDER_FAILED,
            format!("page {page} could not be written as a PNG: {error}"),
        )
    })?;
    Ok(Drawn { png, width, height })
}

/// How many pages `bytes` holds, for `get_file_info` (DOC7).
pub fn pages(bytes: &[u8]) -> BridgeResult<u32> {
    let document = load(bytes)?;
    if document.is_encrypted() {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_ENCRYPTED,
            "the PDF is encrypted and does not open without a password",
        ));
    }
    page_count(&document.get_pages())
}
