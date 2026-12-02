//! A worksheet part rewritten with new values in some cells: each keeps its style, the rows
//! and cells around them are copied as they were, and `<dimension>` covers what the part then
//! holds.

use devagotchi_contracts::{BridgeError, BridgeResult, XlsxCell};
use quick_xml::Reader;
use quick_xml::events::Event;

use super::super::reference::{Area, Cell, cell_name};
use super::super::xml::{self, damaged, escape};
use super::{Layout, Row, Stored, Strings};

/// The rows an edit writes: from `origin`, each row's cells from `origin`'s column.
pub(crate) struct Writing<'a> {
    pub origin: Cell,
    pub rows: &'a [Vec<Option<XlsxCell>>],
    pub literal_strings: bool,
}

impl Writing<'_> {
    /// The value for `cell`, when this edit writes it (`Some(None)`: it empties it).
    fn at(&self, cell: Cell) -> Option<&Option<XlsxCell>> {
        let row = cell.row.checked_sub(self.origin.row)?;
        let col = cell.col.checked_sub(self.origin.col)?;
        self.rows.get(row as usize)?.get(col as usize)
    }

    /// The columns row `row` writes (from 0), when it writes any.
    fn span(&self, row: u32) -> Option<(u32, u32)> {
        let values = self.rows.get(row.checked_sub(self.origin.row)? as usize)?;
        (!values.is_empty()).then(|| (self.origin.col, self.origin.col + values.len() as u32 - 1))
    }

    /// Whether every cell of `area` is written.
    fn covers(&self, area: &Area) -> bool {
        (area.first.row..=area.last.row).all(|row| {
            self.span(row)
                .is_some_and(|(first, last)| first <= area.first.col && area.last.col <= last)
        })
    }

    /// Whether any cell of `area` is written.
    fn touches(&self, area: &Area) -> bool {
        let last = self.origin.row + self.rows.len() as u32 - 1;
        (area.first.row.max(self.origin.row)..=area.last.row.min(last)).any(|row| {
            self.span(row)
                .is_some_and(|(first, end)| first <= area.last.col && area.first.col <= end)
        })
    }
}

/// `tag` (one start tag's bytes) with `r` set, its other attributes as they were, `spans`
/// left out when `drop_spans`, and closed as `empty` says.
fn retag_r(tag: &[u8], r: &str, drop_spans: bool, empty: bool, part: &str) -> BridgeResult<String> {
    let mut reader = Reader::from_reader(tag);
    let element = match reader.read_event() {
        Ok(Event::Start(element) | Event::Empty(element)) => element,
        _ => return Err(damaged(part, "a tag could not be read again")),
    };
    let mut set = vec![("r", Some(r))];
    if drop_spans {
        set.push(("spans", None));
    }
    xml::retag(&element, empty, &set, part)
}

/// The cell `at` made with `value`, keeping `style`; nothing for an empty cell with no style.
fn made(
    at: Cell,
    value: &Option<XlsxCell>,
    style: Option<&str>,
    prefix: &str,
    literal_strings: bool,
    strings: &mut Strings,
) -> String {
    let r = cell_name(at);
    let s = style
        .map(|style| format!(" s=\"{}\"", escape(style)))
        .unwrap_or_default();
    let p = prefix;
    match value {
        None if style.is_some() => format!("<{p}c r=\"{r}\"{s}/>"),
        None => String::new(),
        Some(XlsxCell::Bool(flag)) => {
            format!(
                "<{p}c r=\"{r}\"{s} t=\"b\"><{p}v>{}</{p}v></{p}c>",
                u8::from(*flag)
            )
        }
        Some(XlsxCell::Number(number)) => {
            format!("<{p}c r=\"{r}\"{s}><{p}v>{number}</{p}v></{p}c>")
        }
        Some(XlsxCell::Text(text)) if super::super::is_formula(text, literal_strings) => {
            format!(
                "<{p}c r=\"{r}\"{s}><{p}f>{}</{p}f></{p}c>",
                escape(&text[1..])
            )
        }
        Some(XlsxCell::Text(text)) => match strings.put(text) {
            Some(index) => format!("<{p}c r=\"{r}\"{s} t=\"s\"><{p}v>{index}</{p}v></{p}c>"),
            None => format!(
                "<{p}c r=\"{r}\"{s} t=\"inlineStr\"><{p}is><{p}t xml:space=\"preserve\">{}</{p}t></{p}is></{p}c>",
                escape(text)
            ),
        },
    }
}

