//! `edit_pdf`: an existing PDF's pages changed in order, each step on the result of the one
//! before (delete, insert, rotate, merge). lopdf has no insert, merge or rotate of its own,
//! so the edit first lays the page tree flat: every page directly under the root `Pages`
//! node, with what it inherited (resources, media box, crop box, rotation) copied onto it.
//! Every step is then a change to one ordered list of pages, and pages taken from another
//! PDF keep how they looked. Objects nothing points to any more are dropped before saving.

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, MAX_PDF_OPERATIONS, MAX_PDF_PAGES,
    REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_DOCUMENT_TOO_LARGE,
};
use lopdf::{Dictionary, Document, Object, ObjectId};

use super::write::{self, Write, Written};
use super::{load, page_count};

/// Where inserted pages come from.
#[derive(Debug, Clone, Copy)]
pub enum Pages<'a> {
    /// Every page of another PDF.
    Pdf(&'a [u8]),
    /// Markdown, set as `write_pdf` sets it.
    Markdown(&'a str),
}

/// One step of an edit. Pages are counted from 1, as the steps before left them.
#[derive(Debug, Clone, Copy)]
pub enum Step<'a> {
    Delete(&'a [u32]),
    Insert { at: u32, pages: Pages<'a> },
    Rotate { pages: &'a [u32], degrees: i32 },
    Merge(&'a [u8]),
}

/// What a page may inherit from the page tree above it (PDF 32000-1, 7.7.3.4).
const INHERITED: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];
/// Deepest page tree walked up from a page; deeper is a damaged (or looping) tree.
const MAX_TREE_DEPTH: usize = 64;

fn damaged(message: impl Into<String>) -> BridgeError {
    BridgeError::new(REFUSAL_DOCUMENT_DAMAGED, message)
}

fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

/// The request's own bound, checked before any file is read: 1..=`MAX_PDF_OPERATIONS` steps.
pub fn check(steps: usize) -> BridgeResult<()> {
    if !(1..=MAX_PDF_OPERATIONS).contains(&steps) {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "operations must hold 1..={MAX_PDF_OPERATIONS} steps (MAX_PDF_OPERATIONS); it holds {steps}"
            ),
        ));
    }
    Ok(())
}

/// A loaded PDF whose pages sit flat under its root `Pages` node, in order.
struct Flat {
    document: Document,
    root: ObjectId,
    order: Vec<ObjectId>,
}

impl Flat {
    fn new(bytes: &[u8]) -> BridgeResult<Self> {
        let mut document = load(bytes)?;
        if document.was_encrypted() || document.is_encrypted() {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_ENCRYPTED,
                "an encrypted PDF is not edited here; remove its password first",
            ));
        }
        let order: Vec<ObjectId> = document.get_pages().into_values().collect();
        page_count(&document.get_pages())?;
        let root = document
            .catalog()
            .and_then(|catalog| catalog.get(b"Pages"))
            .and_then(Object::as_reference)
            .map_err(|error| damaged(format!("the PDF has no page tree: {error}")))?;
        for page in &order {
            let mut inherited = Vec::new();
            for key in INHERITED {
                if let Some(value) = inherited_value(&document, *page, key)? {
                    inherited.push((key, value));
                }
            }
            let dictionary = document
                .get_dictionary_mut(*page)
                .map_err(|error| damaged(format!("a page is not a dictionary: {error}")))?;
            for (key, value) in inherited {
                dictionary.set(key, value);
            }
            dictionary.set("Parent", root);
        }
        let mut flat = Self {
            document,
            root,
            order,
        };
        flat.settle();
        Ok(flat)
    }

    /// The root `Pages` node made to list `order`, and nothing else.
    fn settle(&mut self) {
        let mut pages = Dictionary::new();
        pages.set("Type", Object::Name(b"Pages".to_vec()));
        pages.set(
            "Kids",
            Object::Array(self.order.iter().map(|id| Object::Reference(*id)).collect()),
        );
        pages.set("Count", Object::Integer(self.order.len() as i64));
        self.document
            .objects
            .insert(self.root, Object::Dictionary(pages));
    }

    /// The zero-based places of `pages` (counted from 1), each checked against the pages
    /// there are now.
    fn places(&self, pages: &[u32], step: usize) -> BridgeResult<Vec<usize>> {
        if pages.is_empty() {
            return Err(invalid(format!("step {step} names no pages")));
        }
        let total = self.order.len();
        pages
            .iter()
            .map(|page| match *page as usize {
                place @ 1.. if place <= total => Ok(place - 1),
                _ => Err(invalid(format!(
                    "step {step} names page {page}; the document has {total} pages at that step"
                ))),
            })
            .collect()
    }

    /// Every page of `other`, its objects renumbered past this document's, put at `at`.
    fn take(&mut self, mut other: Flat, at: usize) -> BridgeResult<()> {
        other
            .document
            .renumber_objects_with(self.document.max_id.saturating_add(1));
        // Renumbering moved the other document's root and pages; find them again.
        let order: Vec<ObjectId> = other.document.get_pages().into_values().collect();
        self.document.max_id = self.document.max_id.max(other.document.max_id);
        for (id, object) in std::mem::take(&mut other.document.objects) {
            self.document.objects.insert(id, object);
        }
        for page in &order {
            self.document
                .get_dictionary_mut(*page)
                .map_err(|error| damaged(format!("an inserted page is not a dictionary: {error}")))?
                .set("Parent", self.root);
        }
        let total = self.order.len() + order.len();
        if total > MAX_PDF_PAGES as usize {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_LIMIT,
                format!(
                    "the PDF would have {total} pages; at most {MAX_PDF_PAGES} (MAX_PDF_PAGES)"
                ),
            ));
        }
        self.order.splice(at..at, order);
        self.settle();
        Ok(())
    }
}

