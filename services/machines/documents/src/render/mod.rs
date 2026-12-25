//! The render child: `devagotchi render` reads one job from stdin, runs it, writes one answer
//! to stdout, and exits (pattern D3). The broker starts it under a memory cap and a deadline
//! (`devagotchi-machine-engine`'s bounded child), so a hostile or huge file kills this
//! process, never the broker. Every format's read, write and edit runs here, one path for all.
//!
//! Owns: no state; one job per process.
//! Serves: `devagotchi render` ([`cli`]), hidden from the usage text: the broker runs it, not
//! a person. Jobs: [`Job::Probe`] (the crate's version, to check the child starts and
//! answers), the PDF verbs ([`Job::PdfRead`], [`Job::PdfWrite`], [`Job::PdfEdit`], run in
//! `pdf.rs`) and the Excel verbs ([`Job::XlsxRead`], [`Job::XlsxWrite`], [`Job::XlsxEdit`],
//! run in `xlsx.rs`) and the Word verbs ([`Job::DocxRead`], [`Job::DocxWrite`],
//! [`Job::DocxEdit`], run in `docx.rs`); `read_file` on a PDF ([`Job::PdfShow`]) and
//! `get_file_info`'s facts ([`Job::Facts`]), run in `shown.rs` (DOC7).
//! Settings: none; the deadline and memory are the broker's `documents` settings, applied
//! from outside the process.
//! Depends on: [`frame`] for the framing, `devagotchi-contracts` for the refusal codes,
//! `crate::pdf` for the PDF jobs and `crate::fonts` for their faces, `crate::xlsx` for the
//! Excel jobs, `crate::docx` for the Word jobs; stdin and stdout, here
//! and in `crate::fonts` only (pattern D2).

mod docx;
pub mod frame;
mod pdf;
mod shown;
mod xlsx;

pub use docx::EDIT;
pub use pdf::{EditStep, ImageAsk, ImageSize, Setup, image_file, pages_file};
pub use shown::{PICTURES, SHOWN};
pub use xlsx::{ROWS, SHEETS, SOURCE};

use std::ffi::OsString;
use std::io::{Read, Write};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

/// One job the child runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "job", rename_all = "snake_case", deny_unknown_fields)]
pub enum Job {
    /// Answer [`Answer::Probe`] with this build's version: the child started, read a frame
    /// and wrote one.
    Probe {},
    /// Read the PDF in the file [`DOCUMENT`]; with `page_image`, also draw a page into the
    /// answer's file [`IMAGE`].
    PdfRead {
        ask: crate::pdf::read::Ask,
        page_image: Option<ImageAsk>,
    },
    /// Make a PDF from the markdown in the file [`MARKDOWN`], whose images (by the path the
    /// markdown names) are the files [`image_file`]`(n)`, in `images`' order.
    PdfWrite {
        title: Option<String>,
        author: Option<String>,
        images: Vec<String>,
        setup: Setup,
    },
    /// Apply `steps` to the PDF in the file [`DOCUMENT`]; a step's pages are the file
    /// [`pages_file`]`(n)` it names, and markdown images are as for `PdfWrite`.
    PdfEdit {
        steps: Vec<EditStep>,
        images: Vec<String>,
        setup: Setup,
    },
    /// Read the workbook in the file [`DOCUMENT`].
    XlsxRead { ask: crate::xlsx::read::Ask },
    /// Make a workbook from the sheets in the file [`SHEETS`] (JSON), or from the CSV in the
    /// file [`SOURCE`] as one sheet named `sheet`; `today` is its creation date.
    XlsxWrite {
        literal_strings: bool,
        sheet: Option<String>,
        today: crate::pdf::world::Day,
    },
    /// Write the rows in the file [`ROWS`] (JSON) into `range` of the workbook in the file
    /// [`DOCUMENT`].
    XlsxEdit {
        range: String,
        literal_strings: bool,
    },
    /// Read the Word document in the file [`DOCUMENT`].
    DocxRead { ask: crate::docx::read::Ask },
    /// Make a Word document from the markdown in the file [`MARKDOWN`], whose images are the
    /// files [`image_file`]`(n)`, in `images`' order; `today` is its creation date.
    DocxWrite {
        title: Option<String>,
        author: Option<String>,
        images: Vec<String>,
        today: crate::pdf::world::Day,
    },
    /// Make the edit in the file [`EDIT`] (JSON) to the Word document in the file
    /// [`DOCUMENT`].
    DocxEdit {},
    /// Show the PDF in the file [`DOCUMENT`] page by page, as `read_file` does: the answer's
    /// files are [`SHOWN`] and [`PICTURES`].
    PdfShow { ask: crate::pdf::shown::Ask },
    /// What the document in the file [`DOCUMENT`] holds, for `get_file_info`.
    Facts {
        format: devagotchi_contracts::DocumentFormat,
    },
}

