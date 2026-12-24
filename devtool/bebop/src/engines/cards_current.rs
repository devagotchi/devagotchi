//! `cards_current`: every page made from the taxonomy reads as `bebop map` writes it
//! (`crate::map::from_taxonomy`): every folder under the taxonomy's root has its card, and every
//! card's generated block, the root's included, is current; every skill the taxonomy's
//! `[skills]` names is there, the same in each skills folder, and current, so a category without
//! its skill is found; and, when the rule names the crate map's page (`[check.crates]`), its
//! block is current. A file in a skills folder that no skill is (written by hand, or left by a
//! skill whose source is gone) is found too. One finding per page in scope: that it is missing,
//! the first line that differs, or that nothing writes it.

use super::Finding;
use crate::map::{self, page::Page, skills};
use crate::rules::CrateMap;
use crate::taxonomy::Taxonomy;
use crate::tree::{Scope, Tree};

pub fn run(
    tree: &Tree,
    scope: &Scope,
    taxonomy_file: &str,
    crates: Option<&CrateMap>,
) -> Result<Vec<Finding>, String> {
    let taxonomy = Taxonomy::read(tree, taxonomy_file)?;
    let pages = match map::from_taxonomy(tree, taxonomy_file, crates) {
        Ok(pages) => pages,
        Err(problems) => {
            return Ok(problems
                .into_iter()
                .map(|problem| Finding::new(taxonomy_file).with("problem", problem))
                .collect());
        }
    };
    let mut found: Vec<Finding> = pages
        .iter()
        .filter(|page| scope.contains(&page.path))
        .filter_map(stale)
        .collect();
    found.extend(
        skills::strays(tree, &taxonomy, &pages)
            .into_iter()
            .filter(|path| scope.contains(path))
            .map(|path| {
                Finding::new(&path).with(
                    "problem",
                    format!(
                        "no skill of `{taxonomy_file}` is this file: a skill is written from a \
                         category or from a document its `[[skills.documents]]` names; remove the \
                         file, or name its source there"
                    ),
                )
            }),
    );
    Ok(found)
}

/// A finding when the page is missing or its block is not what `bebop map` writes, naming the
/// first line that differs.
fn stale(page: &Page) -> Option<Finding> {
    if page.kept == page.fresh {
        return None;
    }
    if page.kept.is_empty() {
        return Some(Finding::new(&page.path).with(
            "problem",
            "it is missing: every folder has its card and every category its skill, which \
             `bebop map` writes",
        ));
    }
    let kept: Vec<&str> = page.kept.lines().collect();
    let fresh: Vec<&str> = page.fresh.lines().collect();
    let at = (0..kept.len().max(fresh.len()))
        .find(|at| kept.get(*at) != fresh.get(*at))
        .unwrap_or(0);
    let shown = |line: Option<&&str>| line.map_or("(nothing)".to_owned(), |l| format!("`{l}`"));
    let mut finding = Finding::new(&page.path).with(
        "problem",
        format!(
            "it is stale: line {} reads {} where the documents make it {}",
            at + 1,
            shown(kept.get(at)),
            shown(fresh.get(at))
        ),
    );
    finding.line = Some(at + 1);
    Some(finding)
}
