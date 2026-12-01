//! The zip package under `.xlsx` and `.docx` (OOXML, ECMA-376 part 2): opened bounded, a part
//! read, and a new package written that replaces the named parts and copies every other part
//! raw, byte for byte. No library round-trips a whole workbook or document (documents plan,
//! decision 5): what an edit does not touch, it does not rewrite.
//!
//! Every bound is checked before the reader trusts the file (pattern D4): the file's size; the
//! entry count the end-of-central-directory record declares, before the directory is parsed;
//! the headers' consistency (duplicate names, overlapping entries, local headers that disagree
//! with the central directory, unlisted local headers); each part's declared size before
//! anything is allocated by it, and the bytes it actually inflates to, read through
//! `Read::take`; and the package's inflated total.
//!
//! Owns: no state; a [`Package`] borrows the bytes it was opened on.
//! Serves: [`Package::open`], [`Package::read_part`], [`Package::rewrite`], for the Excel and
//! Word formats (DOC3, DOC4).
//! Settings: none; the bounds are `devagotchi-contracts`' `MAX_DOCUMENT_BYTES`,
//! `MAX_PACKAGE_ENTRIES`, `MAX_PACKAGE_PART_BYTES` and `MAX_PACKAGE_TOTAL_BYTES` ([`Limits`]).
//! Depends on: `zip` (deflate only), `devagotchi-contracts` for the bounds and refusal codes.

mod directory;
mod open;
mod rewrite;

pub use open::Package;
pub use rewrite::Change;

use devagotchi_contracts::{
    BridgeError, MAX_DOCUMENT_BYTES, MAX_PACKAGE_ENTRIES, MAX_PACKAGE_PART_BYTES,
    MAX_PACKAGE_TOTAL_BYTES, REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_DOCUMENT_TOO_LARGE,
};

/// The bounds a package is opened under. [`Limits::default`] is the contracts' bounds; a
/// test passes smaller ones to reach each refusal without building a file of that size. A
/// refusal names the contracts' constant whichever value it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// `MAX_DOCUMENT_BYTES`: the package file, and a package [`Package::rewrite`] makes.
    pub document_bytes: u64,
    /// `MAX_PACKAGE_ENTRIES`: entries the central directory may list.
    pub entries: u64,
    /// `MAX_PACKAGE_PART_BYTES`: one part, decompressed.
    pub part_bytes: u64,
    /// `MAX_PACKAGE_TOTAL_BYTES`: every part, decompressed: declared at open, inflated on read.
    pub total_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            document_bytes: MAX_DOCUMENT_BYTES,
            entries: MAX_PACKAGE_ENTRIES,
            part_bytes: MAX_PACKAGE_PART_BYTES,
            total_bytes: MAX_PACKAGE_TOTAL_BYTES,
        }
    }
}

fn too_large(what: &str, size: u64, bound: u64) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_TOO_LARGE,
        format!("{what} is {size} bytes; at most {bound} (MAX_DOCUMENT_BYTES)"),
    )
}

fn limit(what: String, bound: u64, name: &str) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_LIMIT,
        format!("{what}; at most {bound} ({name})"),
    )
}

fn damaged(why: impl std::fmt::Display) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_DAMAGED,
        format!("The package is damaged: {why}"),
    )
}

#[cfg(test)]
mod tests;
