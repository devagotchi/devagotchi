//! `front_matter`: every document in a sub-folder whose kind has statuses (plans, research and
//! the archive, as the repository's `taxonomy.toml` names them; ADR 0009 point 4, ADR 0034,
//! proposed 2026-12-23) starts with front matter (`---` … `---`) that says what it is: `status`
//! (one of its sub-folder's), `category` (the category it sits in), `type` (one of its sub-folder's)
//! and `updated` (`YYYY-MM-DD`); a `superseded-by` names a path in the tree, from its root.
//! Cards (`README.md`), files that are not Markdown and verbatim folders are left alone. One
//! finding per document, naming every problem with its fix.

use super::{Finding, markdown};
use crate::taxonomy::{Kind, Taxonomy};
use crate::tree::{self, Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope, file: &str) -> Result<Vec<Finding>, String> {
    let taxonomy = Taxonomy::read(tree, file)?;
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        if !path.ends_with(".md") || tree::name(path) == "README.md" || taxonomy.is_verbatim(path) {
            continue;
        }
        let Some(place) = taxonomy.place(path) else {
            continue;
        };
        let Some(kind) = place.kind.and_then(|k| taxonomy.kind(k)) else {
            continue;
        };
        if kind.statuses.is_empty() || kind.numbered || place.rest.is_empty() {
            continue;
        }
        let text = markdown::lf(&tree.read(path)?);
        let problems = problems(tree, &taxonomy, &text, kind, place.category);
        if !problems.is_empty() {
            found.push(
                Finding::new(path)
                    .with("problem", problems.join("; "))
                    .with("category", place.category)
                    .with("statuses", kind.statuses.join(", "))
                    .with("types", kind.types.join(", ")),
            );
        }
    }
    Ok(found)
}

fn problems(
    tree: &Tree,
    taxonomy: &Taxonomy,
    text: &str,
    kind: &Kind,
    category: &str,
) -> Vec<String> {
    let Some(fields) = markdown::front_matter(text) else {
        return vec![format!(
            "it has no front matter: start it with a line `---`, then `status: <{}>`, \
             `category: {category}`, `type: <{}>`, `updated: <YYYY-MM-DD>`, and a line `---`",
            kind.statuses.join(" | "),
            kind.types.join(" | ")
        )];
    };
    let mut problems = Vec::new();
    let mut need = |key: &str, hint: String| {
        let value = fields.get(key).map(String::as_str).unwrap_or("");
        if value.is_empty() {
            problems.push(format!("`{key}` is missing: add `{key}: {hint}`"));
            None
        } else {
            Some(value)
        }
    };
    let status = need("status", format!("<{}>", kind.statuses.join(" | ")));
    let named = need("category", category.to_owned());
    let said = need("type", format!("<{}>", kind.types.join(" | ")));
    let updated = need("updated", "<YYYY-MM-DD>".to_owned());
    if let Some(status) = status
        && !kind.statuses.iter().any(|s| s == status)
    {
        let home = taxonomy
            .kinds
            .iter()
            .find(|other| !other.numbered && other.statuses.iter().any(|s| s == status));
        problems.push(match home {
            Some(home) => format!(
                "`status: {status}` is not a status in `{}/` ({}): a document that is {status} \
                 belongs in `{}/{category}/{}/` (`git mv` it there), or set the status it has",
                kind.folder,
                kind.statuses.join(", "),
                taxonomy.root,
                home.folder
            ),
            None => format!(
                "`status: {status}` is not a status in `{}/`: set one of {}",
                kind.folder,
                kind.statuses.join(", ")
            ),
        });
    }
    if let Some(named) = named
        && named != category
    {
        problems.push(format!(
            "`category: {named}` is not the category it sits in: write `category: {category}`, or move it \
             to `{}/{named}/{}/`",
            taxonomy.root, kind.folder
        ));
    }
    if let Some(said) = said
        && !kind.types.iter().any(|k| k == said)
    {
        problems.push(format!(
            "`type: {said}` is not a type `{}/` holds: set the one of {} that says what it is, \
             or move it to the sub-folder that holds its type",
            kind.folder,
            kind.types.join(", ")
        ));
    }
    if let Some(updated) = updated
        && !markdown::is_date(updated)
    {
        problems.push(format!(
            "`updated: {updated}` is not a date as YYYY-MM-DD: write the day it last changed"
        ));
    }
    if let Some(by) = fields.get("superseded-by") {
        let by = crate::tree::normalize(by);
        if !tree.is_file(&by) && !tree.is_dir(&by) {
            problems.push(format!(
                "`superseded-by: {by}` names nothing in the tree: name the document that \
                 replaces it, as a path from the repository root"
            ));
        }
    }
    problems
}
