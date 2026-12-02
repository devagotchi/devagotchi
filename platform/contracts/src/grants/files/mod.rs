//! Closed file invocation contracts; pages do not create separate admissions.
//! Owns: file intent, page bounds and result vocabulary; no persistence.
//! Serves: authenticated hub/broker file preparation, execution and receipts.
//! Settings: shared file/image size bounds; no operator configuration.
//! Depends on: file DTOs and grant actions. Native path enforcement belongs to the broker.
use super::{GrantAction, authority::token};
use crate::*;
use serde::{Deserialize, Serialize};

/// The remote file access this build speaks, answered to `RemoteRequest::FileCapabilities`.
/// Each version adds to the one before it (`.ai/patterns/link.md`, rule 2):
/// - 1 ([`REMOTE_FILE_ACCESS_FIRST`]): the file tools, batches and images;
/// - 2 ([`REMOTE_FILE_ACCESS_JOBS`]): the PDF jobs (`read_pdf`, `write_pdf`, `edit_pdf`) and
///   search sessions (`search_start`, `search_read`, `search_stop`, `search_list`);
/// - 3 ([`REMOTE_FILE_ACCESS_XLSX`]): the Excel jobs (`read_xlsx`, `write_xlsx`, `edit_xlsx`).
///
/// A hub sends an invocation only to a broker whose version is at least
/// [`FileInvocation::version`], so an older link never receives a shape it cannot parse.
pub const REMOTE_FILE_ACCESS_VERSION: u32 = REMOTE_FILE_ACCESS_XLSX;
/// The first remote file access version: every broker that answers file capabilities speaks it.
pub const REMOTE_FILE_ACCESS_FIRST: u32 = 1;
/// The version that adds document jobs (PDF) and search sessions.
pub const REMOTE_FILE_ACCESS_JOBS: u32 = 2;
/// The version that adds the Excel jobs: a broker that speaks 2 cannot read them.
pub const REMOTE_FILE_ACCESS_XLSX: u32 = 3;
/// The broker's answer to `search_list` under an account grant when the account holds no
/// search there: a list with no root names no path to admit, so the hub answers it as the
/// empty list it is.
pub const REFUSAL_NO_SEARCHES_HELD: &str = "search_none_held";
pub const MAX_FILE_BATCH: usize = 20;
pub const MAX_IMAGE_BYTES: u64 = 3_750_000;
pub const MAX_IMAGE_SIDE: u32 = 8000;
pub const MAX_FILE_PATH_BYTES: usize = 4096;
/// What a PDF write or edit without its guard is told, under an account grant.
const PDF_GUARD: &str = "read_pdf (or get_file_info with sha256=true) gives a PDF's sha256: write_pdf replaces an existing file only with it as expected_sha256, edit_pdf changes a PDF in place only with it, and edit_pdf into output_path never overwrites (delete the old file with its sha256 first)";
/// What an Excel write or edit without its guard is told, under an account grant.
const XLSX_GUARD: &str = "read_xlsx (or get_file_info with sha256=true) gives a workbook's sha256: write_xlsx replaces an existing file only with it as expected_sha256, edit_xlsx changes a workbook in place only with it, and edit_xlsx into output_path never overwrites (delete the old file with its sha256 first)";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "method",
    content = "params",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum FileOperation {
    Read(FileReadInput),
    List(FileListInput),
    Info(FileInfoInput),
    Search(FileSearchInput),
    Write(FileWriteInput),
    Edit(FileEditInput),
    Mkdir(DirectoryInput),
    Move(FileMoveInput),
    Delete(FileDeleteInput),
    // Version 2 (`REMOTE_FILE_ACCESS_JOBS`): document jobs and search sessions.
    PdfRead(PdfReadInput),
    PdfWrite(PdfWriteInput),
    PdfEdit(PdfEditInput),
    // Version 3 (`REMOTE_FILE_ACCESS_XLSX`): the Excel jobs.
    XlsxRead(XlsxReadInput),
    XlsxWrite(XlsxWriteInput),
    XlsxEdit(XlsxEditInput),
    SearchStart(SearchStartInput),
    SearchRead(SearchReadInput),
    SearchStop(SearchStopInput),
    SearchList(SearchListInput),
}
impl FileOperation {
    pub fn from_request(request: RequestBody) -> BridgeResult<Self> {
        match request {
            RequestBody::FileRead(v) => Ok(Self::Read(v)),
            RequestBody::FileList(v) => Ok(Self::List(v)),
            RequestBody::FileInfo(v) => Ok(Self::Info(v)),
            RequestBody::FileSearch(v) => Ok(Self::Search(v)),
            RequestBody::FileWrite(v) => Ok(Self::Write(v)),
            RequestBody::FileEdit(v) => Ok(Self::Edit(v)),
            RequestBody::FileMkdir(v) => Ok(Self::Mkdir(v)),
            RequestBody::FileMove(v) => Ok(Self::Move(v)),
            RequestBody::FileDelete(v) => Ok(Self::Delete(v)),
            RequestBody::PdfRead(v) => Ok(Self::PdfRead(v)),
            RequestBody::PdfWrite(v) => Ok(Self::PdfWrite(v)),
            RequestBody::PdfEdit(v) => Ok(Self::PdfEdit(v)),
            RequestBody::XlsxRead(v) => Ok(Self::XlsxRead(v)),
            RequestBody::XlsxWrite(v) => Ok(Self::XlsxWrite(v)),
            RequestBody::XlsxEdit(v) => Ok(Self::XlsxEdit(v)),
            // The broker names who owns a search from the grant's authority, never from the
            // invocation, so the invocation carries no caller.
            RequestBody::SearchStart(v) => {
                Ok(Self::SearchStart(SearchStartInput { caller: None, ..v }))
            }
            RequestBody::SearchRead(v) => {
                Ok(Self::SearchRead(SearchReadInput { caller: None, ..v }))
            }
            RequestBody::SearchStop(v) => {
                Ok(Self::SearchStop(SearchStopInput { caller: None, ..v }))
            }
            RequestBody::SearchList(_) => Ok(Self::SearchList(SearchListInput { caller: None })),
            other => Err(invalid(format!("not a file operation: {}", other.target()))),
        }
    }
    pub fn request(self) -> RequestBody {
        match self {
            Self::Read(v) => RequestBody::FileRead(v),
            Self::List(v) => RequestBody::FileList(v),
            Self::Info(v) => RequestBody::FileInfo(v),
            Self::Search(v) => RequestBody::FileSearch(v),
            Self::Write(v) => RequestBody::FileWrite(v),
            Self::Edit(v) => RequestBody::FileEdit(v),
            Self::Mkdir(v) => RequestBody::FileMkdir(v),
            Self::Move(v) => RequestBody::FileMove(v),
            Self::Delete(v) => RequestBody::FileDelete(v),
            Self::PdfRead(v) => RequestBody::PdfRead(v),
            Self::PdfWrite(v) => RequestBody::PdfWrite(v),
            Self::PdfEdit(v) => RequestBody::PdfEdit(v),
            Self::XlsxRead(v) => RequestBody::XlsxRead(v),
            Self::XlsxWrite(v) => RequestBody::XlsxWrite(v),
            Self::XlsxEdit(v) => RequestBody::XlsxEdit(v),
            Self::SearchStart(v) => RequestBody::SearchStart(v),
            Self::SearchRead(v) => RequestBody::SearchRead(v),
            Self::SearchStop(v) => RequestBody::SearchStop(v),
            Self::SearchList(v) => RequestBody::SearchList(v),
        }
    }
    pub fn action(&self) -> GrantAction {
        match self {
            Self::Read(_)
            | Self::List(_)
            | Self::Info(_)
            | Self::Search(_)
            | Self::SearchStart(_)
            | Self::SearchRead(_)
            | Self::SearchStop(_)
            | Self::SearchList(_)
            | Self::XlsxRead(_) => GrantAction::FileRead,
            // A page image is a new file: drawing one writes.
            Self::PdfRead(v) if v.page_image.is_none() => GrantAction::FileRead,
            Self::Write(_)
            | Self::Edit(_)
            | Self::Mkdir(_)
            | Self::Move(_)
            | Self::Delete(_)
            | Self::PdfRead(_)
            | Self::PdfWrite(_)
            | Self::PdfEdit(_)
            | Self::XlsxWrite(_)
            | Self::XlsxEdit(_) => GrantAction::FileWrite,
        }
    }
    /// Every path the input names, checked against the grant before admission. What a named
    /// file names in turn (a markdown file's images, a search session's root) only the broker
    /// can read; it adds those to the admitted call when it prepares it (`Scope::project`).
    pub fn paths(&self) -> Vec<&str> {
        match self {
            Self::Read(v) => vec![&v.path],
            Self::List(v) => vec![&v.path],
            Self::Info(v) => vec![&v.path],
            Self::Search(v) => vec![&v.path],
            Self::Write(v) => vec![&v.path],
            Self::Edit(v) => vec![&v.path],
            Self::Mkdir(v) => vec![&v.path],
            Self::Move(v) => vec![&v.source, &v.destination],
            Self::Delete(v) => vec![&v.path],
            Self::PdfRead(v) => std::iter::once(v.path.as_str())
                .chain(v.page_image.as_ref().map(|image| image.into.as_str()))
                .collect(),
            Self::PdfWrite(v) => std::iter::once(v.path.as_str())
                .chain(v.source_path.as_deref())
                .collect(),
            Self::PdfEdit(v) => std::iter::once(v.path.as_str())
                .chain(v.output_path.as_deref())
                .chain(v.operations.iter().filter_map(|operation| match operation {
                    PdfOperation::Insert { source_path, .. } => source_path.as_deref(),
                    PdfOperation::Merge { source_path } => Some(source_path.as_str()),
                    PdfOperation::Delete { .. } | PdfOperation::Rotate { .. } => None,
                }))
                .collect(),
            Self::XlsxRead(v) => vec![&v.path],
            Self::XlsxWrite(v) => std::iter::once(v.path.as_str())
                .chain(v.source_path.as_deref())
                .collect(),
            Self::XlsxEdit(v) => std::iter::once(v.path.as_str())
                .chain(v.output_path.as_deref())
                .collect(),
            Self::SearchStart(v) => vec![&v.path],
            Self::SearchRead(_) | Self::SearchStop(_) | Self::SearchList(_) => Vec::new(),
        }
    }
    /// The remote file access version a broker needs to run this operation.
    pub fn version(&self) -> u32 {
        match self {
            Self::Read(_)
            | Self::List(_)
            | Self::Info(_)
            | Self::Search(_)
            | Self::Write(_)
            | Self::Edit(_)
            | Self::Mkdir(_)
            | Self::Move(_)
            | Self::Delete(_) => REMOTE_FILE_ACCESS_FIRST,
            Self::PdfRead(_)
            | Self::PdfWrite(_)
            | Self::PdfEdit(_)
            | Self::SearchStart(_)
            | Self::SearchRead(_)
            | Self::SearchStop(_)
            | Self::SearchList(_) => REMOTE_FILE_ACCESS_JOBS,
            Self::XlsxRead(_) | Self::XlsxWrite(_) | Self::XlsxEdit(_) => REMOTE_FILE_ACCESS_XLSX,
        }
    }
    /// How long past the IPC deadline its answer may take: a document job holds for its
    /// render deadline, as the same request does locally (`RequestBody::held_for`).
    pub fn held_for(&self) -> std::time::Duration {
        match self {
            Self::PdfRead(PdfReadInput { deadline_ms, .. })
            | Self::PdfWrite(PdfWriteInput { deadline_ms, .. })
            | Self::PdfEdit(PdfEditInput { deadline_ms, .. })
            | Self::XlsxRead(XlsxReadInput { deadline_ms, .. })
            | Self::XlsxWrite(XlsxWriteInput { deadline_ms, .. })
            | Self::XlsxEdit(XlsxEditInput { deadline_ms, .. }) => {
                std::time::Duration::from_millis(render_deadline_ms(*deadline_ms))
            }
            Self::Read(_)
            | Self::List(_)
            | Self::Info(_)
            | Self::Search(_)
            | Self::Write(_)
            | Self::Edit(_)
            | Self::Mkdir(_)
            | Self::Move(_)
            | Self::Delete(_)
            | Self::SearchStart(_)
            | Self::SearchRead(_)
            | Self::SearchStop(_)
            | Self::SearchList(_) => std::time::Duration::ZERO,
        }
    }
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
            | Self::SearchStart(_)
            | Self::SearchRead(_)
            | Self::SearchStop(_)
            | Self::SearchList(_) => true,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FileIntent {
    Operation {
        operation: FileOperation,
    },
    Batch {
        paths: Vec<String>,
        max_bytes: usize,
    },
    Image {
        path: String,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileInvocation {
    pub key: String,
    pub intent: FileIntent,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case", deny_unknown_fields)]
pub enum FileStep {
    Operation {},
    Read { input: FileReadInput },
}

/// A durable mutation result includes refusals so a retry cannot change its outcome.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "status",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum FileOutcome {
    Ok(ResponseBody),
    Error(BridgeError),
}
impl FileOutcome {
    pub fn into_result(self) -> BridgeResult<ResponseBody> {
        match self {
            Self::Ok(response) => Ok(response),
            Self::Error(error) => Err(error),
        }
    }
    pub fn error_code(&self) -> Option<&str> {
        match self {
            Self::Ok(_) => None,
            Self::Error(error) => Some(&error.code),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum FileExecutionState {
    Active {
        expires_at: i64,
    },
    Finished {
        error_code: Option<String>,
    },
    /// A durable pending mutation has no provable result. Never execute it again.
    Uncertain {},
    Retired {},
}
impl FileInvocation {
    /// The remote file access version a broker needs to run this invocation.
    pub fn version(&self) -> u32 {
        match &self.intent {
            FileIntent::Operation { operation } => operation.version(),
            FileIntent::Batch { .. } | FileIntent::Image { .. } => REMOTE_FILE_ACCESS_FIRST,
        }
    }
    /// How long past the IPC deadline its answer may take ([`FileOperation::held_for`]).
    pub fn held_for(&self) -> std::time::Duration {
        match &self.intent {
            FileIntent::Operation { operation } => operation.held_for(),
            FileIntent::Batch { .. } | FileIntent::Image { .. } => std::time::Duration::ZERO,
        }
    }
    pub fn action(&self) -> GrantAction {
        match &self.intent {
            FileIntent::Operation { operation } => operation.action(),
            FileIntent::Batch { .. } | FileIntent::Image { .. } => GrantAction::FileRead,
        }
    }
    pub fn paths(&self) -> Vec<&str> {
        match &self.intent {
            FileIntent::Operation { operation } => operation.paths(),
            FileIntent::Batch { paths, .. } => paths.iter().map(String::as_str).collect(),
            FileIntent::Image { path } => vec![path],
        }
    }
    pub fn max_pages(&self) -> usize {
        match &self.intent {
            FileIntent::Operation { .. } => 1,
            FileIntent::Batch { paths, .. } => paths.len(),
            // The existing image helper may realign one UTF-8 boundary per page.
            FileIntent::Image { .. } => {
                2 * MAX_IMAGE_BYTES.div_ceil(MAX_FILE_READ_BYTES as u64) as usize + 1
            }
        }
    }
    pub fn validate(&self) -> BridgeResult<()> {
        if !token(&self.key, MAX_OPERATION_KEY_BYTES) {
            return Err(invalid(
                "file invocation needs a bounded retry key without control characters",
            ));
        }
        if self
            .paths()
            .iter()
            .any(|p| !token(p, MAX_FILE_PATH_BYTES) || p.trim().is_empty())
        {
            return Err(invalid(
                "file paths must be bounded nonempty names without control characters",
            ));
        }
        match &self.intent {
            FileIntent::Operation { operation } => operation.require_guard(),
            FileIntent::Batch { paths, max_bytes } => {
                if !(1..=MAX_FILE_BATCH).contains(&paths.len())
                    || !(1..=MAX_FILE_READ_BYTES).contains(max_bytes)
                {
                    return Err(invalid("file batch count or page size exceeds its bound"));
                }
                Ok(())
            }
            FileIntent::Image { .. } => Ok(()),
        }
    }
    /// Derive the actual request; a page cannot widen its immutable invocation.
    pub fn request_for(&self, step: &FileStep) -> BridgeResult<FileOperation> {
        self.validate()?;
        match (&self.intent, step) {
            (FileIntent::Operation { operation }, FileStep::Operation {}) => Ok(operation.clone()),
            (FileIntent::Batch { paths, max_bytes }, FileStep::Read { input })
                if paths.contains(&input.path)
                    && input.offset == 0
                    && input.max_bytes == *max_bytes
                    && input.start_line.is_none()
                    && input.line_count.is_none() =>
            {
                Ok(FileOperation::Read(input.clone()))
            }
            (FileIntent::Image { path }, FileStep::Read { input })
                if input.path == *path
                    && input.offset >= 0
                    && (input.offset as u64) < MAX_IMAGE_BYTES
                    && input.max_bytes == MAX_FILE_READ_BYTES
                    && input.start_line.is_none()
                    && input.line_count.is_none() =>
            {
                let mut input = input.clone();
                input.max_bytes = input
                    .max_bytes
                    .min((MAX_IMAGE_BYTES - input.offset as u64) as usize);
                Ok(FileOperation::Read(input))
            }
            _ => Err(BridgeError::new(
                "authority_mismatch",
                "file page differs from its admitted intent",
            )),
        }
    }
}

pub fn whole_sha(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}
fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

#[cfg(test)]
mod tests;
