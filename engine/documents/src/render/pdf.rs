//! The PDF jobs as the render child runs them: the frame's named files to the `crate::pdf`
//! verbs and back. The fonts are the embedded pack's, plus any directories the job's `setup`
//! adds.

use std::path::PathBuf;

use devagotchi_contracts::{BridgeError, BridgeResult, REFUSAL_RENDER_FAILED};
use serde::{Deserialize, Serialize};

use super::{Answer, Answered, DOCUMENT, IMAGE, MARKDOWN};
use crate::fonts::{self, Face};
use crate::pdf::edit::{self, Pages, Step};
use crate::pdf::read::{self, Ask};
use crate::pdf::world::Day;
use crate::pdf::write::{self, ROLES, Write};

/// What a job that sets text needs from the broker: the directories whose faces are added to
/// the embedded pack (`documents.fonts_dirs`) and today's date (this crate reads no clock,
/// pattern D2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub fonts_dirs: Vec<String>,
    pub today: Day,
}

/// The page a read draws, and how wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageAsk {
    pub page: u32,
    pub width: u32,
}

/// The drawn page's size in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}

/// One edit step as a job carries it: inserted and merged pages are a frame file, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditStep {
    Delete {
        pages: Vec<u32>,
    },
    Rotate {
        pages: Vec<u32>,
        degrees: i32,
    },
    /// `file` holds markdown when `markdown`, a PDF otherwise.
    Insert {
        at: u32,
        file: String,
        markdown: bool,
    },
    Merge {
        file: String,
    },
}

/// The frame file holding image `n` of a job's markdown.
pub fn image_file(n: usize) -> String {
    format!("image:{n}")
}

/// The frame file holding the pages step `n` inserts or merges.
pub fn pages_file(n: usize) -> String {
    format!("pages:{n}")
}

fn missing(name: &str) -> BridgeError {
    BridgeError::new(
        REFUSAL_RENDER_FAILED,
        format!("the job names the file {name}, which its frame does not carry"),
    )
}

pub(super) fn take(files: &mut Vec<(String, Vec<u8>)>, name: &str) -> BridgeResult<Vec<u8>> {
    let at = files
        .iter()
        .position(|(known, _)| known == name)
        .ok_or_else(|| missing(name))?;
    Ok(files.swap_remove(at).1)
}

pub(super) fn get<'a>(files: &'a [(String, Vec<u8>)], name: &str) -> BridgeResult<&'a [u8]> {
    files
        .iter()
        .find(|(known, _)| known == name)
        .map(|(_, bytes)| bytes.as_slice())
        .ok_or_else(|| missing(name))
}

fn text(bytes: &[u8], what: &str) -> BridgeResult<String> {
    String::from_utf8(bytes.to_vec())
        .map_err(|_| BridgeError::new("invalid_request", format!("the {what} is not UTF-8 text")))
}

/// The faces for a PDF's text: the embedded pack's, then those `setup` adds.
fn faces(setup: &Setup) -> BridgeResult<Vec<(Face, Vec<u8>)>> {
    let added: Vec<PathBuf> = setup.fonts_dirs.iter().map(PathBuf::from).collect();
    Ok(fonts::read_faces(&fonts::load(&added)?, &ROLES))
}

/// The markdown images the frame carries, by the path the markdown names.
fn images(
    files: &mut Vec<(String, Vec<u8>)>,
    names: &[String],
) -> BridgeResult<Vec<(String, Vec<u8>)>> {
    names
        .iter()
        .enumerate()
        .map(|(n, source)| Ok((source.clone(), take(files, &image_file(n))?)))
        .collect()
}

pub(super) fn read(
    ask: Ask,
    page_image: Option<ImageAsk>,
    files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    let document = get(&files, DOCUMENT)?;
    let reading = read::read(document, ask)?;
    let Some(asked) = page_image else {
        return Ok((
            Answer::PdfRead {
                reading,
                image: None,
            },
            Vec::new(),
        ));
    };
    let drawn = read::page_image(document, asked.page, asked.width)?;
    let size = ImageSize {
        width: drawn.width,
        height: drawn.height,
    };
    Ok((
        Answer::PdfRead {
            reading,
            image: Some(size),
        },
        vec![(IMAGE, drawn.png)],
    ))
}

pub(super) fn write(
    title: Option<&str>,
    author: Option<&str>,
    names: &[String],
    setup: &Setup,
    mut files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    let markdown = text(&take(&mut files, MARKDOWN)?, "markdown")?;
    let images = images(&mut files, names)?;
    let faces = faces(setup)?;
    let written = write::write(
        &markdown,
        &Write {
            title,
            author,
            images: &images,
            faces: &faces,
            today: setup.today,
        },
    )?;
    Ok((
        Answer::Written {
            pages: written.pages,
        },
        vec![(DOCUMENT, written.bytes)],
    ))
}

pub(super) fn edit(
    steps: &[EditStep],
    names: &[String],
    setup: &Setup,
    mut files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    edit::check(steps.len())?;
    let images = images(&mut files, names)?;
    // Fonts are read only when a step sets markdown.
    let sets_text = steps
        .iter()
        .any(|step| matches!(step, EditStep::Insert { markdown: true, .. }));
    let faces = if sets_text { faces(setup)? } else { Vec::new() };
    let mut markdowns = Vec::new();
    for step in steps {
        if let EditStep::Insert {
            file,
            markdown: true,
            ..
        } = step
        {
            markdowns.push((file.as_str(), text(get(&files, file)?, "markdown")?));
        }
    }
    let mut planned = Vec::with_capacity(steps.len());
    for step in steps {
        planned.push(match step {
            EditStep::Delete { pages } => Step::Delete(pages),
            EditStep::Rotate { pages, degrees } => Step::Rotate {
                pages,
                degrees: *degrees,
            },
            EditStep::Insert {
                at,
                file,
                markdown: true,
            } => Step::Insert {
                at: *at,
                pages: Pages::Markdown(
                    markdowns
                        .iter()
                        .find(|(name, _)| name == file)
                        .map(|(_, text)| text.as_str())
                        .ok_or_else(|| missing(file))?,
                ),
            },
            EditStep::Insert {
                at,
                file,
                markdown: false,
            } => Step::Insert {
                at: *at,
                pages: Pages::Pdf(get(&files, file)?),
            },
            EditStep::Merge { file } => Step::Merge(get(&files, file)?),
        });
    }
    let written = edit::edit(
        get(&files, DOCUMENT)?,
        &planned,
        &Write {
            title: None,
            author: None,
            images: &images,
            faces: &faces,
            today: setup.today,
        },
    )?;
    Ok((
        Answer::Written {
            pages: written.pages,
        },
        vec![(DOCUMENT, written.bytes)],
    ))
}