/// `xml` (the part `part`, laid out as `layout`) with `writing`'s cells written: each keeps
/// its cell's style (a new cell takes its row's, else its column's), `<dimension>` covers the
/// cells the part then holds, and everything else is copied as it was. Refused
/// `invalid_request` when a write would split a shared formula from the cells that copy it,
/// or cut through an array formula.
pub(crate) fn patch(
    xml: &[u8],
    layout: &Layout,
    writing: &Writing<'_>,
    strings: &mut Strings,
    part: &str,
) -> BridgeResult<(Vec<u8>, u64)> {
    for row in &layout.rows {
        for stored in &row.cells {
            let Some((kind, area)) = &stored.anchors else {
                continue;
            };
            let here = Cell {
                row: row.number,
                col: stored.col,
            };
            let splits = match kind.as_str() {
                "shared" => writing.at(here).is_some() && !writing.covers(area),
                _ => writing.touches(area) && !writing.covers(area),
            };
            if splits {
                return Err(BridgeError::new(
                    "invalid_request",
                    format!(
                        "{} holds a {kind} formula over {}: write every cell of {} or none of them",
                        cell_name(here),
                        area.name(),
                        area.name()
                    ),
                ));
            }
        }
    }
    let p = &layout.prefix;
    let column_style = |col: u32| {
        layout
            .columns
            .iter()
            .find(|(first, last, _)| (*first..=*last).contains(&col))
            .map(|(_, _, style)| style.as_str())
            .filter(|style| *style != "0")
    };
    let mut extent: Option<Area> = None;
    let mut grow = |cell: Cell| {
        extent = Some(match extent {
            None => Area {
                first: cell,
                last: cell,
            },
            Some(area) => Area {
                first: Cell {
                    row: area.first.row.min(cell.row),
                    col: area.first.col.min(cell.col),
                },
                last: Cell {
                    row: area.last.row.max(cell.row),
                    col: area.last.col.max(cell.col),
                },
            },
        });
    };
    let mut cells_written = 0u64;
    let mut data = String::new();
    let last_written = writing.origin.row + writing.rows.len() as u32 - 1;
    let mut stored_rows = layout.rows.iter().peekable();
    let mut next_new = writing.origin.row;
    loop {
        let stored_next = stored_rows.peek().map(|row| row.number);
        let new_next = (next_new <= last_written).then_some(next_new);
        let number = match (stored_next, new_next) {
            (None, None) => break,
            (Some(stored), Some(new)) => stored.min(new),
            (Some(stored), None) => stored,
            (None, Some(new)) => new,
        };
        let stored = if stored_next == Some(number) {
            stored_rows.next()
        } else {
            None
        };
        if new_next == Some(number) {
            next_new += 1;
        }
        let r = (u64::from(number) + 1).to_string();
        let span = writing.span(number);
        match (stored, span) {
            (Some(row), None) => {
                for cell in &row.cells {
                    grow(Cell {
                        row: number,
                        col: cell.col,
                    });
                }
                if row.explicit {
                    data.push_str(&String::from_utf8_lossy(&xml[row.start..row.end]));
                } else {
                    data.push_str(&retag_r(
                        &xml[row.start..row.open_end],
                        &r,
                        false,
                        row.empty,
                        part,
                    )?);
                    if !row.empty {
                        data.push_str(&String::from_utf8_lossy(&xml[row.open_end..row.end]));
                    }
                }
            }
            (None, None) => {}
            (stored, Some((first, last))) => {
                let mut cells = String::new();
                let stored_cells: &[Stored] = stored.map_or(&[], |row| row.cells.as_slice());
                let mut kept = stored_cells.iter().peekable();
                let row_style = stored.and_then(|row| row.style.as_deref());
                // Stored cells before the written ones, the written ones, then the rest.
                while let Some(cell) = kept.next_if(|cell| cell.col < first) {
                    cells.push_str(&kept_cell(xml, cell, number, part)?);
                    grow(Cell {
                        row: number,
                        col: cell.col,
                    });
                }
                for col in first..=last {
                    let at = Cell { row: number, col };
                    let replaced = kept.next_if(|cell| cell.col == col);
                    if replaced.is_some_and(|cell| cell.shared) {
                        strings.release();
                    }
                    let style = match replaced {
                        Some(cell) => cell.style.as_deref(),
                        None => row_style.or_else(|| column_style(col)),
                    };
                    let value = writing.at(at).unwrap_or(&None);
                    let made = made(at, value, style, p, writing.literal_strings, strings);
                    if !made.is_empty() {
                        grow(at);
                        cells.push_str(&made);
                    }
                    cells_written += 1;
                }
                for cell in kept {
                    cells.push_str(&kept_cell(xml, cell, number, part)?);
                    grow(Cell {
                        row: number,
                        col: cell.col,
                    });
                }
                match stored {
                    Some(row) => {
                        data.push_str(&retag_r(
                            &xml[row.start..row.open_end],
                            &r,
                            true,
                            false,
                            part,
                        )?);
                        data.push_str(&cells);
                        data.push_str(&format!("</{}>", row_name(xml, row)));
                    }
                    None => {
                        data.push_str(&format!("<{p}row r=\"{r}\">{cells}</{p}row>"));
                    }
                }
            }
        }
    }
    let dimension = format!(
        "<{p}dimension ref=\"{}\"/>",
        extent.map_or_else(|| "A1".to_owned(), |area| area.name())
    );
    let mut out = Vec::with_capacity(xml.len() + data.len());
    let (head_end, tail_start) = layout.data;
    match layout.dimension {
        Some((start, end)) => {
            out.extend_from_slice(&xml[..start]);
            out.extend_from_slice(dimension.as_bytes());
            out.extend_from_slice(&xml[end..head_end]);
        }
        None => {
            out.extend_from_slice(&xml[..layout.dimension_at]);
            out.extend_from_slice(dimension.as_bytes());
            out.extend_from_slice(&xml[layout.dimension_at..head_end]);
        }
    }
    if layout.data_empty {
        out.extend_from_slice(format!("<{p}sheetData>{data}</{p}sheetData>").as_bytes());
    } else {
        out.extend_from_slice(data.as_bytes());
    }
    out.extend_from_slice(&xml[tail_start..]);
    Ok((out, cells_written))
}

