//! `edit_xlsx`: rows written into a range of an existing workbook. Only the parts the edit
//! changes are rewritten (the documents plan, decision 5): the sheet's part ([`super::sheet`])
//! and the shared strings (new text appended, `count` and `uniqueCount` kept true). The
//! calculation chain is dropped with its relationship and its content type, as Excel itself
//! does when it no longer matches the cells, so the spreadsheet program rebuilds it. Every
//! other part (charts, drawings, comments, images, styles, other sheets) is copied byte for
//! byte by `crate::package`.

use std::collections::HashMap;

use devagotchi_contracts::{BridgeError, BridgeResult, XlsxCell};

use super::book::{self, Kind};
use super::reference::{Cell, find_sheet, parse_range};
use super::sheet::{self, Strings, Writing};
use super::xml::{self, Tag, damaged, escape};
use crate::package::{Change, Package};

/// What an edit is asked.
pub struct Edit<'a> {
    pub range: &'a str,
    pub rows: &'a [Vec<Option<XlsxCell>>],
    pub literal_strings: bool,
}

/// A workbook edited, and what changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edited {
    pub bytes: Vec<u8>,
    pub sheets: u32,
    /// Cells written (an emptied cell counts).
    pub cells: u64,
}

fn invalid(message: String) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

const CONTENT_TYPES: &str = "[Content_Types].xml";

/// The rows `ask` names written into `bytes`.
pub fn edit(bytes: &[u8], ask: &Edit<'_>) -> BridgeResult<Edited> {
    if ask.rows.iter().all(Vec::is_empty) {
        return Err(invalid("rows holds no cells to write".into()));
    }
    super::admit(bytes)?;
    let mut package = Package::open(bytes)?;
    let book = book::read(&mut package)?;
    let names = book.names();
    let target = parse_range(ask.range, &names)?;
    let named = target.sheet.ok_or_else(|| {
        invalid(format!(
            "the range {} names no sheet: write Sheet!B2, Sheet!A1:C10, or the sheet's name alone",
            ask.range
        ))
    })?;
    let name = find_sheet(&named, &names).ok_or_else(|| {
        invalid(format!(
            "the workbook has no sheet named {named}; its sheets: {}",
            names.join(", ")
        ))
    })?;
    let chosen = book
        .sheets
        .iter()
        .find(|known| known.name == name)
        .ok_or_else(|| damaged(&book.workbook, format!("the sheet {name} is missing")))?;
    if chosen.kind != Kind::Worksheet {
        return Err(invalid(format!(
            "{name} is a chart or dialog sheet, which has no cells to write"
        )));
    }
    let origin = target
        .area
        .map_or(Cell { row: 0, col: 0 }, |area| area.first);
    if let Some(area) = target.area.filter(|area| area.first != area.last) {
        let height = (area.last.row - area.first.row + 1) as usize;
        let width = (area.last.col - area.first.col + 1) as usize;
        if ask.rows.len() > height || ask.rows.iter().any(|row| row.len() > width) {
            return Err(invalid(format!(
                "the rows go past the range {}: it holds {height} rows of {width} cells",
                area.name()
            )));
        }
    }
    let mut counted = 0;
    super::check_rows(ask.rows, origin, &mut counted)?;
    let part = chosen.part.clone();
    let xml = package
        .read_part(&part)?
        .ok_or_else(|| damaged(&part, "the workbook has no such part"))?;
    let layout = sheet::layout(&xml, &part)?;
    let shared = match &book.shared_strings {
        Some(strings) => Some((
            strings.clone(),
            package
                .read_part(strings)?
                .ok_or_else(|| damaged(strings, "the workbook has no such part"))?,
        )),
        None => None,
    };
    let table = match &shared {
        Some((strings, xml)) => Some(SharedTable::read(xml, strings)?),
        None => None,
    };
    let mut strings = match &table {
        Some(table) => Strings::Shared {
            existing: table.entries,
            added: Vec::new(),
            index: HashMap::new(),
            referenced: 0,
            released: 0,
        },
        None => Strings::Inline,
    };
    let writing = Writing {
        origin,
        rows: ask.rows,
        literal_strings: ask.literal_strings,
    };
    let (patched, cells) = sheet::patch(&xml, &layout, &writing, &mut strings, &part)?;
    let mut puts: Vec<(String, Vec<u8>)> = vec![(part, patched)];
    if let (
        Some((strings_part, strings_xml)),
        Some(table),
        Strings::Shared {
            added,
            referenced,
            released,
            ..
        },
    ) = (&shared, &table, &strings)
        && (!added.is_empty() || referenced != released)
    {
        puts.push((
            strings_part.clone(),
            table.append(strings_xml, added, *referenced, *released, strings_part)?,
        ));
    }
    let mut removed = Vec::new();
    if let Some(chain) = &book.calc_chain {
        removed.push(chain.clone());
        if let Some(rels) = package.read_part(&book.relationships)? {
            let target = chain.clone();
            let base = book.workbook.clone();
            puts.push((
                book.relationships.clone(),
                drop_elements(&rels, &book.relationships, |element| {
                    Ok(xml::is(element, "Relationship")
                        && xml::attribute(element, "Target", "rels")?
                            .is_some_and(|to| book::resolve(&base, &to) == target))
                })?,
            ));
        }
        if let Some(types) = package.read_part(CONTENT_TYPES)? {
            let name = format!("/{chain}");
            puts.push((
                CONTENT_TYPES.to_owned(),
                drop_elements(&types, CONTENT_TYPES, |element| {
                    Ok(xml::is(element, "Override")
                        && xml::attribute(element, "PartName", CONTENT_TYPES)?
                            .is_some_and(|part| part.eq_ignore_ascii_case(&name)))
                })?,
            ));
        }
    }
    let mut changes: Vec<Change<'_>> = puts
        .iter()
        .map(|(name, bytes)| Change::Put { name, bytes })
        .collect();
    changes.extend(removed.iter().map(|name| Change::Remove { name }));
    let bytes = package.rewrite(&changes)?;
    Ok(Edited {
        bytes,
        sheets: book.sheets.len() as u32,
        cells,
    })
}

