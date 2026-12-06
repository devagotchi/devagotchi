//! Moving a whole file in pieces (Desktop Commander parity C7, from the operator's 24 October
//! session: a 25 MB build moved between machines over SSH). The hub's `file_copy` reads and
//! writes a file a chunk at a time, far beyond what one AI tool call carries (`read_file`
//! 24 KiB, `write_file` 32 KiB).
//!
//! These two requests have no tool of their own: the hub sends them. A chunk written lands in a
//! part file beside the target; the last one carries the whole file's SHA-256, and only a
//! matching file is moved into place, so the target is the old file or the whole new one,
//! never part of it.
//!
//! A chunk is the one thing larger than the local IPC's ordinary frames (a request of 64 KiB,
//! an answer of 256 KiB): a chunk write's request and a chunk read's answer travel in frames up
//! to [`MAX_CHUNK_FRAME_BYTES`], the link's own message size. Every hop asks the request which
//! of its frames carries one (`sends_chunk`, `answers_chunk`); every other frame keeps its limit.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::files::FileWritten;
use crate::{FileIntent, FileOperation, MAX_LINK_MESSAGE_BYTES, RemoteRequest, RequestBody};

/// The most bytes one chunk carries: base64 in a link frame stays under its 1 MiB.
pub const MAX_CHUNK_BYTES: usize = 512 * 1024;
/// The largest frame that carries a chunk, the request of a chunk write or the answer to a
/// chunk read, on the local IPC as on the link.
pub const MAX_CHUNK_FRAME_BYTES: usize = MAX_LINK_MESSAGE_BYTES;

impl RequestBody {
    /// Whether this request carries a chunk's bytes (`file_chunk_write`).
    pub fn sends_chunk(&self) -> bool {
        matches!(self, Self::FileChunkWrite(_))
    }

    /// Whether its answer carries a chunk's bytes (`file_chunk_read`).
    pub fn answers_chunk(&self) -> bool {
        matches!(self, Self::FileChunkRead(_))
    }
}

impl FileIntent {
    /// Whether this file request carries a chunk's bytes.
    pub fn sends_chunk(&self) -> bool {
        matches!(
            self,
            Self::Operation {
                operation: FileOperation::ChunkWrite(_)
            }
        )
    }

    /// Whether its answer carries a chunk's bytes.
    pub fn answers_chunk(&self) -> bool {
        matches!(
            self,
            Self::Operation {
                operation: FileOperation::ChunkRead(_)
            }
        )
    }
}

impl RemoteRequest {
    /// Whether this envelope carries a chunk's bytes: a chunk write, prepared or executed.
    pub fn sends_chunk(&self) -> bool {
        match self {
            Self::PrepareFiles { invocation, .. } | Self::ExecuteFiles { invocation, .. } => {
                invocation.intent.sends_chunk()
            }
            Self::Prepare { request, .. } | Self::Execute { request, .. } => request.sends_chunk(),
            _ => false,
        }
    }

    /// Whether its answer carries a chunk's bytes: a chunk read, executed.
    pub fn answers_chunk(&self) -> bool {
        match self {
            Self::ExecuteFiles { invocation, .. } => invocation.intent.answers_chunk(),
            Self::Execute { request, .. } => request.answers_chunk(),
            _ => false,
        }
    }
}
/// The largest file one transfer moves: its whole-file checksum stays inside the broker's
/// IO budget.
pub const MAX_TRANSFER_BYTES: u64 = 1024 * 1024 * 1024;

/// `file_chunk_read`: up to `max_bytes` of a file, from `offset`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChunkReadInput {
    /// Path (absolute, `~/...`, or relative to the workspace) of the file.
    pub path: String,
    /// The byte to start at.
    #[serde(default)]
    pub offset: u64,
    /// Bytes to read, 1..=524288 ([`MAX_CHUNK_BYTES`]).
    pub max_bytes: usize,
    /// The `identity` the first chunk answered: a file replaced since is refused
    /// (`changed_since_read`), so every chunk is of one file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
}

