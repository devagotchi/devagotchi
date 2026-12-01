//! Files on the broker's machine: bounded reads and directory listings, answered as direct
//! broker queries (no operation, nothing journaled) under the same policy as execution.
//! Under `granted` a path must resolve inside the workspace; under `account` the broker's
//! OS account's own permissions decide. Symbolic links are resolved for the target of a
//! read or listing, and listed, never followed, inside a listing.

use std::fs::Metadata;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{
    BridgeError, BridgeResult, FileContent, FileEntry, FileListInput, FileListing, FileReadInput,
    MAX_FILE_READ_BYTES, MAX_LIST_DEPTH, MAX_LIST_ENTRIES,
};

use crate::broker::ExecPolicy;
use crate::execution::platform::file_identity::file_identity;

mod checked;
mod checksum;
mod delete;
pub(crate) mod given;
mod lines;
mod manage;
mod projection;
mod search;
mod search_walk;
mod whole;
mod write;

pub(crate) use whole::Whole;
pub(crate) use write::{Existing, Put};

/// Where file requests may reach.
pub(crate) struct Scope<'a> {
    pub(crate) workspace: &'a Path,
    pub(crate) policy: ExecPolicy,
    pub(crate) authority: Option<&'a (dyn Fn(Option<&Path>) -> BridgeResult<()> + Sync)>,
}

fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

fn io_error(path: &str, error: std::io::Error) -> BridgeError {
    if let Some(error) = error
        .get_ref()
        .and_then(|e| e.downcast_ref::<BridgeError>())
    {
        return error.clone();
    }
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            BridgeError::new("path_not_found", format!("{path} does not exist"))
        }
        std::io::ErrorKind::PermissionDenied => BridgeError::new(
            "permission_denied",
            format!("The broker's account may not read {path}"),
        ),
        _ => BridgeError::new("io_error", format!("{path}: {error}")),
    }
}

fn modified_ms(metadata: &Metadata) -> Option<u64> {
    let since = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(since.as_millis().min(u64::MAX as u128) as u64)
}

fn display(path: &Path) -> BridgeResult<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| invalid("Canonical paths must be representable as UTF-8"))
}

/// Text an AI can read as is: UTF-8 with no control characters but tab, newline, carriage
/// return, form feed and escape (a coloured log's ANSI codes).
fn readable(text: &str) -> bool {
    !text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r' | '\u{c}' | '\u{1b}'))
}

/// How many leading bytes of `bytes` are readable text: all of them, or all but a
/// character cut by the end of the page. `None` when they are not text.
pub(crate) fn text_prefix(bytes: &[u8]) -> Option<usize> {
    match std::str::from_utf8(bytes) {
        Ok(text) if readable(text) => Some(bytes.len()),
        Err(error)
            if error.error_len().is_none()
                && error.valid_up_to() > 0
                && std::str::from_utf8(&bytes[..error.valid_up_to()]).is_ok_and(readable) =>
        {
            Some(error.valid_up_to())
        }
        _ => None,
    }
}

