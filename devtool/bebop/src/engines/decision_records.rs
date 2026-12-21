//! `decision_records`: one decision log, numbered once (ADR 0009, point 2). Every file in the
//! decisions folder is named `NNNN-<kebab-case>.md`, its four-digit number used by no other,
//! and its front matter holds `status` (one of the rule's) and `areas: [<area>, …]`, each an
//! area. The areas are computed from the tree: `<domain_prefix><folder>` for each folder of
//! `domains` (`_` written `-`), and the rule's own list. Every folder of the area folders
//! (`.ai/areas/`, `.ai/archive/`) is named as an area too. One finding per file or folder.

use std::collections::{BTreeMap, BTreeSet};

use super::{Finding, is_kebab, markdown};
use crate::rules::Decisions;
use crate::tree::{self, Scope, Tree};

/// Every area name: the rule's own, and one per folder of `domains`.
pub(crate) fn areas(tree: &Tree, decisions: &Decisions) -> BTreeSet<String> {
    let mut areas: BTreeSet<String> = decisions.areas.iter().cloned().collect();
    for folder in tree.child_dirs(&decisions.domains) {
        areas.insert(format!(
            "{}{}",
            decisions.domain_prefix,
            tree::name(folder).replace('_', "-")
        ));
    }
    areas
}

/// The four digits a decision's name starts with, before its first `-`.
fn number(name: &str) -> Option<&str> {
    let (number, _) = name.split_once('-')?;
    (number.len() == 4 && number.chars().all(|c| c.is_ascii_digit())).then_some(number)
}

/// The name is `NNNN-<kebab-case>.md`.
fn well_named(name: &str) -> bool {
    name.strip_suffix(".md")
        .and_then(|stem| stem.split_once('-'))
        .is_some_and(|(_, words)| number(name).is_some() && is_kebab(words))
}

pub fn run(tree: &Tree, scope: &Scope, decisions: &Decisions) -> Result<Vec<Finding>, String> {
    let valid = areas(tree, decisions);
    let listed = valid.iter().cloned().collect::<Vec<_>>().join(", ");
    let records: Vec<&str> = tree
        .child_files(&decisions.folder)
        .into_iter()
        .filter(|path| scope.contains(path))
        .collect();
    let next = records
        .iter()
        .filter_map(|path| number(tree::name(path))?.parse::<u32>().ok())
        .max()
        .map_or(1, |n| n + 1);
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();
    let mut found = Vec::new();
    for path in records {
        let name = tree::name(path);
        let mut problems = Vec::new();
        if !well_named(name) {
            problems.push(format!(
                "`{name}` is not named `NNNN-<what-was-decided>.md` (four digits, a dash, then \
                 kebab-case words): rename it, with the next free number {next:04}"
            ));
        }
        if let Some(n) = number(name) {
            if let Some(earlier) = first.get(n) {
                problems.push(format!(
                    "its number {n} is also `{earlier}`'s: a number is used once; renumber it \
                     {next:04}"
                ));
            } else {
                first.insert(n, path);
            }
        }
        let text = markdown::lf(&tree.read(path)?);
        problems.extend(front_matter(&text, decisions, &valid, &listed));
        if !problems.is_empty() {
            found.push(
                Finding::new(path)
                    .with("problem", problems.join("; "))
                    .with("areas", listed.clone()),
            );
        }
    }
    for folder in tree.dirs().filter(|dir| {
        scope.contains(dir)
            && decisions
                .area_folders
                .iter()
                .any(|f| f == tree::parent(dir))
    }) {
        let name = tree::name(folder);
        if !valid.contains(name) {
            found.push(
                Finding::new(folder)
                    .with(
                        "problem",
                        format!(
                            "`{name}` is not an area: an area is `{}<folder>` for a folder of \
                             `{}/` or one of the rule's names; `git mv` the folder to the area \
                             whose code its documents govern",
                            decisions.domain_prefix, decisions.domains
                        ),
                    )
                    .with("areas", listed.clone()),
            );
        }
    }
    Ok(found)
}

fn front_matter(
    text: &str,
    decisions: &Decisions,
    valid: &BTreeSet<String>,
    listed: &str,
) -> Vec<String> {
    let statuses = decisions.statuses.join(" | ");
    let Some(fields) = markdown::front_matter(text) else {
        return vec![format!(
            "it has no front matter: start it with a line `---`, then `status: <{statuses}>`, \
             `areas: [<area>, …]` and a line `---`"
        )];
    };
    let mut problems = Vec::new();
    match fields.get("status").map(String::as_str) {
        None | Some("") => {
            problems.push(format!("`status` is missing: add `status: <{statuses}>`"))
        }
        Some(status) if !decisions.statuses.iter().any(|s| s == status) => {
            problems.push(format!(
                "`status: {status}` is not a decision's status: set one of {}",
                decisions.statuses.join(", ")
            ));
        }
        Some(_) => {}
    }
    match fields.get("areas").map(String::as_str) {
        None | Some("") => problems.push(
            "`areas` is missing: add `areas: [<area>, …]`, the areas the decision governs"
                .to_owned(),
        ),
        Some(value) => {
            let inside = value
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'));
            let names: Vec<&str> = inside
                .map(|inside| {
                    inside
                        .split(',')
                        .map(str::trim)
                        .filter(|name| !name.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            if names.is_empty() {
                problems.push(format!(
                    "`areas: {value}` is not a list of areas: write `areas: [<area>, …]`"
                ));
            }
            for name in names.into_iter().filter(|name| !valid.contains(*name)) {
                problems.push(format!(
                    "`{name}` in `areas` is not an area: name one of {listed}"
                ));
            }
        }
    }
    problems
}