/// A chunk of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Chunk {
    /// The file's canonical path.
    pub path: String,
    /// The file's size when this chunk was read.
    pub size: u64,
    pub offset: u64,
    /// The bytes, base64.
    pub bytes_base64: String,
    /// Whether this chunk reached the end of the file.
    pub eof: bool,
    /// Which file object was read (as `FileContent::identity`): the same on every chunk of one
    /// file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
}

/// `file_chunk_write`: bytes at `offset` of a file being written as `transfer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChunkWriteInput {
    /// Path (absolute, `~/...`, or relative to the workspace) of the file to write.
    pub path: String,
    /// The transfer's id, `[a-z0-9-]` 8 to 64 long: it names the part file beside the target.
    pub transfer: String,
    /// Where these bytes go: 0 starts the transfer; each next chunk starts where the last ended.
    pub offset: u64,
    /// The bytes, base64, at most [`MAX_CHUNK_BYTES`] of them.
    pub bytes_base64: String,
    /// The SHA-256 of the file already at `path`, which only then is replaced; left out, a
    /// file there is refused (`already_exists`). Checked on the first chunk and the last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// Create missing parent directories.
    #[serde(default)]
    pub create_dirs: bool,
    /// The whole file's SHA-256, on the last chunk: the part file is checked against it and,
    /// when it matches, moved into place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// What a chunk written did.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChunkWritten {
    /// The bytes the part file holds now: the next chunk's `offset`.
    pub received: u64,
    /// The file moved into place, after the last chunk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<FileWritten>,
}

/// Whether `transfer` is an id a part file may be named after.
pub fn valid_transfer(transfer: &str) -> bool {
    (8..=64).contains(&transfer.len())
        && transfer
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{API_VERSION, MAX_FRAME_BYTES, ResponseBody, WireRequest, WireResponse};

    /// A whole chunk, with the longest path a request takes, fits a chunk frame with room for
    /// the granted envelope around it, and would not fit an ordinary one.
    #[test]
    fn a_whole_chunk_fits_its_frame_and_only_its_frame() {
        let bytes_base64 = "A".repeat(MAX_CHUNK_BYTES.div_ceil(3) * 4);
        let path = "p".repeat(4096);
        let write = serde_json::to_vec(&WireRequest {
            api_version: API_VERSION,
            request: RequestBody::FileChunkWrite(ChunkWriteInput {
                path: path.clone(),
                transfer: "copy-0123456789abcdef01234567".into(),
                offset: u64::MAX,
                bytes_base64: bytes_base64.clone(),
                expected_sha256: Some("0".repeat(64)),
                create_dirs: true,
                sha256: Some("0".repeat(64)),
            }),
            trace: None,
        })
        .unwrap();
        let read = serde_json::to_vec(&WireResponse::Ok(ResponseBody::Chunk(Chunk {
            path,
            size: u64::MAX,
            offset: u64::MAX,
            bytes_base64,
            eof: false,
            identity: Some("i".repeat(256)),
        })))
        .unwrap();
        for frame in [write, read] {
            assert!(frame.len() > MAX_FRAME_BYTES);
            assert!(frame.len() + 16 * 1024 <= MAX_CHUNK_FRAME_BYTES);
        }
    }

    #[test]
    fn only_chunks_take_the_larger_frame() {
        let write = RequestBody::FileChunkWrite(ChunkWriteInput {
            path: "a".into(),
            transfer: "copy-01234567".into(),
            offset: 0,
            bytes_base64: String::new(),
            expected_sha256: None,
            create_dirs: false,
            sha256: None,
        });
        let read = RequestBody::FileChunkRead(ChunkReadInput {
            path: "a".into(),
            offset: 0,
            max_bytes: MAX_CHUNK_BYTES,
            identity: None,
        });
        assert!(write.sends_chunk() && !write.answers_chunk());
        assert!(read.answers_chunk() && !read.sends_chunk());
    }
}
