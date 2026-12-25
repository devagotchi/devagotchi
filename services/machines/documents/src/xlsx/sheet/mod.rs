//! One worksheet part (`xl/worksheets/sheetN.xml`) as an edit sees it: where its rows and
//! cells sit in the bytes, and the part rewritten with new values in some cells. Everything
//! the edit does not touch is copied as it was, byte for byte: other rows, the cells beside
//! the written ones, and every element outside `<sheetData>` except `<dimension>`, which is
//! made to cover the cells the part now holds (the Go bridge left it as it was).

use std::collections::HashMap;

use super::reference::Area;

mod layout;
mod patch;

pub(crate) use layout::layout;
pub(crate) use patch::{Writing, patch};

/// A cell as the part holds it.
struct Stored {
    col: u32,
    start: usize,
    end: usize,
    /// It names its own place (`r="B2"`).
    explicit: bool,
    style: Option<String>,
    /// It holds a shared string (`t="s"`).
    shared: bool,
    /// The formula range it anchors (`<f ref="...">`): shared, array or data table.
    anchors: Option<(String, Area)>,
}

/// A row as the part holds it.
struct Row {
    /// Counted from 0.
    number: u32,
    start: usize,
    /// Where its start tag ends.
    open_end: usize,
    end: usize,
    /// `<row .../>`.
    empty: bool,
    explicit: bool,
    /// The style its new cells take (`s`, with `customFormat="1"`).
    style: Option<String>,
    cells: Vec<Stored>,
}

/// Where a worksheet part's pieces are.
pub(crate) struct Layout {
    /// The namespace prefix of `<sheetData>` (`x:` or nothing), for the elements made.
    prefix: String,
    /// The `<dimension>` element's bytes.
    dimension: Option<(usize, usize)>,
    /// Where a `<dimension>` goes when there is none: after `<sheetPr>`, else first.
    dimension_at: usize,
    /// `<sheetData>`'s content (between its tags), or the span of `<sheetData/>`.
    data: (usize, usize),
    data_empty: bool,
    /// Column styles: first and last column (from 0) and the style.
    columns: Vec<(u32, u32, String)>,
    rows: Vec<Row>,
}

/// Shared strings an edit adds, or none when the workbook keeps none (cells then hold their
/// text inline, so no part is added).
pub(crate) enum Strings {
    Shared {
        /// `<si>` entries the part already holds.
        existing: usize,
        added: Vec<String>,
        index: HashMap<String, usize>,
        /// References added to and removed from the part's `count`.
        referenced: u64,
        released: u64,
    },
    Inline,
}

impl Strings {
    fn put(&mut self, text: &str) -> Option<usize> {
        match self {
            Strings::Shared {
                existing,
                added,
                index,
                referenced,
                ..
            } => {
                *referenced += 1;
                if let Some(at) = index.get(text) {
                    return Some(*at);
                }
                let at = *existing + added.len();
                added.push(text.to_owned());
                index.insert(text.to_owned(), at);
                Some(at)
            }
            Strings::Inline => None,
        }
    }

    fn release(&mut self) {
        if let Strings::Shared { released, .. } = self {
            *released += 1;
        }
    }
}
