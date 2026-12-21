//! The engines that follow a document's links (`crate::engines::markdown` reads them: every
//! `](target)` outside code, less absolute URLs, anchors, `/…` paths and `<…>` or `{…}`
//! templates, its `#fragment` dropped, resolved from the document's folder).
//!
//! - `links_resolve`: every such link in scope leads to a file or folder in the tree
//!   (`docs.links-resolve`). One finding per document, naming every link that leads nowhere.
//! - `no_links_into`: no document in scope links into `folder`, except in its generated
//!   blocks (`docs.live-not-on-archive` keeps live plans off `.ai/archive/`; a card's
//!   generated Archive line is the way in). One finding per document, naming every such link.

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
    let inside = format!("{folder}/");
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
                        .is_some_and(|to| to == folder || to.starts_with(&inside))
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
