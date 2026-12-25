//! Opening a package under its bounds, and reading one part of it.

use std::io::{Cursor, Read};

use devagotchi_contracts::{
    BridgeError, BridgeResult, REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_FORMAT_UNSUPPORTED,
};
use zip::result::ZipError;
use zip::{CompressionMethod, ZipArchive};

use super::directory::declared_entries;
use super::{Limits, damaged, limit, too_large};

/// A zip package opened under [`Limits`], borrowing the bytes it was opened on. Its central
/// directory has been checked; its parts are read one at a time, each bounded.
pub struct Package<'a> {
    pub(super) archive: ZipArchive<Cursor<&'a [u8]>>,
    pub(super) limits: Limits,
    /// Bytes inflated by [`Package::read_part`] so far, held under `limits.total_bytes`.
    inflated: u64,
}

/// A zip error as a refusal: a method or feature this build does not read is
/// `format_unsupported`; anything else is damage.
pub(super) fn refusal(error: ZipError) -> BridgeError {
    match error {
        ZipError::UnsupportedArchive(what) => BridgeError::new(
            REFUSAL_FORMAT_UNSUPPORTED,
            format!("The package uses what this build does not read: {what}"),
        ),
        other => damaged(other),
    }
}

impl<'a> Package<'a> {
    /// `bytes` as a package under the contracts' bounds.
    pub fn open(bytes: &'a [u8]) -> BridgeResult<Self> {
        Self::open_with(bytes, Limits::default())
    }

    /// `bytes` as a package under `limits`: refused `document_too_large` past the size bound,
    /// `document_limit` past the entry count or the declared total, and `document_damaged`
    /// when it is no zip, is truncated, or its headers disagree or overlap.
    pub fn open_with(bytes: &'a [u8], limits: Limits) -> BridgeResult<Self> {
        let size = bytes.len() as u64;
        if size > limits.document_bytes {
            return Err(too_large("The package", size, limits.document_bytes));
        }
        let declared = declared_entries(bytes).ok_or_else(|| {
            damaged("it has no end of central directory record (truncated, or not a zip)")
        })?;
        if declared > limits.entries {
            return Err(limit(
                format!("The package lists {declared} entries"),
                limits.entries,
                "MAX_PACKAGE_ENTRIES",
            ));
        }
        let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(refusal)?;
        let entries = archive.len() as u64;
        if entries > limits.entries {
            return Err(limit(
                format!("The package lists {entries} entries"),
                limits.entries,
                "MAX_PACKAGE_ENTRIES",
            ));
        }
        // Duplicate names, overlapping entries, local headers that disagree with the central
        // directory, and local headers it does not list.
        archive.validate_header_consistency().map_err(refusal)?;
        let mut total = 0u128;
        for index in 0..archive.len() {
            let entry = archive.by_index_data(index).map_err(refusal)?;
            total += u128::from(entry.size());
        }
        if total > u128::from(limits.total_bytes) {
            return Err(limit(
                format!("The package's parts declare {total} bytes decompressed"),
                limits.total_bytes,
                "MAX_PACKAGE_TOTAL_BYTES",
            ));
        }
        Ok(Self {
            archive,
            limits,
            inflated: 0,
        })
    }

    /// Every part's name, in the package's order.
    pub fn names(&self) -> BridgeResult<Vec<String>> {
        (0..self.archive.len())
            .map(|index| {
                let entry = self.archive.by_index_data(index).map_err(refusal)?;
                entry.name().map(|name| name.into_owned()).map_err(refusal)
            })
            .collect()
    }

    /// The part named `name`, decompressed, or `None` when the package has no such part. Its
    /// declared size is checked against `MAX_PACKAGE_PART_BYTES` and what remains of
    /// `MAX_PACKAGE_TOTAL_BYTES` before anything is allocated; it is read through `take` at
    /// that size, so a part that inflates past what it declares is refused
    /// `document_damaged` after at most one byte more, never buffered.
    pub fn read_part(&mut self, name: &str) -> BridgeResult<Option<Vec<u8>>> {
        let Some(index) = self.archive.index_for_name(name) else {
            return Ok(None);
        };
        let declared = {
            let entry = self.archive.by_index_data(index).map_err(refusal)?;
            if entry.encrypted() {
                return Err(BridgeError::new(
                    REFUSAL_DOCUMENT_ENCRYPTED,
                    format!("The package's part {name} is encrypted"),
                ));
            }
            let method = entry.compression();
            if !matches!(
                method,
                CompressionMethod::Stored | CompressionMethod::Deflated
            ) {
                return Err(BridgeError::new(
                    REFUSAL_FORMAT_UNSUPPORTED,
                    format!(
                        "The package's part {name} is compressed with {method}; only stored and deflate are read"
                    ),
                ));
            }
            entry.size()
        };
        if declared > self.limits.part_bytes {
            return Err(limit(
                format!("The package's part {name} declares {declared} bytes decompressed"),
                self.limits.part_bytes,
                "MAX_PACKAGE_PART_BYTES",
            ));
        }
        let after = self.inflated.saturating_add(declared);
        if after > self.limits.total_bytes {
            return Err(limit(
                format!(
                    "Reading the package's part {name} brings what was decompressed to {after} bytes"
                ),
                self.limits.total_bytes,
                "MAX_PACKAGE_TOTAL_BYTES",
            ));
        }
        let mut file = self.archive.by_index(index).map_err(refusal)?;
        // `declared` is at most `part_bytes`, so this allocation is bounded before any byte
        // of the part is trusted.
        let mut bytes = Vec::with_capacity(usize::try_from(declared).unwrap_or(0));
        (&mut file)
            .take(declared)
            .read_to_end(&mut bytes)
            .map_err(|error| damaged(format!("its part {name}: {error}")))?;
        if (bytes.len() as u64) < declared {
            return Err(damaged(format!(
                "its part {name} inflates to {} bytes, not the {declared} it declares",
                bytes.len()
            )));
        }
        // One read past the declared size: the end (where the checksum is checked), or a part
        // that inflates to more than it declares (zip bomb).
        let mut past = [0u8; 1];
        match file.read(&mut past) {
            Ok(0) => {}
            Ok(_) => {
                return Err(damaged(format!(
                    "its part {name} inflates past the {declared} bytes it declares"
                )));
            }
            Err(error) => {
                return Err(damaged(format!(
                    "its part {name}, declaring {declared} bytes: {error}"
                )));
            }
        }
        self.inflated = after;
        Ok(Some(bytes))
    }
}
