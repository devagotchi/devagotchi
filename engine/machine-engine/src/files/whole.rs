//! A whole file's bytes, read under the same policy as `read_file`: for a document job, which
//! takes every file it names whole, read by the broker before the job starts
//! (`.ai/machines/patterns/documents.md`, D2). The caller's cap is checked against the file's size
//! before anything is allocated, and the read is capped again in case the file grows.

use std::io::Read;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::{Op, Scope, checked, display, io_error};

/// A file read whole: its canonical path and its bytes.
pub(crate) struct Whole {
    pub(crate) path: String,
    pub(crate) bytes: Vec<u8>,
}

impl Scope<'_> {
    /// The bytes of the regular file at `path`, refused with `too_large(size)` when it holds
    /// more than `cap` bytes.
    pub(crate) fn whole(
        &self,
        path: &str,
        cap: u64,
        too_large: &dyn Fn(u64) -> BridgeError,
    ) -> BridgeResult<Whole> {
        let canonical = self.resolve(path)?;
        let shown = display(&canonical)?;
        let entry = checked::Entry::at(&canonical).map_err(|e| io_error(Op::Read, &shown, e))?;
        let mut file = entry.read().map_err(|e| io_error(Op::Read, &shown, e))?;
        let metadata = file.metadata().map_err(|e| io_error(Op::Read, &shown, e))?;
        if !metadata.is_file() {
            return Err(BridgeError::new(
                "not_a_file",
                format!("{shown} is not a regular file"),
            ));
        }
        if metadata.len() > cap {
            return Err(too_large(metadata.len()));
        }
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        checked::Reader::new(&mut file, self)
            .take(cap + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| io_error(Op::Read, &shown, e))?;
        if bytes.len() as u64 > cap {
            return Err(too_large(bytes.len() as u64));
        }
        self.check()?;
        entry
            .parent
            .verify()
            .map_err(|e| io_error(Op::Read, &shown, e))?;
        Ok(Whole { path: shown, bytes })
    }
}
