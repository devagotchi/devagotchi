//! The cards (ADR 0025 point 3, and ADR 0034 point 6): the generated block of every folder's
//! `README.md` under the taxonomy's root, and of the root's own `README.md`, made from
//! `taxonomy.toml` (`crate::taxonomy`) and the documents' front matter.
//!
//! - A category's card says what the category holds and the code it governs (each path a link),
//!   then, kind by kind, what it holds: its decisions (and the decisions recorded in other
//!   categories that name it in their `categories`, or name every category), its plans, research and
//!   patterns, each a line, and the way into its archive.
//! - A sub-folder's card (and a nested folder's) lists every file in it, one line each: a
//!   decision with its status and the one sentence it decides (`decides` in its front matter), a
//!   document with front matter with its kind, status and date, any other file by its title or
//!   name, and every folder in it.
//! - The root's card lists the categories, then every decision by number.
//!
//! Only the text between a block's first line and `<!-- bebop:generated end -->` is rewritten;
//! the first line and everything outside the block stay as written. A folder with no card gets
//! one: its heading and the block.

use std::collections::BTreeMap;

use crate::engines::markdown::{self, BEGIN, END};
use crate::taxonomy::{Kind, Taxonomy};
use crate::tree::{self, Tree};

/// One generated page: its path from the root, its text now (empty when it does not exist) and
/// its text regenerated, both with `\n` line endings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Page {
    pub path: String,
    pub kept: String,
    pub fresh: String,
}

/// One decision record.
#[derive(Debug, Clone)]
struct Decision {
    /// Its path from the repository root.
    path: String,
    number: String,
    title: String,
    status: String,
    decides: String,
    /// The category whose folder holds it.
    home: String,
    /// The categories its `categories` names (every category for the taxonomy's `every`).
    governs: Vec<String>,
}

/// The first line of a block this module writes into a new card.
fn begin_line(taxonomy_file: &str) -> String {
    format!(
        "{BEGIN}: from {taxonomy_file} and the documents' front matter; do not edit by hand -->"
    )
}

/// Every decision record, by number.
fn decisions(tree: &Tree, taxonomy: &Taxonomy) -> Result<Vec<Decision>, String> {
    let mut found = Vec::new();
    for category in &taxonomy.categories {
        for kind in taxonomy.kinds.iter().filter(|k| k.numbered) {
            let folder = format!("{}/{}/{}", taxonomy.root, category.name, kind.folder);
            for path in tree.child_files(&folder) {
                let name = tree::name(path);
                if !name.ends_with(".md") || name == "README.md" {
                    continue;
                }
                let text = markdown::lf(&tree.read(path)?);
                let fields = markdown::front_matter(&text).unwrap_or_default();
                let field = |key: &str| fields.get(key).cloned().unwrap_or_default();
                let named = field("categories");
                let mut governs: Vec<String> = named
                    .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
                    .filter(|word| !word.is_empty())
                    .map(str::to_owned)
                    .collect();
                if governs.contains(&taxonomy.every) {
                    governs = taxonomy.categories.iter().map(|c| c.name.clone()).collect();
                }
                found.push(Decision {
                    path: path.to_owned(),
                    number: name.split('-').next().unwrap_or(name).to_owned(),
                    title: markdown::title(&text).unwrap_or(name).to_owned(),
                    status: field("status"),
                    decides: field("decides"),
                    home: category.name.clone(),
                    governs,
                });
            }
        }
    }
    found.sort_by(|a, b| a.number.cmp(&b.number).then(a.path.cmp(&b.path)));
    Ok(found)
}

/// A path from the folder `from` to the repository path `to`.
pub(crate) fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|p| !p.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// A decision's line, as seen from the folder `from`.
fn decision_line(from: &str, decision: &Decision) -> String {
    let decides = if decision.decides.is_empty() {
        String::new()
    } else {
        format!(" {}", decision.decides)
    };
    format!(
        "- [{}]({}): {}.{decides}",
        decision.title,
        relative(from, &decision.path),
        decision.status
    )
}

/// The line of a document (or any file) in a sub-folder of `kind`, from its own folder.
fn file_line(tree: &Tree, path: &str, kind: Option<&Kind>) -> Result<String, String> {
    let name = tree::name(path);
    if !name.ends_with(".md") {
        return Ok(format!("- [{name}]({name}): data"));
    }
    let text = markdown::lf(&tree.read(path)?);
    // A template's heading is a placeholder (`# <what this plan makes true>`), not a title: the
    // card names such a file by its name.
    let title = markdown::title(&text)
        .filter(|heading| !heading.starts_with('<'))
        .unwrap_or(name);
    let fields = markdown::front_matter(&text).unwrap_or_default();
    let field = |key: &str| fields.get(key).map_or("", String::as_str);
    Ok(match kind {
        Some(kind) if kind.numbered => format!(
            "- [{title}]({name}): {}.{}",
            field("status"),
            if field("decides").is_empty() {
                String::new()
            } else {
                format!(" {}", field("decides"))
            }
        ),
        Some(kind) if !kind.statuses.is_empty() => format!(
            "- [{title}]({name}): {}, {}, updated {}",
            field("type"),
            field("status"),
            field("updated")
        ),
        _ => format!("- [{title}]({name})"),
    })
}

