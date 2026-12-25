//! The Word jobs as the render child runs them: the frame's named files to the `crate::docx`
//! verbs and back. An edit's XML travels as a file (JSON), never in the job's header, so a
//! request's 64 KiB of XML is not bounded twice.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::pdf::{get, image_file, take};
use super::{Answer, Answered, DOCUMENT, MARKDOWN};
use crate::docx::edit::{self, Edit};
use crate::docx::read::{self, Ask};
use crate::docx::write::{self, Write};
use crate::pdf::world::Day;

/// The frame file holding an edit's XML and count (JSON, [`Edit`]).
pub const EDIT: &str = "edit";

pub(super) fn read(ask: &Ask, files: Vec<(String, Vec<u8>)>) -> BridgeResult<Answered> {
    let reading = read::read(get(&files, DOCUMENT)?, ask)?;
    Ok((Answer::DocxRead { reading }, Vec::new()))
}

pub(super) fn write(
    title: Option<&str>,
    author: Option<&str>,
    names: &[String],
    today: Day,
    mut files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    let markdown = String::from_utf8(take(&mut files, MARKDOWN)?)
        .map_err(|_| BridgeError::new("invalid_request", "the markdown is not UTF-8 text"))?;
    let images = names
        .iter()
        .enumerate()
        .map(|(n, source)| Ok((source.clone(), take(&mut files, &image_file(n))?)))
        .collect::<BridgeResult<Vec<_>>>()?;
    let written = write::write(
        &markdown,
        &Write {
            title,
            author,
            images: &images,
            today,
        },
    )?;
    Ok((
        Answer::DocxWritten {
            part: None,
            replacements: None,
        },
        vec![(DOCUMENT, written.bytes)],
    ))
}

pub(super) fn edit(files: Vec<(String, Vec<u8>)>) -> BridgeResult<Answered> {
    let asked: Edit = serde_json::from_slice(get(&files, EDIT)?)
        .map_err(|error| BridgeError::new("invalid_request", format!("the edit: {error}")))?;
    let edited = edit::edit(get(&files, DOCUMENT)?, &asked)?;
    Ok((
        Answer::DocxWritten {
            part: Some(edited.part),
            replacements: Some(edited.replacements),
        },
        vec![(DOCUMENT, edited.bytes)],
    ))
}