/// `xml` without the elements `drop` picks (an empty one, or one with all it holds).
fn drop_elements(
    xml: &[u8],
    part: &str,
    mut drop: impl FnMut(&quick_xml::events::BytesStart<'_>) -> BridgeResult<bool>,
) -> BridgeResult<Vec<u8>> {
    let mut cut: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<(usize, u32)> = None;
    xml::walk(xml, part, |step| {
        match (&step.tag, open) {
            (Tag::Close(_), Some((start, depth))) if step.depth == depth => {
                cut.push((start, step.end));
                open = None;
            }
            (_, Some(_)) => {}
            (Tag::Empty(element), None) if drop(element)? => cut.push((step.start, step.end)),
            (Tag::Open(element), None) if drop(element)? => open = Some((step.start, step.depth)),
            _ => {}
        }
        Ok(())
    })?;
    let mut out = Vec::with_capacity(xml.len());
    let mut at = 0;
    for (start, end) in cut {
        out.extend_from_slice(&xml[at..start]);
        at = end;
    }
    out.extend_from_slice(&xml[at..]);
    Ok(out)
}

/// The shared strings part as an edit appends to it: where its root and its end are, how
/// many entries it holds, and its counts.
struct SharedTable {
    /// The root's start tag (`<sst ...>`), and whether it is empty (`<sst/>`).
    root: (usize, usize),
    root_empty: bool,
    /// Where `</sst>` begins and ends.
    close: (usize, usize),
    prefix: String,
    entries: usize,
    count: Option<u64>,
    unique: Option<u64>,
}

impl SharedTable {
    fn read(xml: &[u8], part: &str) -> BridgeResult<Self> {
        let mut table = SharedTable {
            root: (0, 0),
            root_empty: false,
            close: (0, 0),
            prefix: String::new(),
            entries: 0,
            count: None,
            unique: None,
        };
        let mut found = false;
        xml::walk(xml, part, |step| {
            match (&step.tag, step.depth) {
                (Tag::Open(element) | Tag::Empty(element), 0) => {
                    if !xml::is(element, "sst") {
                        return Err(damaged(part, "it is not a shared strings table"));
                    }
                    found = true;
                    table.root = (step.start, step.end);
                    table.root_empty = matches!(step.tag, Tag::Empty(_));
                    table.close = (step.end, step.end);
                    table.prefix = xml::prefix(element);
                    let count = |key: &str| -> BridgeResult<Option<u64>> {
                        Ok(xml::attribute(element, key, part)?
                            .and_then(|value| value.trim().parse().ok()))
                    };
                    table.count = count("count")?;
                    table.unique = count("uniqueCount")?;
                }
                (Tag::Open(element) | Tag::Empty(element), 1) if xml::is(element, "si") => {
                    table.entries += 1;
                }
                (Tag::Close(_), 0) => table.close = (step.start, step.end),
                _ => {}
            }
            Ok(())
        })?;
        if !found {
            return Err(damaged(part, "it has no shared strings table"));
        }
        Ok(table)
    }

    /// `xml` with `added` appended, `count` moved by the references written and released,
    /// and `uniqueCount` by the entries added (each only when the part keeps it).
    fn append(
        &self,
        xml: &[u8],
        added: &[String],
        referenced: u64,
        released: u64,
        part: &str,
    ) -> BridgeResult<Vec<u8>> {
        let mut reader = quick_xml::Reader::from_reader(&xml[self.root.0..self.root.1]);
        let root = match reader.read_event() {
            Ok(
                quick_xml::events::Event::Start(element) | quick_xml::events::Event::Empty(element),
            ) => element,
            _ => return Err(damaged(part, "its root could not be read again")),
        };
        let count = self.count.map(|count| {
            count
                .saturating_add(referenced)
                .saturating_sub(released)
                .to_string()
        });
        let unique = self
            .unique
            .map(|_| (self.entries + added.len()).to_string());
        let mut set = Vec::new();
        if let Some(count) = &count {
            set.push(("count", Some(count.as_str())));
        }
        if let Some(unique) = &unique {
            set.push(("uniqueCount", Some(unique.as_str())));
        }
        let p = &self.prefix;
        let mut out = Vec::with_capacity(xml.len() + added.len() * 32);
        out.extend_from_slice(&xml[..self.root.0]);
        out.extend_from_slice(xml::retag(&root, false, &set, part)?.as_bytes());
        if !self.root_empty {
            out.extend_from_slice(&xml[self.root.1..self.close.0]);
        }
        for text in added {
            out.extend_from_slice(
                format!(
                    "<{p}si><{p}t xml:space=\"preserve\">{}</{p}t></{p}si>",
                    escape(text)
                )
                .as_bytes(),
            );
        }
        out.extend_from_slice(format!("</{p}sst>").as_bytes());
        let tail = if self.root_empty {
            self.root.1
        } else {
            self.close.1
        };
        out.extend_from_slice(&xml[tail..]);
        Ok(out)
    }
}
