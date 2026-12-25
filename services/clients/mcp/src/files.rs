//! `read_multiple_files`: several files in one call, over whatever reaches the broker (this
//! machine's local IPC, or the hub's link to a machine). Each is one bounded read; a file
//! that cannot be read is reported beside the others, never failing the call. The answer holds
//! at most [`MAX_BATCH_BYTES`] of contents in all (token economy, TOK4): a file past that is not
//! read, and says so.

use std::future::Future;

use devagotchi_contracts::{
    AnswerDetail, BridgeError, DocumentFormat, FileContent, FileReadInput, MAX_FILE_READ_BYTES,
    ReadAs, RequestBody, ResponseBody,
};
use schemars::JsonSchema;
use serde::Serialize;

use crate::unexpected;

/// Most files one call reads.
pub const MAX_FILES: usize = devagotchi_contracts::MAX_FILE_BATCH;
/// Most bytes of contents one answer holds, all its files together.
pub const MAX_BATCH_BYTES: usize = 64 * 1024;
/// The code of a file left unread because the answer was full.
pub const ANSWER_FULL: &str = "answer_full";

#[derive(Debug, Serialize, JsonSchema)]
pub struct FileResult {
    /// The path as it was asked for.
    pub path: String,
    /// The file's first page (read on with read_file from `next_offset`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<FileContent>,
    /// Why this file could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BridgeError>,
    /// When the page is not the whole file: how much is left, and how to read it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Files {
    /// One entry per path, in the order asked.
    pub files: Vec<FileResult>,
}

/// Read the first `max_bytes` (1..=24576) of each of `paths` (1..=20) through `call`.
pub async fn read_many<C, F>(
    call: C,
    paths: Vec<String>,
    max_bytes: Option<usize>,
    detail: AnswerDetail,
) -> Result<Files, BridgeError>
where
    C: Fn(RequestBody) -> F,
    F: Future<Output = Result<ResponseBody, BridgeError>>,
{
    read_many_with(call, paths, max_bytes, detail, false).await
}

/// A granted composite must abort on authority/transport failure, never return earlier
/// private pages as a successful partial response after the credential has ended.
pub async fn read_many_authorized<C, F>(
    call: C,
    paths: Vec<String>,
    max_bytes: Option<usize>,
    detail: AnswerDetail,
) -> Result<Files, BridgeError>
where
    C: Fn(RequestBody) -> F,
    F: Future<Output = Result<ResponseBody, BridgeError>>,
{
    read_many_with(call, paths, max_bytes, detail, true).await
}

/// The bytes of contents `content` puts in the answer.
fn weight(content: &FileContent) -> usize {
    content.text.as_ref().map_or(0, String::len)
        + content.bytes_base64.as_ref().map_or(0, String::len)
}