/// Every file of `folder` (its card aside) and every folder in it, one line each.
fn listing(tree: &Tree, folder: &str, kind: Option<&Kind>) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for dir in tree.child_dirs(folder) {
        let name = tree::name(dir);
        let count = tree
            .files_under(dir)
            .filter(|p| tree::name(p) != "README.md")
            .count();
        let target = if tree.is_file(&Taxonomy::card(dir)) {
            format!("{name}/README.md")
        } else {
            format!("{name}/")
        };
        lines.push(format!(
            "- [{name}/]({target}): a folder of {}",
            files(count)
        ));
    }
    for path in tree.child_files(folder) {
        if tree::name(path) != "README.md" {
            lines.push(file_line(tree, path, kind)?);
        }
    }
    if lines.is_empty() {
        lines.push("- Nothing here yet.".to_owned());
    }
    Ok(lines)
}

/// A code path as a card shows it: a link when its path can be one.
fn code_link(card_folder: &str, code: &str) -> String {
    let code = code.trim_end_matches('/');
    if code.contains(['(', ')', ' ']) {
        format!("`{code}`")
    } else {
        format!("[`{code}`]({})", relative(card_folder, code))
    }
}

/// `text` with its generated block's body made `body`; a new card when `text` is empty.
fn regenerate(
    path: &str,
    text: &str,
    heading: &str,
    taxonomy_file: &str,
    body: &[String],
) -> Result<String, String> {
    let text = if text.is_empty() {
        format!("# {heading}\n\n{}\n{END}\n", begin_line(taxonomy_file))
    } else {
        text.to_owned()
    };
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

fn kept(tree: &Tree, path: &str) -> Result<String, String> {
    if tree.is_file(path) {
        Ok(markdown::lf(&tree.read(path)?))
    } else {
        Ok(String::new())
    }
}

/// A category's card.
fn category_card(
    tree: &Tree,
    taxonomy: &Taxonomy,
    taxonomy_file: &str,
    name: &str,
    decisions: &[Decision],
) -> Result<Page, String> {
    let category = taxonomy
        .category(name)
        .ok_or_else(|| format!("{name} is not a category"))?;
    let folder = format!("{}/{name}", taxonomy.root);
    let path = Taxonomy::card(&folder);
    let kept = kept(tree, &path)?;
    let mut body = vec![
        String::new(),
        format!("Holds: {}.", category.holds),
        String::new(),
    ];
    if category.code.is_empty() {
        body.push("Governs: no code of its own.".to_owned());
    } else {
        let links: Vec<String> = category
            .code
            .iter()
            .map(|code| code_link(&folder, code))
            .collect();
        body.push(format!("Governs: {}.", links.join(", ")));
    }
    for kind in &taxonomy.kinds {
        let kind_folder = format!("{folder}/{}", kind.folder);
        let present = tree.is_dir(&kind_folder);
        if kind.numbered {
            let own: Vec<&Decision> = decisions.iter().filter(|d| d.home == name).collect();
            let elsewhere: Vec<&Decision> = decisions
                .iter()
                .filter(|d| d.home != name && d.governs.iter().any(|a| a == name))
                .collect();
            body.extend([
                String::new(),
                format!("## {}", capital(&kind.title)),
                String::new(),
            ]);
            if own.is_empty() {
                body.push("- None recorded in this category yet.".to_owned());
            } else {
                body.extend(own.iter().map(|d| decision_line(&folder, d)));
            }
            if !elsewhere.is_empty() {
                body.extend([
                    String::new(),
                    "Recorded in other categories, and governing this one too:".to_owned(),
                    String::new(),
                ]);
                body.extend(elsewhere.iter().map(|d| decision_line(&folder, d)));
            }
            continue;
        }
        if !present {
            continue;
        }
        body.extend([
            String::new(),
            format!("## {}", capital(&kind.title)),
            String::new(),
        ]);
        if kind.nested {
            let count = tree
                .files_under(&kind_folder)
                .filter(|p| tree::name(p) != "README.md")
                .count();
            body.push(format!(
                "- [{}/]({}/README.md): {}. {}.",
                kind.folder,
                kind.folder,
                files(count),
                kind.holds
            ));
            continue;
        }
        for line in listing(tree, &kind_folder, Some(kind))? {
            body.push(prefixed(&line, &kind.folder));
        }
    }
    body.extend([String::new(), String::new()]);
    let fresh = regenerate(&path, &kept, &category.title, taxonomy_file, &body)?;
    Ok(Page { path, kept, fresh })
}

/// A listing line from a sub-folder, its link made from the category's folder.
fn prefixed(line: &str, sub: &str) -> String {
    match line.find("](") {
        Some(at) => format!("{}]({sub}/{}", &line[..at], &line[at + 2..]),
        None => line.to_owned(),
    }
}

/// `n` files, in words.
fn files(n: usize) -> String {
    if n == 1 {
        "1 file".to_owned()
    } else {
        format!("{n} files")
    }
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// The card of a sub-folder (or a folder nested in one).
fn folder_card(
    tree: &Tree,
    taxonomy: &Taxonomy,
    taxonomy_file: &str,
    folder: &str,
) -> Result<Page, String> {
    let place = taxonomy
        .place(folder)
        .ok_or_else(|| format!("{folder} is not in a category"))?;
    let category = taxonomy
        .category(place.category)
        .ok_or_else(|| format!("{} is not a category", place.category))?;
    let kind = place.kind.and_then(|k| taxonomy.kind(k));
    let path = Taxonomy::card(folder);
    let kept = kept(tree, &path)?;
    let mut heading = category.title.clone();
    if let Some(kind) = kind {
        heading.push_str(&format!(": {}", kind.title));
    }
    if !place.rest.is_empty() {
        heading.push_str(&format!(": {}", place.rest));
    }
    let holds = match kind {
        Some(kind) if place.rest.is_empty() => format!("Holds: {}.", kind.holds),
        _ => "Holds: a group of documents kept together.".to_owned(),
    };
    let mut body = vec![
        String::new(),
        format!(
            "Up: [{}](../README.md). {holds}",
            if place.rest.is_empty() {
                category.title.clone()
            } else {
                format!(
                    "{}: {}",
                    category.title,
                    kind.map_or("", |k| k.title.as_str())
                )
            }
        ),
        String::new(),
    ];
    body.extend(listing(tree, folder, kind)?);
    body.extend([String::new(), String::new()]);
    let fresh = regenerate(&path, &kept, &heading, taxonomy_file, &body)?;
    Ok(Page { path, kept, fresh })
}

/// The root's card: the categories, then every decision by number.
fn index(
    tree: &Tree,
    taxonomy: &Taxonomy,
    taxonomy_file: &str,
    decisions: &[Decision],
) -> Result<Page, String> {
    let path = Taxonomy::card(&taxonomy.root);
    let kept = kept(tree, &path)?;
    let mut body = vec![String::new(), "## The categories".to_owned(), String::new()];
    for category in &taxonomy.categories {
        let folder = format!("{}/{}", taxonomy.root, category.name);
        let mut counts: BTreeMap<usize, String> = BTreeMap::new();
        for (at, kind) in taxonomy.kinds.iter().enumerate() {
            // A folder kept as it is (the domain template) counts once, as its card lists it.
            let mut whole = std::collections::BTreeSet::new();
            let n = tree
                .files_under(&format!("{folder}/{}", kind.folder))
                .filter(|p| tree::name(p) != "README.md")
                .filter(|p| {
                    let kept = taxonomy.verbatim.iter().chain(&taxonomy.template);
                    match kept.into_iter().find(|v| p.starts_with(&format!("{v}/"))) {
                        Some(v) => whole.insert(v.clone()),
                        None => true,
                    }
                })
                .count();
            if n > 0 {
                counts.insert(at, format!("{}: {n}", kind.folder));
            }
        }
        let counts: Vec<String> = counts.into_values().collect();
        body.push(format!(
            "- [{}]({}/README.md): {}.{}",
            category.title,
            category.name,
            category.holds,
            if counts.is_empty() {
                String::new()
            } else {
                format!(" ({})", counts.join(", "))
            }
        ));
    }
    body.extend([
        String::new(),
        "## Every decision, by number".to_owned(),
        String::new(),
    ]);
    if decisions.is_empty() {
        body.push("- None recorded yet.".to_owned());
    }
    body.extend(decisions.iter().map(|d| decision_line(&taxonomy.root, d)));
    body.extend([String::new(), String::new()]);
    let fresh = regenerate(&path, &kept, "The documents", taxonomy_file, &body)?;
    Ok(Page { path, kept, fresh })
}

/// Every card under the taxonomy's root, then the root's own.
pub(crate) fn pages(
    tree: &Tree,
    taxonomy: &Taxonomy,
    taxonomy_file: &str,
) -> Result<Vec<Page>, Vec<String>> {
    let decisions = decisions(tree, taxonomy).map_err(|e| vec![e])?;
    let mut pages = Vec::new();
    let mut problems = Vec::new();
    let mut keep = |made: Result<Page, String>| match made {
        Ok(page) => pages.push(page),
        Err(problem) => problems.push(problem),
    };
    for category in &taxonomy.categories {
        keep(category_card(
            tree,
            taxonomy,
            taxonomy_file,
            &category.name,
            &decisions,
        ));
    }
    let inside = format!("{}/", taxonomy.root);
    for dir in tree.dirs().filter(|dir| dir.starts_with(&inside)) {
        if taxonomy.is_own_shape(dir) || taxonomy.is_verbatim(dir) {
            continue;
        }
        let Some(place) = taxonomy.place(dir) else {
            continue;
        };
        if place.kind.and_then(|k| taxonomy.kind(k)).is_some() {
            keep(folder_card(tree, taxonomy, taxonomy_file, dir));
        }
    }
    keep(index(tree, taxonomy, taxonomy_file, &decisions));
    if problems.is_empty() {
        Ok(pages)
    } else {
        Err(problems)
    }
}
