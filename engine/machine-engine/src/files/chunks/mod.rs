//! A whole file read and written in chunks (`file_chunk_read`, `file_chunk_write`): what the
//! hub's `file_copy` sends (Desktop Commander parity C7).
//!
//! A chunk read is a byte range, checked as `read_file` checks one, with the file's version
//! (`version`) so a file replaced or rewritten between chunks is refused. A chunk written goes to a part file beside the
//! target, named after its transfer; the last chunk carries the whole file's SHA-256, and only a
//! part file that matches is moved into place, through the commit every whole-file write uses
//! (`write::commit`), so the target is the old file or the whole new one, never part of it. The
//! guards a whole-file write takes (`Scope::prepare`: the reach, an existing file refused unless
//! its SHA-256 is given) run on the first chunk and again at the commit.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::{Duration, SystemTime};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use cap_std::fs::OpenOptions;
use devagotchi_contracts::{
    BridgeError, BridgeResult, Chunk, ChunkReadInput, ChunkWriteInput, ChunkWritten, FileWritten,
    MAX_CHUNK_BYTES, MAX_TRANSFER_BYTES, valid_transfer,
};

use super::write::{Existing, commit};
use super::{Op, Scope, checked, checksum, display, file_identity, invalid, io_error};

/// Which version of which file a chunk came from: the file object (`file_identity`), its size,
/// its modification time and, on Unix, its change time, which no program can set back. Linux
/// gives a freed inode to the next file at once, so the object alone does not show a file
/// replaced between chunks; the times show it, and a file rewritten in place. A replacement of
/// the same size within one timestamp tick of the read before it (a few milliseconds) is the
/// one case the system cannot tell apart; a copy's chunks are a round trip apart.
fn version(file: &std::fs::File, metadata: &std::fs::Metadata) -> Option<String> {
    let object = file_identity(file, metadata)?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|at| at.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    #[cfg(unix)]
    let changed = {
        use std::os::unix::fs::MetadataExt;
        (metadata.ctime(), metadata.ctime_nsec())
    };
    #[cfg(not(unix))]
    let changed = (0_i64, 0_i64);
    Some(format!(
        "{object}:{}:{modified}:{}.{}",
        metadata.len(),
        changed.0,
        changed.1
    ))
}

/// What a part file's name starts with.
const PART: &str = ".devagotchi-part-";
/// A part file left by a transfer that stopped is removed by the next transfer into its
/// directory once it is this old.
const STALE_PART: Duration = Duration::from_secs(24 * 3600);

fn part_name(transfer: &str) -> OsString {
    format!("{PART}{transfer}").into()
}

fn too_large(shown: &str) -> BridgeError {
    BridgeError::new(
        "file_too_large",
        format!("{shown}: a transfer moves at most {MAX_TRANSFER_BYTES} bytes"),
    )
}

/// Remove the part files in `parent` that stopped long ago. Nothing depends on it: a part file
/// it cannot read or remove is left for the next time.
fn sweep(parent: &checked::Directory) {
    let Ok(entries) = parent.handle.entries() else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let stale = name.to_string_lossy().starts_with(PART)
            && entry
                .metadata()
                .ok()
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|modified| now.duration_since(modified.into_std()).ok())
                .is_some_and(|age| age > STALE_PART);
        if stale {
            let _ = parent.handle.remove_file(&name);
        }
    }
}

/// On a filesystem with no hard links, create the target itself from the part file, exclusively,
/// so a file that appeared meanwhile is never replaced; then remove the part file.
fn copy_exclusive(entry: &checked::Entry, part: &OsStr, shown: &str) -> BridgeResult<()> {
    let mut from = entry
        .parent
        .file(part, OpenOptions::new().read(true))
        .map_err(|e| io_error(Op::Read, shown, e))?;
    let mut to = entry
        .parent
        .file(&entry.name, OpenOptions::new().write(true).create_new(true))
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                BridgeError::new(
                    "already_exists",
                    "destination appeared before create; it was not replaced",
                )
            } else {
                io_error(Op::Create, shown, e)
            }
        })?;
    let copied = std::io::copy(&mut from, &mut to)
        .and_then(|_| to.sync_all())
        .map_err(|e| io_error(Op::Write, shown, e));
    if copied.is_err() {
        let _ = entry.parent.handle.remove_file(&entry.name);
    }
    copied?;
    drop(from);
    let _ = entry.parent.handle.remove_file(part);
    Ok(())
}

