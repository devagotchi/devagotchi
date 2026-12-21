//! `front_matter`: every document in scope starts with front matter (`---` … `---`) that says
//! what it is (ADR 0009, point 4). A document sits in one of the rule's roots, in the folder of
//! its area: `docs.front-matter` holds `.ai/areas/<area>/` to `proposed` and `active` and
//! `.ai/archive/<area>/` to `done`, `superseded` and `stale`. The front matter holds `status`
//! (one of its root's), `area` (the folder it sits in), `kind` (one of the rule's) and
//! `updated` (`YYYY-MM-DD`); a `superseded-by` names a path in the tree, from its root. One
//! finding per document, naming every problem with its fix.

use super::{Finding, markdown};
use crate::rules::DocRoot;
use crate::tree::{Scope, Tree};

pub fn run(
    tree: &Tree,
    scope: &Scope,
    roots: &[DocRoot],
    kinds: &[String],
) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let Some(root) = roots
            .iter()
            .find(|root| path.starts_with(&format!("{}/", root.folder)))
        else {
            continue;
        };
        let inside = &path[root.folder.len() + 1..];
        let area = inside.split_once('/').map(|(area, _)| area);
        let text = markdown::lf(&tree.read(path)?);
        let problems = match area {
            Some(area) => problems(tree, &text, roots, root, area, kinds),
            None => vec![format!(
                "it sits directly in `{}`: move it into the folder of its area, `{}/<area>/`",
                root.folder, root.folder
            )],
        };
        if !problems.is_empty() {
            found.push(
                Finding::new(path)
                    .with("problem", problems.join("; "))
                    .with("area", area.unwrap_or("<area>"))
                    .with("statuses", root.statuses.join(", "))
                    .with("kinds", kinds.join(", ")),
            );
        }
    }
    Ok(found)
}

fn problems(
    tree: &Tree,
    text: &str,
    roots: &[DocRoot],
    root: &DocRoot,
    area: &str,
    kinds: &[String],
) -> Vec<String> {
    let Some(fields) = markdown::front_matter(text) else {
        return vec![format!(
            "it has no front matter: start it with a line `---`, then `status: <{}>`, \
             `area: {area}`, `kind: <{}>`, `updated: <YYYY-MM-DD>`, and a line `---`",
            root.statuses.join(" | "),
            kinds.join(" | ")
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
    let status = need("status", format!("<{}>", root.statuses.join(" | ")));
    let named = need("area", area.to_owned());
    let kind = need("kind", format!("<{}>", kinds.join(" | ")));
    let updated = need("updated", "<YYYY-MM-DD>".to_owned());
    if let Some(status) = status
        && !root.statuses.iter().any(|s| s == status)
    {
        let home = roots
            .iter()
            .find(|other| other.statuses.iter().any(|s| s == status));
        problems.push(match home {
            Some(home) => format!(
                "`status: {status}` is not a status in `{}` ({}): a document that is {status} \
                 belongs in `{}/{area}/` (`git mv` it there), or set the status it has",
                root.folder,
                root.statuses.join(", "),
                home.folder
            ),
            None => format!(
                "`status: {status}` is not a status in `{}`: set one of {}",
                root.folder,
                root.statuses.join(", ")
            ),
        });
    }
    if let Some(named) = named
        && named != area
    {
        problems.push(format!(
            "`area: {named}` is not the folder it sits in: write `area: {area}`, or move it to \
             `{}/{named}/`",
            root.folder
        ));
    }
    if let Some(kind) = kind
        && !kinds.iter().any(|k| k == kind)
    {
        problems.push(format!(
            "`kind: {kind}` is not a kind: set the one of {} that says what it is",
            kinds.join(", ")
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
