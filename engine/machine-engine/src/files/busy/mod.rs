//! A file another program holds for a moment.
//! Owns: no state. Serves: the commit steps of file changes (`files/write`, `files/delete`,
//! `files/manage`): a rename into place, a hard link, a removal.
//! Settings: none; [`DELAYS_MS`] is the whole budget.
//! Depends on: the broker log (`trace`).
//!
//! Windows replaces, renames or removes a file only when every handle open on it allows that
//! (`FILE_SHARE_DELETE`). An antivirus or backup scan, the search indexer or an editor can hold
//! one without it for a moment, and the step fails with ERROR_ACCESS_DENIED (5),
//! ERROR_SHARING_VIOLATION (32), ERROR_LOCK_VIOLATION (33) or ERROR_DELETE_PENDING (303). Such
//! a step is tried again after each of [`DELAYS_MS`] (688 ms in all, well under the broker's
//! `MUTATION_WAIT`), each retry a line in the broker's log. Git for Windows does the same for
//! unlink and rename (`compat/mingw.c`, `is_file_in_use_error`: sharing violation and access
//! denied; delays 0, 1, 10, 20, 40 ms), and rustup for a rename a virus scanner holds
//! (`src/utils/mod.rs`, `rename`). Every other platform runs the step once.
//!
//! `std::fs::rename` tries `MoveFileExW`, and on ERROR_ACCESS_DENIED a POSIX-semantics rename
//! (`FileRenameInfoEx`); when that fails too it reports the first error, so a sharing violation
//! comes back as access denied. When the retries run out on access denied, [`retry`] asks the
//! file itself: if it cannot be opened for deletion because another handle does not share it,
//! the error is the sharing violation it really is (`file_busy`), not `permission_denied`.

use std::io;
use std::path::Path;

use super::Op;

/// How long to wait before each further try, in milliseconds.
pub(super) const DELAYS_MS: [u64; 9] = [1, 2, 5, 10, 20, 50, 100, 200, 300];

/// Windows errors another program's handle causes for a moment.
#[cfg(windows)]
const TRANSIENT: [i32; 4] = [5, 32, 33, 303];

/// Windows errors that mean the file is held, never that the account lacks a right.
#[cfg(windows)]
const HELD: [i32; 3] = [32, 33, 303];

/// Whether `error` is Windows saying another program holds the file, rather than that
/// something is wrong with the request or the account's rights. Elsewhere never: a Unix
/// EBUSY on a file change means a mount point or the system's own use, not another program.
pub(super) fn held(error: &io::Error) -> bool {
    #[cfg(windows)]
    return error
        .raw_os_error()
        .is_some_and(|code| HELD.contains(&code));
    #[cfg(not(windows))]
    {
        let _ = error;
        false
    }
}

/// `step`, the commit step `op` on `path`; on Windows tried again while another program
/// holds the file, within [`DELAYS_MS`]. Elsewhere it runs once.
pub(super) fn retry<T>(op: Op, path: &Path, step: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    retry_after(op, path, &DELAYS_MS, step)
}

#[cfg(windows)]
fn retry_after<T>(
    op: Op,
    path: &Path,
    delays: &[u64],
    mut step: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    for delay in delays {
        match step() {
            Err(error) if error.raw_os_error().is_some_and(|c| TRANSIENT.contains(&c)) => {
                crate::trace::line(
                    "retried",
                    &format!(
                        "{} {}: {error}; again in {delay} ms",
                        op.verb(),
                        path.display()
                    ),
                );
                std::thread::sleep(std::time::Duration::from_millis(*delay));
            }
            done => return done,
        }
    }
    step().map_err(|error| explained(path, error))
}

#[cfg(not(windows))]
fn retry_after<T>(
    _: Op,
    _: &Path,
    _: &[u64],
    mut step: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    step()
}

/// Access denied after every try: the sharing violation it hides, when the file cannot be
/// opened for deletion because another handle does not share that; otherwise `error`.
#[cfg(windows)]
fn explained(path: &Path, error: io::Error) -> io::Error {
    use std::os::windows::fs::OpenOptionsExt;
    const DELETE: u32 = 0x0001_0000;
    const SHARE_ALL: u32 = 0x1 | 0x2 | 0x4;
    // FILE_FLAG_OPEN_REPARSE_POINT: ask about the entry itself, never a link's target.
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    if error.raw_os_error() != Some(5) {
        return error;
    }
    match std::fs::OpenOptions::new()
        .access_mode(DELETE)
        .share_mode(SHARE_ALL)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)
    {
        Err(probe) if probe.raw_os_error() == Some(32) => probe,
        _ => error,
    }
}

#[cfg(test)]
mod tests;
