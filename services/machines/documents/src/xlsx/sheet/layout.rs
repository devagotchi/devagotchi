//! Where a worksheet part's rows, cells and other pieces sit in its bytes, read once under
//! `MAX_XML_DEPTH`; the patch copies what it does not change by these spans.

use devagotchi_contracts::{BridgeResult, MAX_XLSX_COLUMNS, MAX_XLSX_ROWS};

use super::super::reference::{parse_area, parse_cell};
use super::super::xml::{self, Tag, damaged};
use super::{Layout, Row, Stored};

fn number(value: Option<String>, what: &str, part: &str) -> BridgeResult<Option<u32>> {
    value
        .map(|value| {
            value
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|number| *number >= 1)
                .ok_or_else(|| damaged(part, format!("{what} {value} is not a row number")))
        })
        .transpose()
}

/// Where `xml`'s rows, cells and other pieces are, in order. Refused `document_damaged` for a
/// part that is not a worksheet, or whose rows or cells are out of order.
pub(crate) fn layout(xml: &[u8], part: &str) -> BridgeResult<Layout> {
    let mut layout = Layout {
        prefix: String::new(),
        dimension: None,
        dimension_at: 0,
        data: (0, 0),
        data_empty: false,
        columns: Vec::new(),
        rows: Vec::new(),
    };
    let mut root = false;
    let mut in_data = false;
    let mut in_dimension: Option<usize> = None;
    let mut found_data = false;
    let mut in_row = false;
    let mut in_cell = false;
    xml::walk(xml, part, |step| {
        match (&step.tag, step.depth) {
            (Tag::Open(element), 0) => {
                if !xml::is(element, "worksheet") {
                    return Err(damaged(part, "it is not a worksheet"));
                }
                root = true;
                layout.dimension_at = step.end;
            }
            (Tag::Empty(_), 0) => return Err(damaged(part, "the worksheet is empty")),
            (Tag::Open(element) | Tag::Empty(element), 1) if xml::is(element, "sheetPr") => {
                if matches!(step.tag, Tag::Empty(_)) {
                    layout.dimension_at = step.end;
                }
            }
            (Tag::Close(name), 1) if name == "sheetPr" => layout.dimension_at = step.end,
            (Tag::Open(element), 1) if xml::is(element, "dimension") => {
                in_dimension = Some(step.start);
            }
            (Tag::Empty(element), 1) if xml::is(element, "dimension") => {
                layout.dimension = Some((step.start, step.end));
            }
            (Tag::Close(name), 1) if name == "dimension" => {
                layout.dimension = in_dimension.take().map(|start| (start, step.end));
            }
            (Tag::Open(element) | Tag::Empty(element), 2) if xml::is(element, "col") => {
                let min = number(xml::attribute(element, "min", part)?, "a column", part)?;
                let max = number(xml::attribute(element, "max", part)?, "a column", part)?;
                if let (Some(min), Some(max), Some(style)) =
                    (min, max, xml::attribute(element, "style", part)?)
                {
                    layout.columns.push((min - 1, max - 1, style));
                }
            }
            (Tag::Open(element), 1) if xml::is(element, "sheetData") => {
                layout.prefix = xml::prefix(element);
                layout.data = (step.end, step.end);
                in_data = true;
                found_data = true;
            }
            (Tag::Empty(element), 1) if xml::is(element, "sheetData") => {
                layout.prefix = xml::prefix(element);
                layout.data = (step.start, step.end);
                layout.data_empty = true;
                found_data = true;
            }
            (Tag::Close(name), 1) if name == "sheetData" => {
                layout.data.1 = step.start;
                in_data = false;
            }
            (Tag::Open(element) | Tag::Empty(element), 2) if in_data && xml::is(element, "row") => {
                let empty = matches!(step.tag, Tag::Empty(_));
                let given = number(xml::attribute(element, "r", part)?, "the row", part)?;
                let previous = layout.rows.last().map(|row| row.number);
                let number = match (given, previous) {
                    (Some(given), _) => given - 1,
                    (None, Some(previous)) => previous.saturating_add(1),
                    (None, None) => 0,
                };
                if number >= MAX_XLSX_ROWS {
                    return Err(damaged(
                        part,
                        format!("row {} is past the grid", u64::from(number) + 1),
                    ));
                }
                if previous.is_some_and(|previous| number <= previous) {
                    return Err(damaged(part, format!("row {} is out of order", number + 1)));
                }
                let custom = xml::attribute(element, "customFormat", part)?
                    .is_some_and(|value| value == "1" || value == "true");
                let style = if custom {
                    xml::attribute(element, "s", part)?
                } else {
                    None
                };
                layout.rows.push(Row {
                    number,
                    start: step.start,
                    open_end: step.end,
                    end: step.end,
                    empty,
                    explicit: given.is_some(),
                    style,
                    cells: Vec::new(),
                });
                in_row = !empty;
            }
            (Tag::Close(name), 2) if in_row && name == "row" => {
                if let Some(row) = layout.rows.last_mut() {
                    row.end = step.end;
                }
                in_row = false;
            }
            (Tag::Open(element) | Tag::Empty(element), 3) if in_row && xml::is(element, "c") => {
                let Some(row) = layout.rows.last_mut() else {
                    return Err(damaged(part, "a cell outside a row"));
                };
                let given = match xml::attribute(element, "r", part)? {
                    Some(name) => Some(
                        parse_cell(&name)
                            .ok()
                            .flatten()
                            .filter(|cell| cell.row == row.number)
                            .ok_or_else(|| {
                                damaged(
                                    part,
                                    format!("the cell {name} is not in row {}", row.number + 1),
                                )
                            })?,
                    ),
                    None => None,
                };
                let previous = row.cells.last().map(|cell| cell.col);
                let col = match (given, previous) {
                    (Some(cell), _) => cell.col,
                    (None, Some(previous)) => previous.saturating_add(1),
                    (None, None) => 0,
                };
                if col >= MAX_XLSX_COLUMNS {
                    return Err(damaged(
                        part,
                        format!("a cell of row {} is past column XFD", row.number + 1),
                    ));
                }
                if previous.is_some_and(|previous| col <= previous) {
                    return Err(damaged(
                        part,
                        format!("the cells of row {} are out of order", row.number + 1),
                    ));
                }
                row.cells.push(Stored {
                    col,
                    start: step.start,
                    end: step.end,
                    explicit: given.is_some(),
                    style: xml::attribute(element, "s", part)?,
                    shared: xml::attribute(element, "t", part)?.as_deref() == Some("s"),
                    anchors: None,
                });
                in_cell = matches!(step.tag, Tag::Open(_));
            }
            (Tag::Close(name), 3) if in_cell && name == "c" => {
                if let Some(cell) = layout.rows.last_mut().and_then(|row| row.cells.last_mut()) {
                    cell.end = step.end;
                }
                in_cell = false;
            }
            (Tag::Open(element) | Tag::Empty(element), 4) if in_cell && xml::is(element, "f") => {
                if let Some(range) = xml::attribute(element, "ref", part)? {
                    let kind =
                        xml::attribute(element, "t", part)?.unwrap_or_else(|| "normal".into());
                    let area = parse_area(&range).ok().flatten().ok_or_else(|| {
                        damaged(part, format!("a formula's range {range} is not a range"))
                    })?;
                    if let Some(cell) = layout.rows.last_mut().and_then(|row| row.cells.last_mut())
                    {
                        cell.anchors = Some((kind, area));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    if !root || !found_data {
        return Err(damaged(part, "the worksheet has no sheetData"));
    }
    Ok(layout)
}