impl Scope<'_> {
    /// This scope without the caller's authority, for what runs after a change's commit
    /// point (a rename, a remove, a made directory): describing what now exists must not
    /// turn a change that happened into a refusal. Never used before the commit point.
    fn committed(&self) -> Scope<'_> {
        Scope {
            workspace: self.workspace,
            policy: self.policy,
            authority: None,
        }
    }

    pub(super) fn check(&self) -> BridgeResult<()> {
        match self.authority {
            Some(check) => check(None),
            None => Ok(()),
        }
    }
    fn check_path(&self, path: &Path) -> BridgeResult<()> {
        match self.authority {
            Some(check) => check(Some(path)),
            None => Ok(()),
        }
    }
    /// `path` as the agent wrote it, made absolute: `~` is the broker account's home and a
    /// relative path is under the workspace.
    fn given(&self, path: &str) -> BridgeResult<PathBuf> {
        given::absolute(path, Some(self.workspace))
    }

    fn resolve(&self, path: &str) -> BridgeResult<PathBuf> {
        self.check()?;
        let given = self.given(path)?;
        let canonical = dunce::canonicalize(&given).map_err(|error| io_error(path, error))?;
        if self.policy == ExecPolicy::Granted && !canonical.starts_with(self.workspace) {
            return Err(BridgeError::new(
                "path_outside_workspace",
                "This machine's broker reaches files only inside its workspace",
            ));
        }
        self.check_path(&canonical)?;
        Ok(canonical)
    }

    pub(crate) fn read(&self, input: FileReadInput) -> BridgeResult<FileContent> {
        if !(1..=MAX_FILE_READ_BYTES).contains(&input.max_bytes) {
            return Err(invalid(format!(
                "max_bytes must be 1..={MAX_FILE_READ_BYTES}"
            )));
        }
        let path = self.resolve(&input.path)?;
        let shown = display(&path)?;
        let entry = checked::Entry::at(&path).map_err(|e| io_error(&shown, e))?;
        let kind = entry
            .parent
            .handle
            .symlink_metadata(&entry.name)
            .map_err(|e| io_error(&shown, e))?;
        if !kind.is_file() {
            return Err(BridgeError::new(
                "not_a_file",
                "read_file requires a regular file",
            ));
        }
        let mut file = entry.read().map_err(|e| io_error(&shown, e))?;
        let metadata = file.metadata().map_err(|e| io_error(&shown, e))?;
        if !metadata.is_file() {
            return Err(BridgeError::new(
                "not_a_file",
                format!("{shown} is not a regular file; list a directory with list_directory"),
            ));
        }
        let size = metadata.len();
        if let Some(start_line) = input.start_line {
            let ask = lines::Ask {
                start_line,
                line_count: input.line_count,
                max_bytes: input.max_bytes,
                offset: input.offset,
            };
            let lines = lines::read_lines(&mut checked::Reader::new(&mut file, self), size, ask)?;
            self.check()?;
            entry.parent.verify().map_err(|e| io_error(&shown, e))?;
            let after = file.metadata().map_err(|e| io_error(&shown, e))?;
            if after.len() != size || after.modified().ok() != metadata.modified().ok() {
                return Err(checksum::changed());
            }
            let sha256 = (lines.offset == 0 && lines.text.len() as u64 == size)
                .then(|| checksum::bytes(lines.text.as_bytes()));
            return Ok(FileContent {
                sha256,
                path: shown,
                size,
                offset: lines.offset,
                text: Some(lines.text),
                bytes_base64: None,
                next_offset: lines.next_offset,
                eof: lines.eof,
                modified_ms: modified_ms(&metadata),
                identity: file_identity(&file, &metadata),
                start_line: lines.start_line,
                next_line: lines.next_line,
                total_lines: lines.total_lines,
            });
        }
        if input.line_count.is_some() {
            return Err(invalid("line_count goes with start_line"));
        }
        let mut start = if input.offset < 0 {
            size.saturating_sub(input.offset.unsigned_abs())
        } else {
            (input.offset as u64).min(size)
        };
        file.seek(SeekFrom::Start(start))
            .map_err(|e| io_error(&shown, e))?;
        let mut bytes = Vec::with_capacity(input.max_bytes);
        (&mut file)
            .take(input.max_bytes as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| io_error(&shown, e))?;
        // A text page that starts inside a UTF-8 character (a tail, or an offset chosen by
        // hand) starts at the next character instead; `offset` says where it really starts.
        // Binary pages are never shifted, so reading on from `next_offset` loses no byte.
        let lead = if start > 0 {
            bytes
                .iter()
                .take(3)
                .take_while(|byte| *byte & 0xC0 == 0x80)
                .count()
        } else {
            0
        };
        let (skip, text_len) = match text_prefix(&bytes[lead..]) {
            Some(length) if lead > 0 => (lead, Some(length)),
            _ => (0, text_prefix(&bytes)),
        };
        start += skip as u64;
        let (text, bytes_base64, used) = match text_len {
            Some(length) => (
                std::str::from_utf8(&bytes[skip..skip + length])
                    .ok()
                    .map(str::to_owned),
                None,
                length,
            ),
            None => (None, Some(BASE64.encode(&bytes)), bytes.len()),
        };
        let next_offset = start + used as u64;
        self.check()?;
        entry.parent.verify().map_err(|e| io_error(&shown, e))?;
        let after = file.metadata().map_err(|e| io_error(&shown, e))?;
        if after.len() != size || after.modified().ok() != metadata.modified().ok() {
            return Err(checksum::changed());
        }
        let sha256 = (start == 0 && used as u64 == size).then(|| checksum::bytes(&bytes[..used]));
        Ok(FileContent {
            sha256,
            path: shown,
            size,
            offset: start,
            text,
            bytes_base64,
            next_offset,
            eof: next_offset >= size,
            modified_ms: modified_ms(&metadata),
            identity: file_identity(&file, &metadata),
            start_line: None,
            next_line: None,
            total_lines: None,
        })
    }

    pub(crate) fn list(&self, input: FileListInput) -> BridgeResult<FileListing> {
        if input.depth > MAX_LIST_DEPTH {
            return Err(invalid(format!("depth must be 0..={MAX_LIST_DEPTH}")));
        }
        if !(1..=MAX_LIST_ENTRIES).contains(&input.max_entries) {
            return Err(invalid(format!(
                "max_entries must be 1..={MAX_LIST_ENTRIES}"
            )));
        }
        let root = self.resolve(&input.path)?;
        let shown = display(&root)?;
        let directory = checked::Directory::open(&root).map_err(|e| io_error(&shown, e))?;
        let metadata = directory
            .handle
            .dir_metadata()
            .map_err(|e| io_error(&shown, e))?;
        if !metadata.is_dir() {
            return Err(BridgeError::new(
                "not_a_directory",
                format!("{shown} is not a directory; read a file with read_file"),
            ));
        }
        let mut entries = Vec::new();
        let mut truncated = false;
        // Entries come in one fixed order (directories first, then by name, depth first), so
        // a page goes on from the entry its cursor names; one that is gone is said, not guessed.
        let mut after = input.cursor.clone();
        walk(
            self,
            &directory,
            "",
            input.depth,
            input.max_entries as usize,
            &mut Walk {
                entries: &mut entries,
                truncated: &mut truncated,
                after: &mut after,
                deadline: std::time::Instant::now() + checksum::IO_BUDGET,
            },
        )?;
        if let Some(cursor) = after {
            return Err(BridgeError::new(
                "cursor_not_found",
                format!("{shown} no longer has {cursor}: list it again from the start"),
            ));
        }
        let next_cursor = truncated
            .then(|| entries.last().map(|entry| entry.path.clone()))
            .flatten();
        Ok(FileListing {
            path: shown,
            entries,
            truncated,
            next_cursor,
        })
    }
}

