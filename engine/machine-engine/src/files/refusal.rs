//! What a file request that the OS refused says: the operation that failed, on which path,
//! and a code a caller can act on.
//! Owns: no state. Serves: every file request (`files`), through `io_error`.
//! Depends on: the contracts' error shape and `files/busy` (a file another program holds).

use devagotchi_contracts::BridgeError;

use super::busy;

/// What a file call was doing when the OS refused it, so the refusal says what failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    /// Opening, reading or inspecting a file or a directory.
    Read,
    /// Listing a directory.
    List,
    /// Writing bytes into a file, or setting its permissions.
    Write,
    /// Making a new file or directory.
    Create,
    /// Putting a new file in place of an existing one (the rename of a whole-file change).
    Replace,
    /// Removing a file.
    Delete,
    /// Moving or renaming an entry.
    Move,
}

impl Op {
    pub(super) fn verb(self) -> &'static str {
        match self {
            Op::Read => "read",
            Op::List => "list",
            Op::Write => "write to",
            Op::Create => "create",
            Op::Replace => "replace",
            Op::Delete => "delete",
            Op::Move => "move",
        }
    }
}

/// The refusal for `error` from `op` on `path`. `permission_denied` is the account's rights
/// (or a checked handle that no longer names what was resolved); `file_busy` is another
/// program holding the file (Windows sharing and lock violations), which passes.
pub(super) fn io_error(op: Op, path: &str, error: std::io::Error) -> BridgeError {
    if let Some(error) = error
        .get_ref()
        .and_then(|e| e.downcast_ref::<BridgeError>())
    {
        return error.clone();
    }
    let verb = op.verb();
    if busy::held(&error) {
        return BridgeError::new(
            devagotchi_contracts::REFUSAL_FILE_BUSY,
            format!(
                "Could not {verb} {path}: another program has it open ({error}); try again in a moment"
            ),
        );
    }
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            BridgeError::new("path_not_found", format!("{path} does not exist"))
        }
        // A checked handle's own refusal (`checked`): it says why, and that is no OS right.
        std::io::ErrorKind::PermissionDenied if error.raw_os_error().is_none() => BridgeError::new(
            "permission_denied",
            format!("Refused to {verb} {path}: {error}"),
        ),
        std::io::ErrorKind::PermissionDenied
            if cfg!(windows) && matches!(op, Op::Replace | Op::Delete | Op::Move) =>
        {
            BridgeError::new(
                "permission_denied",
                format!(
                    "Windows refused to {verb} {path} (access denied) after retrying: it may be read-only, the broker's account may not change it, or another program had it open"
                ),
            )
        }
        std::io::ErrorKind::PermissionDenied => BridgeError::new(
            "permission_denied",
            format!("The broker's account may not {verb} {path}"),
        ),
        _ => BridgeError::new("io_error", format!("Could not {verb} {path}: {error}")),
    }
}
