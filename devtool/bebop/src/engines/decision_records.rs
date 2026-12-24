//! `decision_records`: one decision log, numbered once (ADR 0009 point 2), kept by category
//! (ADR 0034). Every file in a numbered sub-folder of the taxonomy
//! (`<root>/<category>/decisions/`, as `taxonomy.toml` names it) other than its card is named
//! `NNNN-<kebab-case>.md`, its four-digit number used by no other record in any category, and
//! its front matter holds `status` (one of its kind's), `categories: [<category>, …]` (the
//! categories it governs, or the taxonomy's word for every one) and `decides` (the one sentence
//! it decides, which the cards show). From the number `[check.sections]` names on, a record's
//! title line is `# <title>`, its number filled in, and its `## ` sections are those the rule
//! lists, in order, the optional ones only when they apply, then only amendments (POA&M 265);
//! the records before it keep their shapes. One finding per record.

use std::collections::{BTreeMap, BTreeSet};

use super::{Finding, is_kebab, markdown};
use crate::rules::Sections;
use crate::taxonomy::{Kind, Taxonomy};
use crate::tree::{self, Scope, Tree};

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

pub fn run(
    tree: &Tree,
    scope: &Scope,
    file: &str,
    sections: Option<&Sections>,
) -> Result<Vec<Finding>, String> {
    let taxonomy = Taxonomy::read(tree, file)?;
    let mut valid: BTreeSet<String> = taxonomy.categories.iter().map(|c| c.name.clone()).collect();
    valid.insert(taxonomy.every.clone());
    let listed = valid.iter().cloned().collect::<Vec<_>>().join(", ");
    let mut records: Vec<(&str, &Kind)> = Vec::new();
    for category in &taxonomy.categories {
        for kind in taxonomy.kinds.iter().filter(|k| k.numbered) {
            let folder = format!("{}/{}/{}", taxonomy.root, category.name, kind.folder);
            for path in tree.child_files(&folder) {
                if tree::name(path) != "README.md" {
                    records.push((path, kind));
                }
            }
        }
    }
    records.sort_by_key(|(path, _)| tree::name(path));
    let next = records
        .iter()
        .filter_map(|(path, _)| number(tree::name(path))?.parse::<u32>().ok())
        .max()
        .map_or(1, |n| n + 1);
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();
    let mut found = Vec::new();
    for (path, kind) in records {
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
                    "its number {n} is also `{earlier}`'s: a number is used once in every \
                     category; renumber it {next:04}"
                ));
            } else {
                first.insert(n, path);
            }
        }
        if !scope.contains(path) {
            continue;
        }
        let text = markdown::lf(&tree.read(path)?);
        problems.extend(front_matter(&text, kind, &valid, &listed));
        if let (Some(sections), Some(n)) = (sections, number(name))
            && n.parse::<u32>().is_ok_and(|n| n >= sections.from)
        {
            problems.extend(shape(&text, n, sections));
        }
        if !problems.is_empty() {
            found.push(
                Finding::new(path)
                    .with("problem", problems.join("; "))
                    .with("categories", listed.clone()),
            );
        }
    }
    Ok(found)
}

fn front_matter(text: &str, kind: &Kind, valid: &BTreeSet<String>, listed: &str) -> Vec<String> {
    let statuses = kind.statuses.join(" | ");
    let Some(fields) = markdown::front_matter(text) else {
        return vec![format!(
            "it has no front matter: start it with a line `---`, then `status: <{statuses}>`, \
             `categories: [<category>, …]`, `decides: <the one sentence it decides>` and a line `---`"
        )];
    };
    let mut problems = Vec::new();
    match fields.get("status").map(String::as_str) {
        None | Some("") => {
            problems.push(format!("`status` is missing: add `status: <{statuses}>`"))
        }
        Some(status) if !kind.statuses.iter().any(|s| s == status) => problems.push(format!(
            "`status: {status}` is not a decision's status: set one of {}",
            kind.statuses.join(", ")
        )),
        Some(_) => {}
    }
    if fields.get("decides").is_none_or(|d| d.trim().is_empty()) {
        problems.push(
            "`decides` is missing: add `decides: <the one sentence it decides>`, which its \
             category's card shows"
                .to_owned(),
        );
    }
    match fields.get("categories").map(String::as_str) {
        None | Some("") => problems.push(
            "`categories` is missing: add `categories: [<category>, …]`, the categories it governs"
                .to_owned(),
        ),
        Some(value) => {
            let names: Vec<&str> = value
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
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
                    "`categories: {value}` is not a list of categories: write `categories: [<category>, …]`"
                ));
            }
            for name in names.into_iter().filter(|name| !valid.contains(*name)) {
                problems.push(format!(
                    "`{name}` in `categories` is not a category: name one of {listed}"
                ));
            }
        }
    }
    problems
}

/// What a record numbered `number` lacks of its title line and its sections.
fn shape(text: &str, number: &str, sections: &Sections) -> Vec<String> {
    let mut problems = Vec::new();
    let title = sections.title.replace("{number}", number);
    match markdown::title(text) {
        Some(found) if found.len() > title.len() && found.starts_with(&title) => {}
        found => problems.push(format!(
            "its title line is {}: write `# {title}<the decision, as a sentence>`",
            found.map_or("missing".to_owned(), |t| format!("`# {t}`"))
        )),
    }
    let order = sections
        .order
        .iter()
        .map(|s| format!("`## {s}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let headings = markdown::headings(text, 2);
    let mut last: Option<usize> = None;
    let mut amended = false;
    for heading in &headings {
        if let Some(at) = sections.order.iter().position(|s| s == heading) {
            if amended {
                problems.push(format!(
                    "`## {heading}` follows an amendment: an amendment comes after the sections"
                ));
            } else if last.is_some_and(|last| at <= last) {
                problems.push(format!(
                    "`## {heading}` is out of order or written twice: the sections go {order}"
                ));
            }
            last = Some(last.map_or(at, |last| last.max(at)));
        } else if heading.starts_with(sections.amendment.as_str()) {
            amended = true;
        } else {
            problems.push(format!(
                "`## {heading}` is not a section of a record: make it a `###` inside the \
                 section it belongs to; the sections go {order}"
            ));
        }
    }
    for missing in sections
        .order
        .iter()
        .filter(|s| !sections.optional.contains(s) && !headings.contains(&s.as_str()))
    {
        problems.push(format!("it has no `## {missing}`"));
    }
    problems
}