/// Where a listing is: the entries so far, whether the limit cut it, and the cursor still to
/// pass (entries up to and including it are walked, not returned).
struct Walk<'a> {
    entries: &'a mut Vec<FileEntry>,
    truncated: &'a mut bool,
    after: &'a mut Option<String>,
    deadline: std::time::Instant,
}

/// One directory's entries, directories first then by name, and below them as deep as
/// `depth` allows. Only the root's own read failure is an error; a subdirectory that
/// cannot be read is listed with why.
fn walk(
    scope: &Scope<'_>,
    dir: &checked::Directory,
    prefix: &str,
    depth: u32,
    limit: usize,
    at: &mut Walk<'_>,
) -> BridgeResult<()> {
    use cap_std::fs::Metadata;
    scope.check()?;
    dir.verify().map_err(|e| io_error("listing", e))?;
    let mut children = Vec::new();
    for entry in dir.handle.entries().map_err(|e| io_error("listing", e))? {
        scope.check()?;
        if std::time::Instant::now() >= at.deadline {
            return Err(BridgeError::new(
                "file_timeout",
                "directory listing exceeded its IO deadline",
            ));
        }
        let entry = entry.map_err(|e| io_error("listing", e))?;
        let native = entry.file_name();
        let name = native.to_string_lossy().into_owned();
        let metadata = dir.handle.symlink_metadata(&native).ok();
        children.push((name, native.to_str().is_none(), native, metadata));
    }
    children.sort_by(|left, right| {
        let left_dir = left.3.as_ref().is_some_and(Metadata::is_dir);
        let right_dir = right.3.as_ref().is_some_and(Metadata::is_dir);
        right_dir.cmp(&left_dir).then_with(|| left.0.cmp(&right.0))
    });
    for (name, name_lossy, native, metadata) in children {
        scope.check()?;
        dir.verify().map_err(|e| io_error("listing", e))?;
        if std::time::Instant::now() >= at.deadline {
            return Err(BridgeError::new(
                "file_timeout",
                "directory listing exceeded its IO deadline",
            ));
        }
        if at.after.is_none() && at.entries.len() >= limit {
            *at.truncated = true;
            return Ok(());
        }
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let kind = match &metadata {
            Some(m) if m.file_type().is_symlink() => "symlink",
            Some(m) if m.is_dir() => "dir",
            Some(m) if m.is_file() => "file",
            _ => "other",
        };
        let entry = FileEntry {
            path: relative.clone(),
            kind: kind.to_owned(),
            size: metadata.as_ref().filter(|m| m.is_file()).map(Metadata::len),
            modified_ms: metadata
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.into_std().duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis().min(u64::MAX as u128) as u64),
            error: None,
            name_lossy,
        };
        // Before the cursor: walked for its place in the order, not returned.
        let passed = at.after.as_deref() == Some(relative.as_str());
        let returned = at.after.is_none();
        if passed {
            *at.after = None;
        }
        let slot = at.entries.len();
        if returned {
            at.entries.push(entry);
        }
        if kind == "dir" && depth > 0 {
            match dir.child(&native) {
                Ok(child) => walk(scope, &child, &relative, depth - 1, limit, at)?,
                Err(error) if returned => at.entries[slot].error = Some(error.to_string()),
                Err(_) => {}
            }
            if *at.truncated {
                return Ok(());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
