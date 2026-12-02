//! `read_file` on a PDF (DOC7): a window of pages, each shown as its text or as a page image,
//! whichever keeps what the page holds at the lower cost ([`super::glance`] decides for
//! `auto`). Lines repeated at the top or bottom of every text page (a running header, a page
//! number) are kept on the first page and dropped from the rest, with a note. The answer stays
//! within its byte budget: a page that does not fit is left for the next call, a first page's
//! text is cut, and a first page image that does not fit is drawn smaller.

use std::collections::BTreeSet;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_PDF_READ_PAGES, MAX_PDF_STREAM_BYTES, REFUSAL_DOCUMENT_DAMAGED,
    REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_DOCUMENT_LIMIT, ReadAs, ShownAs, text_tokens,
};
use serde::{Deserialize, Serialize};

use super::draw::{Picture, draw};
use super::glance::{glance, judge};
use super::{load, page_count};

/// Lines at each end of a page that may be a running header or footer.
const EDGE_LINES: usize = 2;
/// Fewest visual tokens a first page image is drawn down to before the answer gives up.
const MIN_IMAGE_TOKENS: u64 = 64;

/// What `read_file` asks of a PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The first page, counted from 0; negative from the end.
    pub offset: i64,
    /// Pages to show, 1..=`MAX_PDF_READ_PAGES`.
    pub length: u32,
    #[serde(rename = "as")]
    pub read_as: ReadAs,
    /// Most bytes of text and base64 the pages may take together.
    pub budget: usize,
    /// Most visual tokens one page image may cost.
    pub max_tokens: u64,
}

/// One page as shown; an image's bytes travel beside it ([`Shown::pictures`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub page: u32,
    #[serde(rename = "as")]
    pub shown_as: ShownAs,
    pub why: Option<String>,
    pub text: Option<String>,
    /// An image's type and size; its bytes are next in [`Shown::pictures`].
    pub image: Option<PageImage>,
    pub tokens: u64,
    pub truncated: bool,
}

/// A page image's type, size in pixels and length in bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageImage {
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
    pub bytes: usize,
}

/// What a PDF showed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shown {
    pub total_pages: u32,
    pub next_offset: Option<i64>,
    pub pages: Vec<Page>,
    pub notes: Vec<String>,
    /// The image pages' encoded bytes, one after another in page order.
    #[serde(skip)]
    pub pictures: Vec<u8>,
}

/// A page's text with every run of whitespace one space and every run of digits `#`: two
/// pages' running header or page number compare equal.
fn normal(line: &str) -> String {
    let mut out = String::new();
    let mut digits = false;
    for word in line.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
            digits = false;
        }
        for c in word.chars() {
            if c.is_ascii_digit() {
                if !digits {
                    out.push('#');
                }
                digits = true;
            } else {
                out.push(c);
                digits = false;
            }
        }
    }
    out
}

/// The indexes of the first and last [`EDGE_LINES`] non-empty lines of `lines`.
fn edges(lines: &[&str]) -> Vec<usize> {
    let filled: Vec<usize> = (0..lines.len())
        .filter(|&i| !lines[i].trim().is_empty())
        .collect();
    let mut at: BTreeSet<usize> = filled.iter().take(EDGE_LINES).copied().collect();
    at.extend(filled.iter().rev().take(EDGE_LINES));
    at.into_iter().collect()
}

