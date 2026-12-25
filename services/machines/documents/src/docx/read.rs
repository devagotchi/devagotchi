//! `read_docx`: one part of a document as an outline, as text, or as the XML view an edit
//! matches, a window of blocks or lines at a time under `MAX_DOCX_TEXT_BYTES`.

use devagotchi_contracts::{
    BridgeError, BridgeResult, DocxBlock, DocxBlockKind, DocxMode, MAX_DOCX_READ_ITEMS,
    MAX_DOCX_TEXT_BYTES, REFUSAL_DOCUMENT_LIMIT,
};
use serde::{Deserialize, Serialize};

use super::blocks::{Found, blocks};
use super::parts::{self, parts};
use super::view::View;
use super::xml::tokens;
use crate::package::Package;

/// What a read asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    pub mode: DocxMode,
    pub part: String,
    pub offset: i64,
    pub length: u32,
}

/// What a read found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    pub part: String,
    pub parts: Vec<String>,
    pub mode: DocxMode,
    pub outline: Vec<DocxBlock>,
    pub lines: Option<String>,
    pub from: u32,
    pub total: u32,
    pub next_offset: Option<i64>,
    pub truncated: bool,
}

/// `length` within 1..=`MAX_DOCX_READ_ITEMS`, checked before any file is read.
pub fn check(length: u32) -> BridgeResult<()> {
    if length == 0 || length > MAX_DOCX_READ_ITEMS {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "length is {length}; a read takes 1 to {MAX_DOCX_READ_ITEMS} blocks or lines (MAX_DOCX_READ_ITEMS)"
            ),
        ));
    }
    Ok(())
}

/// Where a window of `length` from `offset` starts among `total`: a negative offset counts
/// from the end, and one past either end is clamped, never a panic (the Go bridge panicked on
/// a negative offset).
fn first(offset: i64, total: usize) -> usize {
    if offset < 0 {
        total.saturating_sub(usize::try_from(offset.unsigned_abs()).unwrap_or(usize::MAX))
    } else {
        usize::try_from(offset).unwrap_or(usize::MAX).min(total)
    }
}

/// `text` cut to at most `bytes`, at a character's edge.
fn cut(text: &str, bytes: usize) -> &str {
    let mut end = bytes.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The window of `items` the ask reads, each measured by `size`, kept under
/// `MAX_DOCX_TEXT_BYTES`: the window's first item, its end, and whether that item was cut.
fn window<T>(items: &[T], ask: &Ask, size: impl Fn(&T) -> usize) -> (usize, usize, bool) {
    let from = first(ask.offset, items.len());
    let mut used = 0;
    let mut end = from;
    let mut truncated = false;
    while end < items.len() && end - from < ask.length as usize {
        let next = size(&items[end]);
        if used + next > MAX_DOCX_TEXT_BYTES {
            // The first item alone passes the bound: it is cut, and the reading goes past it.
            truncated = end == from;
            end += usize::from(truncated);
            break;
        }
        used += next;
        end += 1;
    }
    (from, end, truncated)
}

/// The text mode's lines of `blocks`: headings after `#`s, list items after `- `, a table a
/// row a line, an empty paragraph an empty line.
fn text_lines(blocks: &[Found]) -> Vec<String> {
    let mut lines = Vec::new();
    for block in blocks {
        let images = " [image]".repeat(block.images as usize);
        let text = match block.kind {
            DocxBlockKind::Heading => {
                format!("{} {}{images}", "#".repeat(block.level.into()), block.text)
            }
            DocxBlockKind::ListItem => format!("- {}{images}", block.text),
            _ => format!("{}{images}", block.text),
        };
        lines.extend(text.split('\n').map(|line| format!("{line}\n")));
    }
    lines
}

/// `bytes`, a Word document, read as `ask` says.
pub fn read(bytes: &[u8], ask: &Ask) -> BridgeResult<Reading> {
    check(ask.length)?;
    super::admit(bytes)?;
    let mut package = Package::open(bytes)?;
    let all = parts(&mut package)?;
    let part = parts::named(&all, &ask.part)?.clone();
    let xml = parts::read(&mut package, &part)?;
    let mut reading = Reading {
        part: part.short.clone(),
        parts: all.iter().map(|part| part.short.clone()).collect(),
        mode: ask.mode,
        outline: Vec::new(),
        lines: None,
        from: 0,
        total: 0,
        next_offset: None,
        truncated: false,
    };
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let lines: Vec<String> = match ask.mode {
        DocxMode::Outline => {
            tokens(&xml, &part.name)?;
            let found: Vec<Found> = blocks(&xml, &part.name)?
                .into_iter()
                .filter(|block| !(block.text.is_empty() && block.images == 0))
                .collect();
            let all_blocks = found.len();
            let (from, end, truncated) = window(&found, ask, |block| block.text.len() + 64);
            reading.outline = found[from..end]
                .iter()
                .map(|block| DocxBlock {
                    index: block.index,
                    kind: block.kind,
                    style: block.style.clone(),
                    text: if truncated {
                        cut(&block.text, MAX_DOCX_TEXT_BYTES).to_owned()
                    } else {
                        block.text.clone()
                    },
                    images: block.images,
                })
                .collect();
            reading.from = count(from);
            reading.total = count(all_blocks);
            reading.truncated = truncated;
            reading.next_offset = (end < all_blocks).then_some(end as i64);
            return Ok(reading);
        }
        DocxMode::Text => {
            tokens(&xml, &part.name)?;
            text_lines(&blocks(&xml, &part.name)?)
        }
        DocxMode::Xml => View::of(&xml, &part.name)?
            .lines()
            .map(str::to_owned)
            .collect(),
    };
    let (from, end, truncated) = window(&lines, ask, String::len);
    let mut shown = String::new();
    for line in &lines[from..end] {
        shown.push_str(if truncated {
            cut(line, MAX_DOCX_TEXT_BYTES)
        } else {
            line
        });
    }
    reading.lines = Some(shown);
    reading.from = count(from);
    reading.total = count(lines.len());
    reading.truncated = truncated;
    reading.next_offset = (end < lines.len()).then_some(end as i64);
    Ok(reading)
}

/// The body's paragraphs (with text or an image; headings and list items count) and tables,
/// for `get_file_info` (DOC7).
pub fn counts(bytes: &[u8]) -> BridgeResult<(u32, u32)> {
    super::admit(bytes)?;
    let mut package = Package::open(bytes)?;
    let all = parts(&mut package)?;
    let part = parts::named(&all, "document")?.clone();
    let xml = parts::read(&mut package, &part)?;
    tokens(&xml, &part.name)?;
    let (mut paragraphs, mut tables) = (0u32, 0u32);
    for block in blocks(&xml, &part.name)? {
        match block.kind {
            DocxBlockKind::Table => tables = tables.saturating_add(1),
            DocxBlockKind::Paragraph | DocxBlockKind::Heading | DocxBlockKind::ListItem
                if !(block.text.is_empty() && block.images == 0) =>
            {
                paragraphs = paragraphs.saturating_add(1);
            }
            _ => {}
        }
    }
    Ok((paragraphs, tables))
}
