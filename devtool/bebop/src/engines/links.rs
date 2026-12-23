//! The engines that follow a document's links and mentions (`crate::engines::markdown` reads
//! links: every `](target)` outside code, less absolute URLs, anchors, `/…` paths and `<…>` or
//! `{…}` templates, its `#fragment` dropped, resolved from the document's folder).
//!
//! - `links_resolve`: every such link in scope leads to a file or folder in the tree
//!   (`docs.links-resolve`). One finding per document, naming every link that leads nowhere.
//! - `no_links_into`: no document in scope links into a folder the glob `folder` matches,
//!   except in its generated blocks (`docs.live-not-on-archive` keeps live documents off every
//!   category's `archive/`; a card's generated line is the way in). One finding per document,
//!   naming every such link.
//! - `mentions_resolve`: every path a file in scope writes out that starts with one of the
//!   prefixes (`.ai/`, `docs/`: a path from the repository root, in a comment, a code span or a
//!   string) names a file or folder in the tree (`docs.mentions-resolve`), so a document that
//!   moves takes its mentions with it. A mention starts where nothing of a longer name is before
//!   it (a space, a quote, a bracket, a backtick, `=`, `:`, `,`, or the `../` of a relative
//!   path), runs over `A-Za-z0-9_.-/`, and loses a trailing `.`, `,` or `:`; one that stops at
//!   a template (`<…>`, `{…}`, `*`) is the folder before it. One finding per file, naming every
//!   mention that leads nowhere.

use super::{Finding, markdown};
use crate::tree::{Scope, Tree};

/// `links_resolve`.
pub fn resolve(tree: &Tree, scope: &Scope) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let text = markdown::lf(&tree.read(path)?);
        let links = markdown::local_links(path, &text);
        let broken: Vec<&markdown::Link> = links
            .iter()
            .filter(|(_, to)| {
                !to.as_deref()
                    .is_some_and(|to| to.is_empty() || tree.is_file(to) || tree.is_dir(to))
            })
            .map(|(link, _)| link)
            .collect();
        if let Some(first) = broken.first() {
            let mut finding = Finding::new(path)
                .with("links", markdown::listed(&broken))
                .with("line", first.line.to_string());
            finding.line = Some(first.line);
            found.push(finding);
        }
    }
    Ok(found)
}

/// `no_links_into`.
pub fn into(tree: &Tree, scope: &Scope, folder: &str) -> Result<Vec<Finding>, String> {
    let folders = crate::tree::glob(folder)?.compile_matcher();
    let below = crate::tree::glob(&format!("{folder}/**"))?.compile_matcher();
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let text = markdown::lf(&tree.read(path)?);
        let links = markdown::local_links(path, &text);
        let leaning: Vec<&markdown::Link> = links
            .iter()
            .filter(|(link, to)| {
                !link.generated
                    && to
                        .as_deref()
                        .is_some_and(|to| folders.is_match(to) || below.is_match(to))
            })
            .map(|(link, _)| link)
            .collect();
        if let Some(first) = leaning.first() {
            let mut finding = Finding::new(path)
                .with("links", markdown::listed(&leaning))
                .with("line", first.line.to_string())
                .with("folder", folder);
            finding.line = Some(first.line);
            found.push(finding);
        }
    }
    Ok(found)
}

/// Whether a mention may start at `at` of `text`: nothing of a longer name before it.
fn starts_mention(text: &str, at: usize) -> bool {
    let before = &text[..at];
    match before.chars().next_back() {
        None => true,
        Some('/') => before.ends_with("../"),
        Some(c) => matches!(
            c,
            ' ' | '\t' | '\n' | '`' | '"' | '\'' | '(' | '[' | '<' | '=' | ':' | ',' | '>'
        ),
    }
}

/// The path a mention at `at` names: its characters, less a trailing `.`, `,` or `:`; `None`
/// when it is only the prefix.
fn mention(text: &str, at: usize) -> &str {
    let rest = &text[at..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '/')))
        .unwrap_or(rest.len());
    rest[..end].trim_end_matches(['.', ',', ':'])
}

/// `mentions_resolve`.
pub fn mentions(tree: &Tree, scope: &Scope, prefixes: &[String]) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let bytes = tree.read(path)?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        let mut missing: Vec<(String, usize)> = Vec::new();
        for prefix in prefixes {
            for (at, _) in text.match_indices(prefix.as_str()) {
                if !starts_mention(text, at) {
                    continue;
                }
                let named = mention(text, at).trim_end_matches('/');
                if named.len() < prefix.trim_end_matches('/').len() {
                    continue;
                }
                if tree.is_file(named)
                    || tree.is_dir(named)
                    || named == prefix.trim_end_matches('/')
                {
                    continue;
                }
                let line = text[..at].matches('\n').count() + 1;
                if !missing.iter().any(|(m, _)| m == named) {
                    missing.push((named.to_owned(), line));
                }
            }
        }
        missing.sort_by_key(|(_, line)| *line);
        if let Some(&(_, first)) = missing.first() {
            let listed = missing
                .iter()
                .map(|(m, line)| format!("`{m}` (line {line})"))
                .collect::<Vec<_>>()
                .join(", ");
            let mut finding = Finding::new(path)
                .with("mentions", listed)
                .with("line", first.to_string());
            finding.line = Some(first);
            found.push(finding);
        }
    }
    Ok(found)
}
