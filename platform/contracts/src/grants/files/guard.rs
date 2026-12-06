//! Account grants require explicit guards: which file operations may replace or change a
//! file under an account's grant, and only with the checksum of what was read (or a
//! create). Local trusted IPC keeps its own contract (`files/write`).
use super::*;

/// What a PDF write or edit without its guard is told, under an account grant.
const PDF_GUARD: &str = "read_pdf (or get_file_info with sha256=true) gives a PDF's sha256: write_pdf replaces an existing file only with it as expected_sha256, edit_pdf changes a PDF in place only with it, and edit_pdf into output_path never overwrites (delete the old file with its sha256 first)";
/// What an Excel write or edit without its guard is told, under an account grant.
const XLSX_GUARD: &str = "read_xlsx (or get_file_info with sha256=true) gives a workbook's sha256: write_xlsx replaces an existing file only with it as expected_sha256, edit_xlsx changes a workbook in place only with it, and edit_xlsx into output_path never overwrites (delete the old file with its sha256 first)";
/// What a Word write or edit without its guard is told, under an account grant.
const DOCX_GUARD: &str = "read_docx (or get_file_info with sha256=true) gives a document's sha256: write_docx replaces an existing file only with it as expected_sha256, edit_docx changes a document in place only with it, and edit_docx into output_path never overwrites (delete the old file with its sha256 first)";

impl FileOperation {
    /// Account grants require explicit guards. Local trusted IPC retains its own contract.
    pub fn require_guard(&self) -> BridgeResult<()> {
        // A new file is its own guard; replacing one needs the checksum it was read at. An
        // edit in place needs the checksum of the file that was read; into `output_path`, it
        // never goes over a file nobody guarded (delete it with its sha256 first, as a move
        // does).
        let written = |expected: &Option<String>, overwrite: bool| match expected {
            Some(sha) => whole_sha(sha),
            None => !overwrite,
        };
        let edited =
            |output: &Option<String>, expected: &Option<String>, overwrite: bool| match output {
                None => expected.as_deref().is_some_and(whole_sha),
                Some(_) => !overwrite && expected.as_deref().is_none_or(whole_sha),
            };
        let document = match self {
            Self::PdfWrite(v) => Some((written(&v.expected_sha256, v.overwrite), PDF_GUARD)),
            Self::PdfEdit(v) => Some((
                edited(&v.output_path, &v.expected_sha256, v.overwrite),
                PDF_GUARD,
            )),
            Self::XlsxWrite(v) => Some((written(&v.expected_sha256, v.overwrite), XLSX_GUARD)),
            Self::XlsxEdit(v) => Some((
                edited(&v.output_path, &v.expected_sha256, v.overwrite),
                XLSX_GUARD,
            )),
            Self::DocxWrite(v) => Some((written(&v.expected_sha256, v.overwrite), DOCX_GUARD)),
            Self::DocxEdit(v) => Some((
                edited(&v.output_path, &v.expected_sha256, v.overwrite),
                DOCX_GUARD,
            )),
            _ => None,
        };
        if let Some((guarded, guard)) = document {
            if !guarded {
                return Err(BridgeError::new("file_guard_required", guard));
            }
            return Ok(());
        }
        let guarded = match self {
            Self::Write(v) => match &v.expected_sha256 {
                Some(sha) => whole_sha(sha),
                None => v.mode == WriteMode::Create,
            },
            // A move that overwrites would replace a destination nobody guarded: under an
            // account grant, delete the destination with its own sha256 first, then move.
            Self::Move(v) => !v.overwrite && v.expected_sha256.as_deref().is_some_and(whole_sha),
            Self::Delete(v) => whole_sha(&v.expected_sha256),
            // A new file is its own guard; replacing one needs its checksum.
            Self::ChunkWrite(v) => v.expected_sha256.as_deref().is_none_or(whole_sha),
            Self::Edit(v) => !v.old_text.is_empty() && v.expected_replacements > 0,
            // A page image must name a new file; the broker refuses an existing one.
            Self::Read(_)
            | Self::List(_)
            | Self::Info(_)
            | Self::Search(_)
            | Self::Mkdir(_)
            | Self::PdfRead(_)
            | Self::PdfWrite(_)
            | Self::PdfEdit(_)
            | Self::XlsxRead(_)
            | Self::XlsxWrite(_)
            | Self::XlsxEdit(_)
            | Self::DocxRead(_)
            | Self::DocxWrite(_)
            | Self::DocxEdit(_)
            | Self::SearchStart(_)
            | Self::SearchRead(_)
            | Self::SearchStop(_)
            | Self::SearchList(_)
            | Self::ChunkRead(_) => true,
        };
        if !guarded {
            return Err(BridgeError::new(
                "file_guard_required",
                "get_file_info with sha256=true supplies a whole-file guard; create uses mode=create, an edit needs nonempty exact text and a positive replacement count, and a move never overwrites (delete the destination with its sha256 first)",
            ));
        }
        Ok(())
    }
}