/// Drops from every text after the first the edge lines that are at an edge of every text,
/// and answers those lines as the first text shows them.
pub fn drop_repeated(texts: &mut [&mut String]) -> Vec<String> {
    if texts.len() < 2 {
        return Vec::new();
    }
    let edge_set = |text: &str| -> BTreeSet<String> {
        let lines: Vec<&str> = text.lines().collect();
        edges(&lines)
            .into_iter()
            .map(|i| normal(lines[i]))
            .collect()
    };
    let mut common = edge_set(texts[0]);
    for text in texts.iter().skip(1) {
        let theirs = edge_set(text);
        common.retain(|line| theirs.contains(line));
    }
    common.remove("");
    if common.is_empty() {
        return Vec::new();
    }
    let first: Vec<&str> = texts[0].lines().collect();
    let named: Vec<String> = edges(&first)
        .into_iter()
        .filter(|&i| common.contains(&normal(first[i])))
        .map(|i| first[i].trim().to_owned())
        .collect();
    for text in texts.iter_mut().skip(1) {
        let lines: Vec<&str> = text.lines().collect();
        let dropped: BTreeSet<usize> = edges(&lines)
            .into_iter()
            .filter(|&i| common.contains(&normal(lines[i])))
            .collect();
        let kept: Vec<&str> = (0..lines.len())
            .filter(|i| !dropped.contains(i))
            .map(|i| lines[i])
            .collect();
        let mut joined = kept.join("\n");
        if !joined.is_empty() {
            joined.push('\n');
        }
        **text = joined;
    }
    named
}

fn base64_len(bytes: usize) -> usize {
    bytes.div_ceil(3) * 4
}

/// `text`, cut to at most `bytes` bytes at a character boundary.
fn cut(text: &mut String, bytes: usize) {
    let mut at = bytes.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    text.truncate(at);
}

