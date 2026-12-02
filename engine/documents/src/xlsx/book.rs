//! Which part of a workbook is which: the workbook part (from the package's relationships),
//! its sheets in the workbook's order with the part each one is, the shared strings, and the
//! calculation chain. Read from the parts themselves, bounded (`crate::package`, and
//! [`super::xml`] for depth), so an edit touches only the parts it means to.

use devagotchi_contracts::{BridgeError, BridgeResult, MAX_XLSX_SHEETS, REFUSAL_DOCUMENT_LIMIT};

use super::xml::{self, Tag, damaged};
use crate::package::Package;

/// The relationship types this module follows, by their last path segment (strict and
/// transitional OOXML differ only before it).
const OFFICE_DOCUMENT: &str = "/officeDocument";
const WORKSHEET: &str = "/worksheet";
const CHARTSHEET: &str = "/chartsheet";
const SHARED_STRINGS: &str = "/sharedStrings";
const CALC_CHAIN: &str = "/calcChain";
const STYLES: &str = "/styles";

/// What a sheet of the workbook is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Cells.
    Worksheet,
    /// A chart that fills the sheet: no cells.
    Chartsheet,
    /// A dialog or macro sheet: not read here.
    Other,
}

/// One sheet: its name, its part (`xl/worksheets/sheet1.xml`) and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub name: String,
    pub part: String,
    pub kind: Kind,
}

/// A workbook's parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    /// The workbook part (`xl/workbook.xml`).
    pub workbook: String,
    /// The workbook's relationships part (`xl/_rels/workbook.xml.rels`).
    pub relationships: String,
    /// Every sheet, in the workbook's order.
    pub sheets: Vec<Sheet>,
    /// The shared strings part, when the workbook has one.
    pub shared_strings: Option<String>,
    /// The calculation chain part, when the workbook has one.
    pub calc_chain: Option<String>,
    /// The styles part, when the workbook has one.
    pub styles: Option<String>,
}

impl Book {
    /// Every sheet's name, in order.
    pub fn names(&self) -> Vec<String> {
        self.sheets.iter().map(|sheet| sheet.name.clone()).collect()
    }
}

/// A relationship: its id, type and target, as a part name in the package.
struct Relationship {
    id: String,
    kind: String,
    part: String,
}

/// `target` as a part name: from the package's root when it starts with `/`, else from
/// `base`'s directory; `..` and `.` resolved.
pub(crate) fn resolve(base: &str, target: &str) -> String {
    let mut parts: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        let mut dir: Vec<&str> = base.split('/').collect();
        dir.pop();
        dir
    };
    for segment in target.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// The relationships part of `part`: `xl/workbook.xml` has `xl/_rels/workbook.xml.rels`.
pub(crate) fn relationships_of(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((dir, name)) => format!("{dir}/_rels/{name}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

fn required(package: &mut Package<'_>, part: &str) -> BridgeResult<Vec<u8>> {
    package
        .read_part(part)?
        .ok_or_else(|| damaged(part, "the workbook has no such part"))
}

/// The relationships in the part `rels`, whose targets resolve against `base`.
fn relationships(xml: &[u8], rels: &str, base: &str) -> BridgeResult<Vec<Relationship>> {
    let mut found = Vec::new();
    xml::walk(xml, rels, |step| {
        if let Tag::Open(element) | Tag::Empty(element) = &step.tag
            && xml::is(element, "Relationship")
        {
            if xml::attribute(element, "TargetMode", rels)?.as_deref() == Some("External") {
                return Ok(());
            }
            let (Some(id), Some(kind), Some(target)) = (
                xml::attribute(element, "Id", rels)?,
                xml::attribute(element, "Type", rels)?,
                xml::attribute(element, "Target", rels)?,
            ) else {
                return Err(damaged(rels, "a relationship lacks its Id, Type or Target"));
            };
            found.push(Relationship {
                id,
                kind,
                part: resolve(base, &target),
            });
        }
        Ok(())
    })?;
    Ok(found)
}

/// The workbook's parts, read from `package`. Refused `document_damaged` when the package is
/// no workbook (no office document, no sheets), `document_limit` past `MAX_XLSX_SHEETS`.
pub fn read(package: &mut Package<'_>) -> BridgeResult<Book> {
    let root = relationships(&required(package, "_rels/.rels")?, "_rels/.rels", "")?;
    let workbook = root
        .into_iter()
        .find(|relationship| relationship.kind.ends_with(OFFICE_DOCUMENT))
        .map(|relationship| relationship.part)
        .ok_or_else(|| damaged("_rels/.rels", "it names no workbook (no office document)"))?;
    let rels_part = relationships_of(&workbook);
    let rels = match package.read_part(&rels_part)? {
        Some(xml) => relationships(&xml, &rels_part, &workbook)?,
        None => Vec::new(),
    };
    let xml = required(package, &workbook)?;
    let mut sheets = Vec::new();
    xml::walk(&xml, &workbook, |step| {
        if let Tag::Open(element) | Tag::Empty(element) = &step.tag
            && xml::is(element, "sheet")
        {
            if sheets.len() >= MAX_XLSX_SHEETS {
                return Err(BridgeError::new(
                    REFUSAL_DOCUMENT_LIMIT,
                    format!(
                        "the workbook has more than {MAX_XLSX_SHEETS} sheets (MAX_XLSX_SHEETS)"
                    ),
                ));
            }
            let name = xml::attribute(element, "name", &workbook)?
                .ok_or_else(|| damaged(&workbook, "a sheet has no name"))?;
            let id = xml::prefixed_attribute(element, "id", &workbook)?
                .ok_or_else(|| damaged(&workbook, format!("the sheet {name} names no part")))?;
            let relationship = rels
                .iter()
                .find(|relationship| relationship.id == id)
                .ok_or_else(|| {
                    damaged(
                        &rels_part,
                        format!("the sheet {name}'s relationship {id} is missing"),
                    )
                })?;
            let kind = if relationship.kind.ends_with(WORKSHEET) {
                Kind::Worksheet
            } else if relationship.kind.ends_with(CHARTSHEET) {
                Kind::Chartsheet
            } else {
                Kind::Other
            };
            sheets.push(Sheet {
                name,
                part: relationship.part.clone(),
                kind,
            });
        }
        Ok(())
    })?;
    if sheets.is_empty() {
        return Err(damaged(&workbook, "the workbook has no sheets"));
    }
    let of_kind = |suffix: &str| {
        rels.iter()
            .find(|relationship| relationship.kind.ends_with(suffix))
            .map(|relationship| relationship.part.clone())
    };
    Ok(Book {
        shared_strings: of_kind(SHARED_STRINGS),
        calc_chain: of_kind(CALC_CHAIN),
        styles: of_kind(STYLES),
        workbook,
        relationships: rels_part,
        sheets,
    })
}
