//! A new package from an open one: named parts replaced, added or removed, every other part
//! copied raw (its compressed bytes, checksum and method unchanged), in the package's order.

use std::collections::HashSet;
use std::io::{Cursor, Write};

use devagotchi_contracts::{BridgeError, BridgeResult};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use super::open::{Package, refusal};
use super::{damaged, limit, too_large};

/// One change [`Package::rewrite`] makes.
#[derive(Debug, Clone, Copy)]
pub enum Change<'c> {
    /// The part `name` holds `bytes`: replaced where the package has it (keeping its place
    /// and its time), added at the end where it does not. Written with deflate.
    Put { name: &'c str, bytes: &'c [u8] },
    /// The package no longer has the part `name` (nothing when it had none).
    Remove { name: &'c str },
}

impl Change<'_> {
    fn name(&self) -> &str {
        match self {
            Change::Put { name, .. } | Change::Remove { name } => name,
        }
    }
}

impl Package<'_> {
    /// The package with `changes` made: every part no change names is copied raw, byte for
    /// byte, in its place; so is the archive comment. A part put is bounded by
    /// `MAX_PACKAGE_PART_BYTES`, and the package made by `MAX_DOCUMENT_BYTES`. Two changes
    /// naming one part are refused: their order would decide the result.
    pub fn rewrite(&mut self, changes: &[Change<'_>]) -> BridgeResult<Vec<u8>> {
        let mut named = HashSet::new();
        for change in changes {
            if !named.insert(change.name()) {
                return Err(BridgeError::new(
                    "invalid_request",
                    format!(
                        "The part {} is changed twice; change it once",
                        change.name()
                    ),
                ));
            }
            if let Change::Put { name, bytes } = change
                && bytes.len() as u64 > self.limits.part_bytes
            {
                return Err(limit(
                    format!("The part {name} would hold {} bytes", bytes.len()),
                    self.limits.part_bytes,
                    "MAX_PACKAGE_PART_BYTES",
                ));
            }
        }
        let mut out = ZipWriter::new(Cursor::new(Vec::new()));
        out.set_raw_comment(self.archive.comment().into())
            .map_err(written)?;
        let mut placed = HashSet::new();
        for index in 0..self.archive.len() {
            let (name, modified) = {
                let entry = self.archive.by_index_data(index).map_err(refusal)?;
                let name = entry.name().map_err(refusal)?.into_owned();
                (name, entry.last_modified())
            };
            match changes.iter().find(|change| change.name() == name) {
                Some(Change::Remove { .. }) => {}
                Some(Change::Put { bytes, .. }) => {
                    put(&mut out, &name, bytes, modified.unwrap_or_default())?;
                    placed.insert(name);
                }
                None => {
                    let raw = self.archive.by_index_raw(index).map_err(refusal)?;
                    out.raw_copy_file(raw).map_err(refusal)?;
                }
            }
        }
        for change in changes {
            if let Change::Put { name, bytes } = change
                && !placed.contains(*name)
            {
                put(&mut out, name, bytes, DateTime::default())?;
            }
        }
        let bytes = out.finish().map_err(written)?.into_inner();
        let size = bytes.len() as u64;
        if size > self.limits.document_bytes {
            return Err(too_large(
                "The package made",
                size,
                self.limits.document_bytes,
            ));
        }
        Ok(bytes)
    }
}

/// `bytes` as the part `name`, deflated, stamped `modified` (never the clock: pattern D2).
fn put(
    out: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    bytes: &[u8],
    modified: DateTime,
) -> BridgeResult<()> {
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(modified);
    out.start_file(name, options).map_err(written)?;
    out.write_all(bytes).map_err(|error| damaged(error))
}

/// The writer failed on bytes in memory: a part it could not encode.
fn written(error: zip::result::ZipError) -> BridgeError {
    damaged(format!("the new package could not be written: {error}"))
}