async fn read_many_with<C, F>(
    call: C,
    paths: Vec<String>,
    max_bytes: Option<usize>,
    detail: AnswerDetail,
    authorized: bool,
) -> Result<Files, BridgeError>
where
    C: Fn(RequestBody) -> F,
    F: Future<Output = Result<ResponseBody, BridgeError>>,
{
    let max_bytes = max_bytes.unwrap_or_else(devagotchi_contracts::default_file_read_bytes);
    if !(1..=MAX_FILES).contains(&paths.len()) {
        return Err(BridgeError::new(
            "invalid_request",
            format!("paths must hold 1..={MAX_FILES} files"),
        ));
    }
    if !(1..=MAX_FILE_READ_BYTES).contains(&max_bytes) {
        return Err(BridgeError::new(
            "invalid_request",
            format!("max_bytes_each must be 1..={MAX_FILE_READ_BYTES}"),
        ));
    }
    let mut files = Vec::with_capacity(paths.len());
    let mut used = 0;
    for path in paths {
        // A document is shown page by page by read_file (DOC7), not as bytes here.
        if DocumentFormat::of(&path).is_some() {
            files.push(FileResult {
                path,
                content: None,
                error: Some(BridgeError::new(
                    "invalid_request",
                    "a .pdf, .xlsx or .docx is read with read_file, which shows its pages, rows or outline",
                )),
                next: None,
            });
            continue;
        }
        if used >= MAX_BATCH_BYTES {
            files.push(FileResult {
                path,
                content: None,
                error: Some(BridgeError::new(
                    ANSWER_FULL,
                    format!(
                        "not read: this answer already holds {MAX_BATCH_BYTES} bytes of files; read it with read_file, or ask for fewer files or a smaller max_bytes_each"
                    ),
                )),
                next: None,
            });
            continue;
        }
        let read = call(RequestBody::FileRead(FileReadInput {
            path: path.clone(),
            offset: 0,
            max_bytes,
            start_line: None,
            line_count: None,
            read_as: ReadAs::Auto,
            range: None,
        }))
        .await;
        let (content, error) = match read {
            Ok(ResponseBody::File(content)) => (Some(content), None),
            Ok(other) => (None, Some(unexpected("file", &other))),
            Err(error) => {
                if authorized
                    && !matches!(
                        error.code.as_str(),
                        "path_not_found"
                            | "not_a_file"
                            | "io_error"
                            | "permission_denied"
                            | "file_busy"
                            | "changed_since_read"
                            | "changed_while_reading"
                            | "too_far"
                            | "file_timeout"
                    )
                {
                    return Err(error);
                }
                (None, Some(error))
            }
        };
        let content = content.map(|content| crate::concise::batch_file(content, detail));
        used += content.as_ref().map_or(0, weight);
        files.push(FileResult {
            next: content.as_ref().and_then(crate::concise::file_next),
            path,
            content,
            error,
        });
    }
    Ok(Files { files })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content(path: &str, text: &str) -> FileContent {
        FileContent {
            sha256: None,
            path: path.into(),
            size: text.len() as u64,
            offset: 0,
            text: Some(text.into()),
            bytes_base64: None,
            next_offset: text.len() as u64,
            eof: true,
            modified_ms: None,
            identity: None,
            start_line: None,
            next_line: None,
            total_lines: None,
        }
    }

    #[tokio::test]
    async fn every_file_is_answered_in_order_and_one_failure_spoils_nothing() {
        let call = |body: RequestBody| async move {
            let RequestBody::FileRead(input) = body else {
                panic!("only reads")
            };
            assert_eq!(input.max_bytes, 100);
            match input.path.as_str() {
                "/missing" => Err(BridgeError::new(
                    "path_not_found",
                    "/missing does not exist",
                )),
                path => Ok(ResponseBody::File(content(path, "hello"))),
            }
        };
        let paths = vec!["/a".to_owned(), "/missing".to_owned(), "/b".to_owned()];
        let files = read_many(call, paths, Some(100), AnswerDetail::Concise)
            .await
            .unwrap()
            .files;
        let asked: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(asked, ["/a", "/missing", "/b"]);
        assert_eq!(
            files[0].content.as_ref().unwrap().text.as_deref(),
            Some("hello")
        );
        assert_eq!(files[1].error.as_ref().unwrap().code, "path_not_found");
        assert!(files[1].content.is_none());
        assert!(files[2].content.is_some());
    }

    fn nothing_is_read(_: RequestBody) -> std::future::Ready<Result<ResponseBody, BridgeError>> {
        panic!("a refused call reads nothing")
    }

    #[tokio::test]
    async fn too_many_or_none_or_oversized_pages_are_refused() {
        let concise = AnswerDetail::Concise;
        assert!(
            read_many(nothing_is_read, Vec::new(), Some(100), concise)
                .await
                .is_err()
        );
        let many = vec!["/a".to_owned(); MAX_FILES + 1];
        assert!(
            read_many(nothing_is_read, many, Some(100), concise)
                .await
                .is_err()
        );
        let one = vec!["/a".to_owned()];
        assert!(
            read_many(nothing_is_read, one, Some(MAX_FILE_READ_BYTES + 1), concise)
                .await
                .is_err()
        );
    }
    #[tokio::test]
    async fn authorization_failure_discards_already_read_private_pages() {
        for code in [
            "authority_revoked",
            "not_granted",
            "transport_closed",
            "scope_denied",
        ] {
            let call = |body: RequestBody| async move {
                let RequestBody::FileRead(input) = body else {
                    panic!("only reads")
                };
                if input.path == "/first" {
                    Ok(ResponseBody::File(content(&input.path, "private")))
                } else {
                    Err(BridgeError::new(code, "refused after first page"))
                }
            };
            let result = read_many_authorized(
                call,
                vec!["/first".into(), "/second".into()],
                Some(100),
                AnswerDetail::Concise,
            )
            .await;
            assert_eq!(
                result.err().expect("no partial successful batch").code,
                code
            );
        }
    }
}

#[cfg(test)]
mod budget {
    use super::*;

    #[tokio::test]
    async fn a_batch_stops_reading_once_its_answer_is_full_and_says_why() {
        let page = "x".repeat(MAX_FILE_READ_BYTES);
        let call = |body: RequestBody| {
            let page = page.clone();
            async move {
                let RequestBody::FileRead(input) = body else {
                    panic!("only reads")
                };
                Ok(ResponseBody::File(FileContent {
                    sha256: None,
                    path: input.path,
                    size: 2 * page.len() as u64,
                    offset: 0,
                    next_offset: page.len() as u64,
                    text: Some(page),
                    bytes_base64: None,
                    eof: false,
                    modified_ms: Some(1),
                    identity: Some("1:2".into()),
                    start_line: None,
                    next_line: None,
                    total_lines: None,
                }))
            }
        };
        let paths: Vec<String> = (0..MAX_FILES).map(|n| format!("/f{n}")).collect();
        let files = read_many(
            call,
            paths,
            Some(MAX_FILE_READ_BYTES),
            AnswerDetail::Concise,
        )
        .await
        .unwrap()
        .files;
        let read = files.iter().filter(|f| f.content.is_some()).count();
        assert_eq!(read, MAX_BATCH_BYTES.div_ceil(MAX_FILE_READ_BYTES));
        let unread = files.last().unwrap().error.as_ref().unwrap();
        assert_eq!(unread.code, ANSWER_FULL);
        let first = &files[0];
        assert!(first.next.as_deref().unwrap().contains("more bytes"));
        assert_eq!(first.content.as_ref().unwrap().identity, None, "concise");
    }
}
