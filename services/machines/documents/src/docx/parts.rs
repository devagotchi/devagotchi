//! Which parts of a package the Word tools show and change: the main document (found from the
//! package's relationships, as Word finds it), then each header and footer it relates to. A
//! read and an edit take the same list, so an edit never reaches a part the reader cannot
//! show (a bug of the Go bridge, which fell through to headers and footers on a miss).

use devagotchi_contracts::{BridgeError, BridgeResult, REFUSAL_DOCUMENT_DAMAGED};
use quick_xml::events::Event;

use super::xml::{attribute, damaged, reader, text};
use crate::package::Package;

/// The name a read or an edit gives the main document part.
pub const DOCUMENT: &str = "document";

/// One part the tools show: its short name (`document`, `header1`) and its name in the
/// package (`word/header1.xml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub short: String,
    pub name: String,
}

/// The relationships `rels` holds: `(type, target)` of each internal one.
fn relationships(rels: &[u8], part: &str) -> BridgeResult<Vec<(String, String)>> {
    let xml = text(rels, part)?;
    let (mut reader, _) = reader(xml);
    let mut found = Vec::new();
    loop {
        match reader
            .read_event()
            .map_err(|error| damaged(part, format!("not well-formed XML: {error}")))?
        {
            Event::Start(element) | Event::Empty(element)
                if element.local_name().as_ref() == "Relationship" =>
            {
                let external = attribute(&element, "TargetMode")
                    .is_some_and(|mode| mode.eq_ignore_ascii_case("External"));
                if let (false, Some(kind), Some(target)) = (
                    external,
                    attribute(&element, "Type"),
                    attribute(&element, "Target"),
                ) {
                    found.push((kind, target));
                }
            }
            Event::Eof => return Ok(found),
            _ => {}
        }
    }
}

/// `target` from the part in `directory` (`word`) as a package part name: `/` starts from the
/// package's root, `..` climbs.
fn resolve(directory: &str, target: &str) -> String {
    let mut path: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        directory
            .split('/')
            .filter(|step| !step.is_empty())
            .collect()
    };
    for step in target.split('/') {
        match step {
            "" | "." => {}
            ".." => {
                path.pop();
            }
            step => path.push(step),
        }
    }
    path.join("/")
}

/// Every part the tools show, the main document first, then the headers and the footers each
/// in their number's order.
pub fn parts(package: &mut Package<'_>) -> BridgeResult<Vec<Part>> {
    let root = package
        .read_part("_rels/.rels")?
        .ok_or_else(|| damaged("_rels/.rels", "the package has no relationships"))?;
    let main = relationships(&root, "_rels/.rels")?
        .into_iter()
        .find(|(kind, _)| kind.ends_with("/officeDocument"))
        .map(|(_, target)| resolve("", &target))
        .ok_or_else(|| {
            BridgeError::new(
                REFUSAL_DOCUMENT_DAMAGED,
                "the package names no main document; it is not a Word document",
            )
        })?;
    let (directory, file) = main.rsplit_once('/').unwrap_or(("", main.as_str()));
    let rels_name = if directory.is_empty() {
        format!("_rels/{file}.rels")
    } else {
        format!("{directory}/_rels/{file}.rels")
    };
    let mut others = Vec::new();
    if let Some(rels) = package.read_part(&rels_name)? {
        for (kind, target) in relationships(&rels, &rels_name)? {
            if kind.ends_with("/header") || kind.ends_with("/footer") {
                let name = resolve(directory, &target);
                let short = name
                    .rsplit('/')
                    .next()
                    .unwrap_or(&name)
                    .trim_end_matches(".xml")
                    .to_owned();
                if !others.iter().any(|known: &Part| known.name == name) {
                    others.push(Part { short, name });
                }
            }
        }
    }
    others.sort_by_key(|part| order(&part.short));
    let mut all = vec![Part {
        short: DOCUMENT.to_owned(),
        name: main,
    }];
    all.extend(others);
    Ok(all)
}

/// Headers before footers, each by its number (`header2` before `header10`).
fn order(short: &str) -> (bool, String, u64) {
    let digits = short.trim_start_matches(|ch: char| !ch.is_ascii_digit());
    let stem = &short[..short.len() - digits.len()];
    (
        stem.starts_with("footer"),
        stem.to_owned(),
        digits.parse().unwrap_or(u64::MAX),
    )
}

/// The part `short` names among `parts`, or `invalid_request` naming those there are.
pub fn named<'p>(parts: &'p [Part], short: &str) -> BridgeResult<&'p Part> {
    parts
        .iter()
        .find(|part| part.short == short)
        .ok_or_else(|| {
            let names: Vec<&str> = parts.iter().map(|part| part.short.as_str()).collect();
            BridgeError::new(
                "invalid_request",
                format!(
                    "the document has no part {short}; its parts are {}",
                    names.join(", ")
                ),
            )
        })
}

/// The part `part` from `package`, as text: refused `document_damaged` when the package lacks
/// a part its relationships name.
pub fn read(package: &mut Package<'_>, part: &Part) -> BridgeResult<String> {
    let bytes = package.read_part(&part.name)?.ok_or_else(|| {
        damaged(
            &part.name,
            "the relationships name it, the package lacks it",
        )
    })?;
    Ok(text(&bytes, &part.name)?.to_owned())
}