/// The frame file holding the document a job reads or edits, or a write or edit answers.
pub const DOCUMENT: &str = "document";
/// The frame file holding a write's markdown.
pub const MARKDOWN: &str = "markdown";
/// The frame file holding the PNG a read drew.
pub const IMAGE: &str = "image";

/// What the child answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    /// The probe's answer.
    Probe { version: String },
    /// What a PDF read found; the drawn page, when asked, is the file [`IMAGE`].
    PdfRead {
        reading: crate::pdf::read::Reading,
        image: Option<ImageSize>,
    },
    /// A PDF written or edited: the file [`DOCUMENT`], and its page count.
    Written { pages: u32 },
    /// What a workbook read found.
    XlsxRead { reading: crate::xlsx::read::Reading },
    /// A workbook written or edited: the file [`DOCUMENT`], its sheets and the cells put.
    XlsxWritten { sheets: u32, cells: u64 },
    /// What a Word read found.
    DocxRead { reading: crate::docx::read::Reading },
    /// A Word document written or edited: the file [`DOCUMENT`]; an edit says the part it
    /// changed and how many times.
    DocxWritten {
        part: Option<String>,
        replacements: Option<u32>,
    },
    /// What a PDF showed: the files [`SHOWN`] and [`PICTURES`].
    PdfShown {},
    /// What a document holds.
    Facts {
        facts: devagotchi_contracts::DocumentFacts,
    },
    /// A coded refusal (`devagotchi-contracts`' document refusal codes): the job, or the
    /// frame it came in, could not be run.
    Refused { code: String, message: String },
}

/// Runs the job read from `input` and writes its answer to `output`. A frame that cannot be
/// read is answered with a refusal, never a panic. Fails only when the answer cannot be
/// written.
pub fn serve(input: &mut impl Read, output: &mut impl Write) -> std::io::Result<()> {
    let (answer, files) = match frame::read::<Job>(input).and_then(|(job, files)| run(job, files)) {
        Ok(answered) => answered,
        Err(refused) => (
            Answer::Refused {
                code: refused.code,
                message: refused.message,
            },
            Vec::new(),
        ),
    };
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (*name, bytes.as_slice()))
        .collect();
    frame::write(output, &answer, &files)
}

/// An answer and the files it carries.
type Answered = (Answer, Vec<(&'static str, Vec<u8>)>);

fn run(job: Job, files: Vec<(String, Vec<u8>)>) -> devagotchi_contracts::BridgeResult<Answered> {
    match job {
        Job::Probe {} => Ok((
            Answer::Probe {
                version: env!("CARGO_PKG_VERSION").into(),
            },
            Vec::new(),
        )),
        Job::PdfRead { ask, page_image } => pdf::read(ask, page_image, files),
        Job::PdfWrite {
            title,
            author,
            images,
            setup,
        } => pdf::write(title.as_deref(), author.as_deref(), &images, &setup, files),
        Job::PdfEdit {
            steps,
            images,
            setup,
        } => pdf::edit(&steps, &images, &setup, files),
        Job::XlsxRead { ask } => xlsx::read(&ask, files),
        Job::XlsxWrite {
            literal_strings,
            sheet,
            today,
        } => xlsx::write(literal_strings, sheet.as_deref(), today, files),
        Job::XlsxEdit {
            range,
            literal_strings,
        } => xlsx::edit(&range, literal_strings, files),
        Job::DocxRead { ask } => docx::read(&ask, files),
        Job::DocxWrite {
            title,
            author,
            images,
            today,
        } => docx::write(title.as_deref(), author.as_deref(), &images, today, files),
        Job::DocxEdit {} => docx::edit(files),
        Job::PdfShow { ask } => shown::show(ask, files),
        Job::Facts { format } => shown::facts(format, files),
    }
}

/// `devagotchi render`: one job on stdin, one answer on stdout. It takes no arguments. Exit
/// 0 once an answer is written (a refusal is an answer), 64 for arguments, 74 when stdout
/// could not take the answer.
pub fn cli(args: Vec<OsString>) -> ExitCode {
    if !args.is_empty() {
        eprintln!(
            "devagotchi render: takes no arguments; the broker starts it with one job on stdin"
        );
        return ExitCode::from(64);
    }
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    match serve(&mut input, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "devagotchi render{}: the answer could not be written: {error}",
                request_id()
            );
            ExitCode::from(74)
        }
    }
}

/// ` <request id>` when the broker gave the job its call's id (D2), so what the child says
/// reaches the broker's log under that call.
fn request_id() -> String {
    std::env::var(devagotchi_contracts::REQUEST_ID_ENV)
        .ok()
        .filter(|id| devagotchi_contracts::valid_request_id(id))
        .map(|id| format!(" {id}"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