/// The value `key` has on `page` or the nearest node above it, if any.
fn inherited_value(
    document: &Document,
    page: ObjectId,
    key: &[u8],
) -> BridgeResult<Option<Object>> {
    let mut node = page;
    for _ in 0..MAX_TREE_DEPTH {
        let dictionary = document
            .get_dictionary(node)
            .map_err(|error| damaged(format!("the page tree is broken: {error}")))?;
        if let Ok(value) = dictionary.get(key) {
            return Ok(Some(value.clone()));
        }
        match dictionary.get(b"Parent").and_then(Object::as_reference) {
            Ok(parent) => node = parent,
            Err(_) => return Ok(None),
        }
    }
    Err(damaged(format!(
        "the page tree is deeper than {MAX_TREE_DEPTH} levels, or loops"
    )))
}

/// `bytes` with `steps` applied in order. Markdown pages are set with `job`'s fonts, images
/// and date. Refused `invalid_request` for a page that is not there at its step,
/// `document_encrypted` for an encrypted PDF, and the read and write bounds' refusals.
pub fn edit(bytes: &[u8], steps: &[Step<'_>], job: &Write<'_>) -> BridgeResult<Written> {
    check(steps.len())?;
    let mut flat = Flat::new(bytes)?;
    for (index, step) in steps.iter().enumerate() {
        let number = index + 1;
        match *step {
            Step::Delete(pages) => {
                let mut places = flat.places(pages, number)?;
                places.sort_unstable();
                places.dedup();
                for place in places.into_iter().rev() {
                    flat.order.remove(place);
                }
                flat.settle();
            }
            Step::Rotate { pages, degrees } => {
                if degrees % 90 != 0 || !(-270..=270).contains(&degrees) {
                    return Err(invalid(format!(
                        "step {number} rotates by {degrees} degrees; use 90, 180 or 270"
                    )));
                }
                for place in flat.places(pages, number)? {
                    let id = flat.order[place];
                    let page = flat
                        .document
                        .get_dictionary_mut(id)
                        .map_err(|error| damaged(format!("a page is not a dictionary: {error}")))?;
                    let now = page.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0);
                    page.set(
                        "Rotate",
                        Object::Integer((now + i64::from(degrees)).rem_euclid(360)),
                    );
                }
            }
            Step::Insert { at, pages } => {
                let total = flat.order.len();
                if at == 0 || at as usize > total + 1 {
                    return Err(invalid(format!(
                        "step {number} inserts at page {at}; the document has {total} pages at that step (1..={} inserts)",
                        total + 1
                    )));
                }
                let other = match pages {
                    Pages::Pdf(bytes) => Flat::new(bytes)?,
                    Pages::Markdown(markdown) => Flat::new(&write::write(markdown, job)?.bytes)?,
                };
                flat.take(other, at as usize - 1)?;
            }
            Step::Merge(bytes) => {
                let other = Flat::new(bytes)?;
                let end = flat.order.len();
                flat.take(other, end)?;
            }
        }
    }
    if flat.order.is_empty() {
        return Err(invalid("the edit would leave the PDF with no pages"));
    }
    flat.document.prune_objects();
    let pages = flat.order.len() as u32;
    let mut out = Vec::new();
    flat.document
        .save_to(&mut out)
        .map_err(|error| damaged(format!("the edited PDF could not be written: {error}")))?;
    if out.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the edited PDF would be {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                out.len()
            ),
        ));
    }
    Ok(Written { bytes: out, pages })
}
