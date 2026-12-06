//! Moving a whole file in pieces (Desktop Commander parity C7, from the operator's 24 October
//! session: a 25 MB build moved between machines over SSH). The hub's `file_copy`, between two
//! machines, and its download and upload links read and write a file a chunk at a time, far
//! beyond what one AI tool call carries (`read_file` 24 KiB, `write_file` 32 KiB).
//!
//! These two requests have no tool of their own: the hub sends them. A chunk written lands in a
//! part file beside the target; the last one carries the whole file's SHA-256, and only a
//! matching file is moved into place, so the target is the old file or the whole new one,
//! never part of it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::files::FileWritten;

/// The most bytes one chunk carries: base64 in a link frame stays under its 1 MiB.
pub const MAX_CHUNK_BYTES: usize = 512 * 1024;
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
