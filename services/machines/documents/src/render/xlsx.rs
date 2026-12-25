//! The Excel jobs as the render child runs them: the frame's named files to the `crate::xlsx`
//! verbs and back. Rows travel as a file (JSON), never in the job's header, so a request's
//! 64 KiB of rows is not bounded twice.

use devagotchi_contracts::{BridgeError, BridgeResult, XlsxCell, XlsxSheetRows};

use super::pdf::{get, take};
use super::{Answer, Answered, DOCUMENT};
use crate::pdf::world::Day;
use crate::xlsx::edit::{self, Edit};
use crate::xlsx::read::{self, Ask};
use crate::xlsx::write::{self, Write};

/// The frame file holding a write's sheets (JSON, `[{name, rows}]`).
pub const SHEETS: &str = "sheets";
/// The frame file holding a write's CSV.
pub const SOURCE: &str = "source";
/// The frame file holding an edit's rows (JSON, `[[cell]]`).
pub const ROWS: &str = "rows";

fn json<T: serde::de::DeserializeOwned>(bytes: &[u8], what: &str) -> BridgeResult<T> {
    serde_json::from_slice(bytes)
        .map_err(|error| BridgeError::new("invalid_request", format!("the {what}: {error}")))
}

pub(super) fn read(ask: &Ask, files: Vec<(String, Vec<u8>)>) -> BridgeResult<Answered> {
    let reading = read::read(get(&files, DOCUMENT)?, ask)?;
    Ok((Answer::XlsxRead { reading }, Vec::new()))
}

pub(super) fn write(
    literal_strings: bool,
    sheet: Option<&str>,
    today: Day,
    mut files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    let sheets: Vec<XlsxSheetRows> = if files.iter().any(|(name, _)| name == SOURCE) {
        let csv = String::from_utf8(take(&mut files, SOURCE)?)
            .map_err(|_| BridgeError::new("invalid_request", "the CSV source is not UTF-8 text"))?;
        vec![write::sheet_from_csv(sheet, &csv)?]
    } else {
        json(&take(&mut files, SHEETS)?, "sheets")?
    };
    let written = write::write(&Write {
        sheets: &sheets,
        literal_strings,
        today,
    })?;
    Ok((
        Answer::XlsxWritten {
            sheets: written.sheets,
            cells: written.cells,
        },
        vec![(DOCUMENT, written.bytes)],
    ))
}

pub(super) fn edit(
    range: &str,
    literal_strings: bool,
    files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    let rows: Vec<Vec<Option<XlsxCell>>> = json(get(&files, ROWS)?, "rows")?;
    let edited = edit::edit(
        get(&files, DOCUMENT)?,
        &Edit {
            range,
            rows: &rows,
            literal_strings,
        },
    )?;
    Ok((
        Answer::XlsxWritten {
            sheets: edited.sheets,
            cells: edited.cells,
        },
        vec![(DOCUMENT, edited.bytes)],
    ))
}
