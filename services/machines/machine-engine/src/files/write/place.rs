//! The one commit every whole-file change ends in: a complete file beside the target, linked
//! or renamed into place (`write_file`, the document jobs, a transfer's last chunk).

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::super::{Op, Scope, busy, checked, io_error};

/// Move `finished`, a complete file beside the target in the held parent, into place: linked
/// when `create` (so a file that appeared meanwhile is never replaced, and `finished` is then
/// removed), else renamed over the target. On a filesystem with no hard links, `exclusive`
/// creates the target itself. A refusal leaves `finished` where it is.
pub(in crate::files) fn commit(
    scope: &Scope<'_>,
    entry: &checked::Entry,
    finished: &std::ffi::OsStr,
    create: bool,
    exclusive: &mut dyn FnMut() -> BridgeResult<()>,
) -> BridgeResult<()> {
    let shown = entry.parent.path.join(&entry.name).display().to_string();
    scope.check()?;
    entry
        .parent
        .verify()
        .map_err(|e| io_error(Op::Read, &shown, e))?;
    if create {
        match entry
            .parent
            .handle
            .hard_link(finished, &entry.parent.handle, &entry.name)
        {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                return Err(appeared());
            }
            // FAT32, exFAT, some SMB and FUSE mounts and Android storage have no hard
            // links: create the file itself, exclusively, so an existing one is still
            // never replaced. A reader there can see it before its last byte lands.
            Err(e) if links_unsupported(&e) => exclusive()?,
            Err(e) => return Err(io_error(Op::Create, &shown, e)),
        }
        let linked = entry.parent.path.join(finished);
        busy::retry(Op::Delete, &linked, || {
            entry.parent.handle.remove_file(finished)
        })
        .map_err(|e| io_error(Op::Delete, &linked.display().to_string(), e))?;
    } else {
        // The commit. Windows refuses it while another program holds the target without
        // sharing deletion (`files/busy`); no handle of this call is open on the target.
        busy::retry(Op::Replace, &entry.parent.path.join(&entry.name), || {
            entry
                .parent
                .handle
                .rename(finished, &entry.parent.handle, &entry.name)
        })
        .map_err(|e| io_error(Op::Replace, &shown, e))?;
    }
    Ok(())
}

pub(super) fn appeared() -> BridgeError {
    BridgeError::new(
        "already_exists",
        "destination appeared before create; it was not replaced",
    )
}

/// The OS said this filesystem makes no hard links (rather than that the name exists).
fn links_unsupported(error: &std::io::Error) -> bool {
    // Each system's own numbers. Linux: EPERM, EOPNOTSUPP. macOS: EPERM, ENOTSUP,
    // EOPNOTSUPP (two numbers there, one on Linux). Windows: ERROR_INVALID_FUNCTION,
    // ERROR_NOT_SUPPORTED.
    #[cfg(target_os = "linux")]
    const CODES: &[i32] = &[1, 95];
    #[cfg(target_os = "macos")]
    const CODES: &[i32] = &[1, 45, 102];
    #[cfg(windows)]
    const CODES: &[i32] = &[1, 50];
    error.kind() == std::io::ErrorKind::Unsupported
        || error
            .raw_os_error()
            .is_some_and(|code| CODES.contains(&code))
}
