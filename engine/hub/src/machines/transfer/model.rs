//! What `file_copy` takes and answers.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A file to copy, from one machine to another (or the same one).
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileCopyInput {
    /// Required on a hub with accounts; reuse it with the same inputs after a lost reply.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// By its name from `machines`.
    pub from_machine: String,
    /// The file there.
    pub from_path: String,
    /// By its name from `machines`.
    pub to_machine: String,
    /// Where it lands there.
    pub to_path: String,
    /// The SHA-256 of a file already at `to_path`, which only then is replaced; left out, one
    /// there is refused.
    #[serde(default)]
    pub expected_sha256: Option<String>,
    /// Create `to_path`'s missing parent directories.
    #[serde(default)]
    pub create_dirs: bool,
}

/// The copy, as it landed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FileCopied {
    /// The destination's canonical path.
    pub path: String,
    pub size: u64,
    /// SHA-256 of the whole file, as read from the source and checked at the destination.
    pub sha256: String,
    /// Whether the destination file is new.
    pub created: bool,
    pub ms: u64,
}
