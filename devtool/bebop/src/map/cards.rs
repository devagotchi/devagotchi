//! The area cards (ADR 0009, point 3): the generated block of each `.ai/areas/<area>/README.md`
//! and the areas block of `.ai/README.md`, made from the documents' front matter. A card lists
//! its area's live documents (`- [<title>](<file>): <kind>, <status>, updated <updated>`, by
//! file name), the decisions that name the area in their `areas` (`- [<title>](../../decisions/
//! <file>): <status>`, or a line saying there are none) and, when `.ai/archive/<area>/` exists,
//! the way into it. The index lists each area with its card's first heading. Only the text
//! between a block's first line and `<!-- bebop:generated end -->` is rewritten; the first
//! line, which says where the lists come from, stays as written.

use std::collections::BTreeMap;

use crate::engines::markdown::{self, BEGIN, END};
use crate::tree::{self, Tree};

/// The areas' folders.
pub(crate) const AREAS: &str = ".ai/areas";
/// Where an area's done, superseded and stale documents are.
const ARCHIVE: &str = ".ai/archive";
/// The decision records.
const DECISIONS: &str = ".ai/decisions";
/// The page that lists the areas.
pub(crate) const INDEX: &str = ".ai/README.md";

/// One generated page: its path from the root, its text now and its text regenerated, both
/// with `\n` line endings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Page {
    pub path: String,
    pub kept: String,
    pub fresh: String,
}

/// Each area's lines for its decisions, from every decision's `areas`.
pub(crate) type Decisions = BTreeMap<String, Vec<String>>;

/// The decisions, by the areas they name.
pub(crate) fn decisions(tree: &Tree) -> Result<Decisions, String> {
    let mut by_area = Decisions::new();
    for path in tree.child_files(DECISIONS) {
        if !path.ends_with(".md") || tree::name(path).starts_with('.') {
            continue;
        }
        let text = markdown::lf(&tree.read(path)?);
        let fields = markdown::front_matter(&text).unwrap_or_default();
        let name = tree::name(path);
        let title = markdown::title(&text).unwrap_or(name);
        let status = fields.get("status").map_or("", String::as_str);
        let areas = fields.get("areas").map_or("", String::as_str);
        let names = areas
            .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
            .filter(|word| !word.is_empty());
        for area in names {
            by_area
                .entry(area.to_owned())
                .or_default()
                .push(format!("- [{title}](../../decisions/{name}): {status}"));
        }
    }
    Ok(by_area)
}

/// `text` with its generated block's body made `body`, joined by line breaks.
fn regenerate(path: &str, text: &str, body: &[String]) -> Result<String, String> {
    let begin = text.find(BEGIN).ok_or_else(|| {
        format!("{path} has no generated block: add a line `{BEGIN}: … -->` and a line `{END}`")
    })?;
    let head = text[begin..]
        .find('\n')
        .map(|at| begin + at + 1)
        .ok_or_else(|| format!("{path}: the generated block's first line has no end"))?;
    let end = text[head..]
        .find(END)
        .map(|at| head + at)
        .ok_or_else(|| format!("{path}: the generated block has no line `{END}`: add it"))?;
    Ok(format!(
        "{}{}{}",
        &text[..head],
        body.join("\n"),
        &text[end..]
    ))
}

/// The card of `area`, its block regenerated.
pub(crate) fn card(tree: &Tree, area: &str, decisions: &Decisions) -> Result<Page, String> {
    let folder = format!("{AREAS}/{area}");
    let path = format!("{folder}/README.md");
    if !tree.is_file(&path) {
        return Err(format!(
            "{path} is missing: every area has its card, made from the plan template's card \
             (what it governs, then the generated block)"
        ));
    }
    let kept = markdown::lf(&tree.read(&path)?);
    let mut body = vec![String::new(), "## Live".to_owned(), String::new()];
    for doc in tree.child_files(&folder) {
        let name = tree::name(doc);
        if !name.ends_with(".md") || name == "README.md" || name.starts_with('.') {
            continue;
        }
        let text = markdown::lf(&tree.read(doc)?);
        let fields = markdown::front_matter(&text).unwrap_or_default();
        let field = |key: &str| fields.get(key).map_or("", String::as_str);
        body.push(format!(
            "- [{}]({name}): {}, {}, updated {}",
            markdown::title(&text).unwrap_or(name),
            field("kind"),
            field("status"),
            field("updated")
        ));
    }
    body.extend([String::new(), "## Decisions".to_owned(), String::new()]);
    match decisions.get(area) {
        Some(lines) => body.extend(lines.iter().cloned()),
        None => body.push("- None recorded for this area yet.".to_owned()),
    }
    if tree.is_dir(&format!("{ARCHIVE}/{area}")) {
        body.extend([
            String::new(),
            "## Archive".to_owned(),
            String::new(),
            format!(
                "Done, superseded and stale documents: [archive/{area}](../../archive/{area}/). \
                 Read one only when a live document points there."
            ),
        ]);
    }
    body.extend([String::new(), String::new()]);
    let fresh = regenerate(&path, &kept, &body)?;
    Ok(Page { path, kept, fresh })
}

/// `.ai/README.md`, its areas block regenerated.
pub(crate) fn index(tree: &Tree) -> Result<Page, String> {
    let kept = markdown::lf(&tree.read(INDEX)?);
    let mut body = vec![String::new()];
    for folder in tree.child_dirs(AREAS) {
        let area = tree::name(folder);
        let card = format!("{folder}/README.md");
        let text = if tree.is_file(&card) {
            markdown::lf(&tree.read(&card)?)
        } else {
            String::new()
        };
        body.push(format!(
            "- [`{area}`](areas/{area}/README.md): {}",
            markdown::title(&text).unwrap_or("README.md")
        ));
    }
    body.extend([String::new(), String::new()]);
    let fresh = regenerate(INDEX, &kept, &body)?;
    Ok(Page {
        path: INDEX.to_owned(),
        kept,
        fresh,
    })
}

/// Every card, then the index (when the tree has one).
pub(crate) fn pages(tree: &Tree) -> Result<Vec<Page>, Vec<String>> {
    let decisions = decisions(tree).map_err(|e| vec![e])?;
    let mut pages = Vec::new();
    let mut problems = Vec::new();
    for folder in tree.child_dirs(AREAS) {
        match card(tree, tree::name(folder), &decisions) {
            Ok(page) => pages.push(page),
            Err(problem) => problems.push(problem),
        }
    }
    if tree.is_file(INDEX) {
        match index(tree) {
            Ok(page) => pages.push(page),
            Err(problem) => problems.push(problem),
        }
    }
    if problems.is_empty() {
        Ok(pages)
    } else {
        Err(problems)
    }
}