/// A cell kept as it was: its bytes, with `r` added when it named no place (its place may
/// change once cells are written before it).
fn kept_cell(xml: &[u8], cell: &Stored, row: u32, part: &str) -> BridgeResult<String> {
    let bytes = &xml[cell.start..cell.end];
    if cell.explicit {
        return Ok(String::from_utf8_lossy(bytes).into_owned());
    }
    let r = cell_name(Cell { row, col: cell.col });
    let tag_end = bytes
        .iter()
        .position(|byte| *byte == b'>')
        .map_or(bytes.len(), |at| at + 1);
    let empty = tag_end >= 2 && bytes[tag_end - 2] == b'/';
    let mut out = retag_r(&bytes[..tag_end], &r, false, empty, part)?;
    out.push_str(&String::from_utf8_lossy(&bytes[tag_end..]));
    Ok(out)
}

/// The qualified name of a stored row's element (`row`, `x:row`).
fn row_name(xml: &[u8], row: &Row) -> String {
    let tag = &xml[row.start + 1..row.open_end];
    let end = tag
        .iter()
        .position(|byte| byte.is_ascii_whitespace() || *byte == b'>' || *byte == b'/')
        .unwrap_or(tag.len());
    String::from_utf8_lossy(&tag[..end]).into_owned()
}
