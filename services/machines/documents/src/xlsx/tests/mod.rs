//! The Excel verbs, each with the canonical three (`.ai/machines/patterns/documents.md`): a round trip, a
//! bound one past its `MAX_*`, and damage that refuses `document_damaged` rather than
//! panicking; and a test for each of the Go bridge's five Excel bugs (a range's sheet ignored,
//! sheets in random order, a sheet's name parsed as a cell, `<dimension>` left stale, no
//! column bound). Every workbook here is made by the tests themselves, with this crate's
//! writer or with rust_xlsxwriter directly (`services/machines/documents/fixtures/README.md`).

mod edit;
mod read;
mod write;

use devagotchi_contracts::{BridgeError, XlsxCell, XlsxDates, XlsxSheetRows, XlsxValues};

use super::read::{Ask, Reading, read};
use super::table;
use super::write::{Write, write};
use crate::package::Package;
use crate::pdf::world::Day;

pub(super) const TODAY: Day = Day {
    year: 2026,
    month: 12,
    day: 2,
};

pub(super) fn n(number: f64) -> Option<XlsxCell> {
    Some(XlsxCell::Number(number))
}

pub(super) fn t(text: &str) -> Option<XlsxCell> {
    Some(XlsxCell::Text(text.to_owned()))
}

pub(super) fn sheet(name: &str, rows: Vec<Vec<Option<XlsxCell>>>) -> XlsxSheetRows {
    XlsxSheetRows {
        name: name.to_owned(),
        rows,
    }
}

/// A workbook of `sheets`, made by this crate's writer.
pub(super) fn workbook(sheets: &[XlsxSheetRows]) -> Vec<u8> {
    write(&Write {
        sheets,
        literal_strings: false,
        today: TODAY,
    })
    .unwrap()
    .bytes
}

/// A read of the whole first sheet, 100 rows, cached values, ISO dates.
pub(super) fn ask() -> Ask {
    Ask {
        sheet: None,
        range: None,
        offset: 0,
        length: 100,
        values: XlsxValues::Cached,
        dates: XlsxDates::Iso,
    }
}

/// `range` read whole.
pub(super) fn read_range(bytes: &[u8], range: &str) -> Reading {
    read(
        bytes,
        &Ask {
            range: Some(range.to_owned()),
            ..ask()
        },
    )
    .unwrap()
}

/// A reading's rows, parsed back from its CSV.
pub(super) fn cells(reading: &Reading) -> Vec<Vec<String>> {
    if reading.rows.is_empty() {
        return Vec::new();
    }
    table::parse(&reading.rows).unwrap()
}

/// The part `name` of the package `bytes`, decompressed.
pub(super) fn part(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    Package::open(bytes).unwrap().read_part(name).unwrap()
}

/// `bytes` with `changes` made to its parts.
pub(super) fn rewritten(bytes: &[u8], changes: &[crate::package::Change<'_>]) -> Vec<u8> {
    Package::open(bytes).unwrap().rewrite(changes).unwrap()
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
