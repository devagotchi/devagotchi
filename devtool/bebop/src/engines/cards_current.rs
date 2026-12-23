//! `cards_current`: every folder under the taxonomy's root has its card (`README.md`), and every
//! card's generated block, the root's included, reads as `bebop map` writes it from the
//! taxonomy and the documents (`crate::map::cards`). One finding per card in scope: that it is
//! missing, or the first line that differs.

use super::Finding;
use crate::map::cards::{self, Page};
use crate::taxonomy::Taxonomy;
use crate::tree::{Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope, taxonomy_file: &str) -> Result<Vec<Finding>, String> {
    let taxonomy = Taxonomy::read(tree, taxonomy_file)?;
    let pages = match cards::pages(tree, &taxonomy, taxonomy_file) {
        Ok(pages) => pages,
        Err(problems) => {
            return Ok(problems
                .into_iter()
                .map(|problem| Finding::new(taxonomy_file).with("problem", problem))
                .collect());
        }
    };
    Ok(pages
        .iter()
        .filter(|page| scope.contains(&page.path))
        .filter_map(stale)
        .collect())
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
            "it is missing: every folder has its card, which lists what the folder holds",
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
            "its generated block is stale: line {} reads {} where the documents make it {}",
            at + 1,
            shown(kept.get(at)),
            shown(fresh.get(at))
        ),
    );
    finding.line = Some(at + 1);
    Some(finding)
}
