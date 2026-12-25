//! `edit_docx`: exact XML replaced in one part. `old_xml` is matched in the part's XML view
//! (what `read_docx` shows with `mode: xml`), it must occur exactly the expected number of
//! times, and each match changes only the part's bytes it shows; the part must then be
//! well-formed XML (the Go bridge never checked), or nothing is written. Every other part is
//! copied byte for byte (`crate::package`).

use devagotchi_contracts::{BridgeError, BridgeResult, REFUSAL_DOCUMENT_LIMIT};
use serde::{Deserialize, Serialize};

use super::parts::{self, Part, parts};
use super::view::{View, closest, compact};
use super::xml::{damaged, tokens};
use crate::package::{Change, Package};

/// What an edit asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub part: String,
    pub old_xml: String,
    pub new_xml: String,
    pub expected_replacements: u32,
}

/// An edited document: its bytes, the part changed and how many times.
#[derive(Debug)]
pub struct Edited {
    pub bytes: Vec<u8>,
    pub part: String,
    pub replacements: u32,
}

/// `edit` checked before any file is read: something to find, and a count to find it.
pub fn check(edit: &Edit) -> BridgeResult<()> {
    if edit.old_xml.trim().is_empty() {
        return Err(BridgeError::new(
            "invalid_request",
            "old_xml must hold the XML to replace, copied from read_docx with mode xml",
        ));
    }
    if edit.expected_replacements == 0 {
        return Err(BridgeError::new(
            "invalid_request",
            "expected_replacements must be at least 1",
        ));
    }
    Ok(())
}

/// What a miss says: how many times `old` was found, and the closest line when it was not.
fn mismatch(view: &View, part: &Part, edit: &Edit, found: usize) -> BridgeError {
    let mut message = format!(
        "old_xml occurs {found} times in the part {}, not {}; nothing was changed.",
        part.short, edit.expected_replacements
    );
    if found == 0 {
        match closest(&view.text, &edit.old_xml) {
            Some((line, text)) => {
                let shown: String = text.chars().take(240).collect();
                message.push_str(&format!(
                    " The closest is line {line} of read_docx's xml view (offset {line}): {shown}"
                ));
            }
            None => message.push_str(
                " Nothing like it is there: read the part again with read_docx mode xml and copy the lines exactly.",
            ),
        }
    } else {
        message.push_str(
            " Include more of the lines around it to make it unique, or set expected_replacements.",
        );
    }
    BridgeError::new("edit_mismatch", message)
}

/// `bytes`, a Word document, with `edit` made.
pub fn edit(bytes: &[u8], edit: &Edit) -> BridgeResult<Edited> {
    check(edit)?;
    super::admit(bytes)?;
    let mut package = Package::open(bytes)?;
    let all = parts(&mut package)?;
    let part = parts::named(&all, &edit.part)?.clone();
    let xml = parts::read(&mut package, &part)?;
    let view = View::of(&xml, &part.name)?;
    let found: Vec<usize> = view
        .text
        .match_indices(edit.old_xml.as_str())
        .map(|(at, _)| at)
        .collect();
    if found.len() != edit.expected_replacements as usize {
        return Err(mismatch(&view, &part, edit, found.len()));
    }
    let new = compact(&edit.new_xml);
    let mut changed = String::with_capacity(xml.len() + new.len() * found.len());
    let mut copied = 0;
    for at in found {
        let (start, end) = view.source(at, at + edit.old_xml.len()).ok_or_else(|| {
            BridgeError::new(
                "invalid_request",
                "old_xml holds only the view's indentation and line breaks; include the XML itself",
            )
        })?;
        changed.push_str(&xml[copied..start]);
        changed.push_str(&new);
        copied = end;
    }
    changed.push_str(&xml[copied..]);
    tokens(&changed, &part.name).map_err(|refused| {
        if refused.code == REFUSAL_DOCUMENT_LIMIT {
            return refused;
        }
        damaged(
            &part.name,
            format!(
                "the edit would leave it ill-formed ({}); nothing was changed. new_xml must close every element it opens",
                refused.message
            ),
        )
    })?;
    let bytes = package.rewrite(&[Change::Put {
        name: &part.name,
        bytes: changed.as_bytes(),
    }])?;
    Ok(Edited {
        bytes,
        part: part.short,
        replacements: edit.expected_replacements,
    })
}