/// The pages `ask` names of `bytes`, each as its text or its image.
pub fn show(bytes: &[u8], ask: Ask) -> BridgeResult<Shown> {
    if !(1..=MAX_PDF_READ_PAGES).contains(&ask.length) {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "line_count (pages) must be 1..={MAX_PDF_READ_PAGES} (MAX_PDF_READ_PAGES); it is {}",
                ask.length
            ),
        ));
    }
    let document = load(bytes)?;
    if document.is_encrypted() {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_ENCRYPTED,
            "the PDF is encrypted and does not open without a password",
        ));
    }
    let ids = document.get_pages();
    let total = page_count(&ids)?;
    let start = if ask.offset < 0 {
        i64::from(total).saturating_add(ask.offset).max(0)
    } else {
        ask.offset
    };
    let start = u32::try_from(start).unwrap_or(u32::MAX);
    let end = start.saturating_add(ask.length).min(total);
    // Each page's text and how `ask` shows it.
    let mut planned: Vec<(u32, String, Option<String>)> = Vec::new();
    let mut notes = Vec::new();
    for number in start.saturating_add(1)..=end {
        let (text, unreadable) = match document
            .extract_text_with_limit(&[number], MAX_PDF_STREAM_BYTES as usize)
        {
            Ok(text) => (text, None),
            Err(lopdf::Error::Decompress(error)) => {
                return Err(BridgeError::new(
                    REFUSAL_DOCUMENT_LIMIT,
                    format!(
                        "page {number}'s content inflates past {MAX_PDF_STREAM_BYTES} bytes (MAX_PDF_STREAM_BYTES): {error}"
                    ),
                ));
            }
            Err(error) => (String::new(), Some(error.to_string())),
        };
        let why = match ask.read_as {
            ReadAs::Text => {
                if let Some(error) = &unreadable {
                    notes.push(format!("page {number}'s text could not be read: {error}"));
                }
                None
            }
            ReadAs::Images => Some("as: images".to_owned()),
            ReadAs::Auto => match unreadable {
                Some(error) => Some(format!("its text could not be read: {error}")),
                None => judge(&text, &glance(&document, ids[&number])),
            },
        };
        planned.push((number, text, why));
    }
    drop(document);
    let mut texts: Vec<&mut String> = planned
        .iter_mut()
        .filter(|(_, _, why)| why.is_none())
        .map(|(_, text, _)| text)
        .collect();
    let repeated = drop_repeated(&mut texts);
    let mut shown = Shown {
        total_pages: total,
        next_offset: None,
        pages: Vec::new(),
        notes,
        pictures: Vec::new(),
    };
    if !repeated.is_empty() {
        let first = planned
            .iter()
            .find(|(_, _, why)| why.is_none())
            .map_or(0, |(number, _, _)| *number);
        let lines: Vec<String> = repeated.iter().map(|line| format!("{line:?}")).collect();
        shown.notes.push(format!(
            "lines repeated at the top or bottom of every text page here are shown on page {first} only: {}",
            lines.join(", ")
        ));
    }
    let pdf = if planned.iter().any(|(_, _, why)| why.is_some()) {
        Some(
            hayro::hayro_syntax::Pdf::new(bytes.to_vec()).map_err(|error| {
                BridgeError::new(
                    REFUSAL_DOCUMENT_DAMAGED,
                    format!("the PDF could not be drawn: {error:?}"),
                )
            })?,
        )
    } else {
        None
    };
    let pages = pdf.as_ref().map(|pdf| pdf.pages());
    let mut used = 0usize;
    for (number, mut text, why) in planned {
        let first = shown.pages.is_empty();
        let left = ask.budget.saturating_sub(used);
        let page = match (why, &pages) {
            (Some(why), Some(pages)) => {
                let drawable = pages.get(number as usize - 1).ok_or_else(|| {
                    BridgeError::new(
                        REFUSAL_DOCUMENT_DAMAGED,
                        format!("the PDF's page {number} could not be found to draw"),
                    )
                })?;
                let mut max_tokens = ask.max_tokens;
                let picture: Picture = loop {
                    let picture = draw(drawable, number, max_tokens)?;
                    if base64_len(picture.bytes.len()) <= left {
                        break picture;
                    }
                    if !first {
                        shown.next_offset = Some(i64::from(number - 1));
                        return Ok(shown);
                    }
                    // Three quarters of the width and height: about half the tokens.
                    max_tokens = max_tokens * 9 / 16;
                    if max_tokens < MIN_IMAGE_TOKENS {
                        return Err(BridgeError::new(
                            REFUSAL_DOCUMENT_LIMIT,
                            format!(
                                "page {number}'s image is larger than one answer holds ({} bytes) even at {MIN_IMAGE_TOKENS} visual tokens; read it with read_pdf's page_image",
                                ask.budget
                            ),
                        ));
                    }
                };
                used += base64_len(picture.bytes.len());
                let tokens = picture.tokens();
                let image = Some(PageImage {
                    mime_type: picture.mime_type.to_owned(),
                    width: picture.width,
                    height: picture.height,
                    bytes: picture.bytes.len(),
                });
                shown.pictures.extend_from_slice(&picture.bytes);
                Page {
                    page: number,
                    shown_as: ShownAs::Image,
                    why: Some(why),
                    text: None,
                    image,
                    tokens,
                    truncated: false,
                }
            }
            _ => {
                let size = serde_json::to_string(&text).map_or(text.len(), |json| json.len());
                let mut truncated = false;
                if size > left {
                    if !first {
                        shown.next_offset = Some(i64::from(number - 1));
                        return Ok(shown);
                    }
                    // Escaping can only lengthen text; cut to what fits once escaped.
                    let mut room = left;
                    while room > 0 {
                        cut(&mut text, room);
                        if serde_json::to_string(&text).map_or(text.len(), |json| json.len())
                            <= left
                        {
                            break;
                        }
                        room = room * 9 / 10;
                    }
                    truncated = true;
                }
                used += serde_json::to_string(&text).map_or(text.len(), |json| json.len());
                Page {
                    page: number,
                    shown_as: ShownAs::Text,
                    why: None,
                    tokens: text_tokens(&text),
                    text: Some(text),
                    image: None,
                    truncated,
                }
            }
        };
        shown.pages.push(page);
    }
    if end < total {
        shown.next_offset = Some(i64::from(end));
    }
    Ok(shown)
}