impl Scope<'_> {
    pub(crate) fn chunk_read(&self, input: ChunkReadInput) -> BridgeResult<Chunk> {
        if !(1..=MAX_CHUNK_BYTES).contains(&input.max_bytes) {
            return Err(invalid(format!("max_bytes must be 1..={MAX_CHUNK_BYTES}")));
        }
        let path = self.resolve(&input.path)?;
        let shown = display(&path)?;
        let entry = checked::Entry::at(&path).map_err(|e| io_error(Op::Read, &shown, e))?;
        let kind = entry
            .parent
            .handle
            .symlink_metadata(&entry.name)
            .map_err(|e| io_error(Op::Read, &shown, e))?;
        if !kind.is_file() {
            return Err(BridgeError::new(
                "not_a_file",
                "a transfer moves a regular file",
            ));
        }
        let mut file = entry.read().map_err(|e| io_error(Op::Read, &shown, e))?;
        let metadata = file.metadata().map_err(|e| io_error(Op::Read, &shown, e))?;
        let size = metadata.len();
        if size > MAX_TRANSFER_BYTES {
            return Err(too_large(&shown));
        }
        let identity = version(&file, &metadata);
        if input.identity.is_some() && input.identity != identity {
            return Err(checksum::changed());
        }
        let offset = input.offset.min(size);
        file.seek(SeekFrom::Start(offset))
            .map_err(|e| io_error(Op::Read, &shown, e))?;
        let mut bytes = Vec::with_capacity(input.max_bytes);
        (&mut file)
            .take(input.max_bytes as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| io_error(Op::Read, &shown, e))?;
        self.check()?;
        entry
            .parent
            .verify()
            .map_err(|e| io_error(Op::Read, &shown, e))?;
        let after = file.metadata().map_err(|e| io_error(Op::Read, &shown, e))?;
        if after.len() != size || after.modified().ok() != metadata.modified().ok() {
            return Err(checksum::changed());
        }
        Ok(Chunk {
            path: shown,
            size,
            offset,
            eof: offset + bytes.len() as u64 >= size,
            bytes_base64: BASE64.encode(&bytes),
            identity,
        })
    }

    pub(crate) fn chunk_write(&self, input: ChunkWriteInput) -> BridgeResult<ChunkWritten> {
        if !valid_transfer(&input.transfer) {
            return Err(invalid("transfer is 8 to 64 of a-z, 0-9 and -"));
        }
        let bytes = BASE64
            .decode(&input.bytes_base64)
            .map_err(|_| invalid("bytes_base64 is not valid base64"))?;
        if bytes.len() > MAX_CHUNK_BYTES {
            return Err(invalid(format!(
                "a chunk carries at most {MAX_CHUNK_BYTES} bytes"
            )));
        }
        let existing = match input.expected_sha256 {
            Some(_) => Existing::Replace,
            None => Existing::Refuse("a transfer replaces a file only with its sha256"),
        };
        let first = input.offset == 0;
        // The first chunk takes every guard of a whole-file write and makes the directories;
        // a later one checks the reach again.
        let prepared = self.prepare(
            &input.path,
            first && input.create_dirs,
            existing,
            if first {
                input.expected_sha256.as_deref()
            } else {
                None
            },
        )?;
        let shown = prepared.shown.clone();
        let end = input
            .offset
            .checked_add(bytes.len() as u64)
            .filter(|end| *end <= MAX_TRANSFER_BYTES)
            .ok_or_else(|| too_large(&shown))?;
        let parent = &prepared.entry.parent;
        let name = part_name(&input.transfer);
        if first {
            sweep(parent);
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true);
        if first {
            options.create(true).truncate(true);
        }
        let mut part = parent.file(&name, &mut options).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                BridgeError::new(
                    "transfer_unknown",
                    "this transfer has no part file here: send it again from offset 0",
                )
            } else {
                io_error(Op::Write, &shown, e)
            }
        })?;
        let held = part
            .metadata()
            .map_err(|e| io_error(Op::Read, &shown, e))?
            .len();
        if held != input.offset {
            return Err(BridgeError::new(
                "chunk_out_of_order",
                format!("the part file holds {held} bytes: send the chunk at offset {held}"),
            ));
        }
        part.seek(SeekFrom::End(0))
            .and_then(|_| part.write_all(&bytes))
            .map_err(|e| io_error(Op::Write, &shown, e))?;
        let Some(expected) = input.sha256.as_deref() else {
            return Ok(ChunkWritten {
                received: end,
                done: None,
            });
        };
        part.sync_all()
            .map_err(|e| io_error(Op::Write, &shown, e))?;
        let actual = checksum::file(self, &mut part, &shown)?;
        drop(part);
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = parent.handle.remove_file(&name);
            return Err(BridgeError::new(
                "checksum_mismatch",
                format!(
                    "the {end} bytes received hash to {actual}, not {expected}: nothing was written to {shown}; send the file again"
                ),
            ));
        }
        // The guards again at the commit: the target may have changed since the first chunk.
        let at_commit = self.prepare(
            &input.path,
            false,
            existing,
            input.expected_sha256.as_deref(),
        )?;
        let committed = commit(
            self,
            &at_commit.entry,
            &name,
            input.expected_sha256.is_none(),
            &mut || copy_exclusive(&at_commit.entry, &name, &shown),
        );
        if committed.is_err() {
            let _ = at_commit.entry.parent.handle.remove_file(&name);
        }
        committed?;
        Ok(ChunkWritten {
            received: end,
            done: Some(FileWritten {
                path: shown,
                size: end,
                sha256: actual.to_ascii_lowercase(),
                created: !at_commit.exists,
                replacements: None,
            }),
        })
    }
}

#[cfg(test)]
mod tests;
