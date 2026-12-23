//! Closed file invocation contracts; pages do not create separate admissions.
//! Owns: file intent, page bounds and result vocabulary; no persistence.
//! Serves: authenticated hub/broker file preparation, execution and receipts.
//! Settings: shared file/image size bounds; no operator configuration.
//! Depends on: file DTOs and grant actions. Native path enforcement belongs to the broker.
use super::{GrantAction, authority::token};
use crate::*;
use serde::{Deserialize, Serialize};

/// The remote file access this build speaks, answered to `RemoteRequest::FileCapabilities`.
/// Each version adds to the one before it (`.ai/machines/patterns/link.md`, rule 2):
/// - 1 ([`REMOTE_FILE_ACCESS_FIRST`]): the file tools, batches and images;
/// - 2 ([`REMOTE_FILE_ACCESS_JOBS`]): the PDF jobs (`read_pdf`, `write_pdf`, `edit_pdf`) and
///   search sessions (`search_start`, `search_read`, `search_stop`, `search_list`);
/// - 3 ([`REMOTE_FILE_ACCESS_XLSX`]): the Excel jobs (`read_xlsx`, `write_xlsx`, `edit_xlsx`);
/// - 4 ([`REMOTE_FILE_ACCESS_DOCX`]): the Word jobs (`read_docx`, `write_docx`, `edit_docx`);
/// - 5 ([`REMOTE_FILE_ACCESS_DOCUMENT_FILES`]): `read_file` and `get_file_info` on a `.pdf`,
///   `.xlsx` or `.docx`, which run in the render child (DOC7);
/// - 6 ([`REMOTE_FILE_ACCESS_CHUNKS`]): a whole file read and written in chunks, for the hub's
///   `file_copy` and its download and upload links (parity C7).
///
/// A hub sends an invocation only to a broker whose version is at least
/// [`FileInvocation::version`], so an older link never receives a shape it cannot parse.
pub const REMOTE_FILE_ACCESS_VERSION: u32 = REMOTE_FILE_ACCESS_CHUNKS;
/// The first remote file access version: every broker that answers file capabilities speaks it.
pub const REMOTE_FILE_ACCESS_FIRST: u32 = 1;
/// The version that adds document jobs (PDF) and search sessions.
pub const REMOTE_FILE_ACCESS_JOBS: u32 = 2;
/// The version that adds the Excel jobs: a broker that speaks 2 cannot read them.
pub const REMOTE_FILE_ACCESS_XLSX: u32 = 3;
/// The version that adds the Word jobs: a broker that speaks 3 cannot read them.
pub const REMOTE_FILE_ACCESS_DOCX: u32 = 4;
/// The version that reads documents through `read_file` (and their facts through
/// `get_file_info`): a broker that speaks 4 would answer a PDF's bytes as base64, and could not
/// parse `as` or `range`.
pub const REMOTE_FILE_ACCESS_DOCUMENT_FILES: u32 = 5;
/// The version that reads and writes a file in chunks (`file_chunk_read`, `file_chunk_write`).
pub const REMOTE_FILE_ACCESS_CHUNKS: u32 = 6;
/// The broker's answer to `search_list` under an account grant when the account holds no
/// search there: a list with no root names no path to admit, so the hub answers it as the
/// empty list it is.
pub const REFUSAL_NO_SEARCHES_HELD: &str = "search_none_held";
pub const MAX_FILE_BATCH: usize = 20;
pub const MAX_IMAGE_BYTES: u64 = 3_750_000;
pub const MAX_IMAGE_SIDE: u32 = 8000;
pub const MAX_FILE_PATH_BYTES: usize = 4096;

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
    // Version 4 (`REMOTE_FILE_ACCESS_DOCX`): the Word jobs.
    DocxRead(DocxReadInput),
    DocxWrite(DocxWriteInput),
    DocxEdit(DocxEditInput),
    SearchStart(SearchStartInput),
    SearchRead(SearchReadInput),
    SearchStop(SearchStopInput),
    SearchList(SearchListInput),
    // Version 6 (`REMOTE_FILE_ACCESS_CHUNKS`): a whole file in chunks.
    ChunkRead(ChunkReadInput),
    ChunkWrite(ChunkWriteInput),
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
            RequestBody::DocxRead(v) => Ok(Self::DocxRead(v)),
            RequestBody::DocxWrite(v) => Ok(Self::DocxWrite(v)),
            RequestBody::DocxEdit(v) => Ok(Self::DocxEdit(v)),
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
            RequestBody::FileChunkRead(v) => Ok(Self::ChunkRead(v)),
            RequestBody::FileChunkWrite(v) => Ok(Self::ChunkWrite(v)),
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
            Self::DocxRead(v) => RequestBody::DocxRead(v),
            Self::DocxWrite(v) => RequestBody::DocxWrite(v),
            Self::DocxEdit(v) => RequestBody::DocxEdit(v),
            Self::SearchStart(v) => RequestBody::SearchStart(v),
            Self::SearchRead(v) => RequestBody::SearchRead(v),
            Self::SearchStop(v) => RequestBody::SearchStop(v),
            Self::SearchList(v) => RequestBody::SearchList(v),
            Self::ChunkRead(v) => RequestBody::FileChunkRead(v),
            Self::ChunkWrite(v) => RequestBody::FileChunkWrite(v),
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
            | Self::XlsxRead(_)
            | Self::DocxRead(_)
            | Self::ChunkRead(_) => GrantAction::FileRead,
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
            | Self::XlsxEdit(_)
            | Self::DocxWrite(_)
            | Self::DocxEdit(_)
            | Self::ChunkWrite(_) => GrantAction::FileWrite,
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
            Self::DocxRead(v) => vec![&v.path],
            Self::DocxWrite(v) => std::iter::once(v.path.as_str())
                .chain(v.source_path.as_deref())
                .collect(),
            Self::DocxEdit(v) => std::iter::once(v.path.as_str())
                .chain(v.output_path.as_deref())
                .collect(),
            Self::SearchStart(v) => vec![&v.path],
            Self::SearchRead(_) | Self::SearchStop(_) | Self::SearchList(_) => Vec::new(),
            Self::ChunkRead(v) => vec![&v.path],
            Self::ChunkWrite(v) => vec![&v.path],
        }
    }
    /// Whether the broker runs this as a job (a document in its render child, a search
    /// session) rather than one call on the file system: every operation past version 1 but
    /// the chunks, which are plain reads and writes.
    pub fn is_job(&self) -> bool {
        match self {
            Self::ChunkRead(_) | Self::ChunkWrite(_) => false,
            other => other.version() > REMOTE_FILE_ACCESS_FIRST,
        }
    }
    /// The remote file access version a broker needs to run this operation.
    pub fn version(&self) -> u32 {
        match self {
            Self::Read(v) if v.document().is_some() => REMOTE_FILE_ACCESS_DOCUMENT_FILES,
            Self::Info(v) if v.document().is_some() => REMOTE_FILE_ACCESS_DOCUMENT_FILES,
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
            Self::DocxRead(_) | Self::DocxWrite(_) | Self::DocxEdit(_) => REMOTE_FILE_ACCESS_DOCX,
            Self::ChunkRead(_) | Self::ChunkWrite(_) => REMOTE_FILE_ACCESS_CHUNKS,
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
            | Self::XlsxEdit(XlsxEditInput { deadline_ms, .. })
            | Self::DocxRead(DocxReadInput { deadline_ms, .. })
            | Self::DocxWrite(DocxWriteInput { deadline_ms, .. })
            | Self::DocxEdit(DocxEditInput { deadline_ms, .. }) => {
                std::time::Duration::from_millis(render_deadline_ms(*deadline_ms))
            }
            Self::Read(v) => v.held_for(),
            Self::Info(v) => v.held_for(),
            Self::List(_)
            | Self::Search(_)
            | Self::Write(_)
            | Self::Edit(_)
            | Self::Mkdir(_)
            | Self::Move(_)
            | Self::Delete(_)
            | Self::SearchStart(_)
            | Self::SearchRead(_)
            | Self::SearchStop(_)
            | Self::SearchList(_)
            | Self::ChunkRead(_)
            | Self::ChunkWrite(_) => std::time::Duration::ZERO,
        }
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

mod guard;

#[cfg(test)]
mod tests;
