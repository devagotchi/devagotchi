//! `area_cards_current`: every area folder in scope has its card (`README.md`) with a generated
//! block, and every card's block and the index's areas block (`.ai/README.md`, when in scope)
//! read as `bebop map` writes them (`crate::map::cards`). One finding per card or index: what is
//! missing, or the first line that differs.

use super::Finding;
use crate::map::cards::{self, Page};
use crate::tree::{self, Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope) -> Result<Vec<Finding>, String> {
    let decisions = cards::decisions(tree)?;
    let mut found = Vec::new();
    for folder in tree
        .dirs()
        .filter(|dir| scope.contains(dir) && tree::parent(dir) == cards::AREAS)
    {
        let card = format!("{folder}/README.md");
        match cards::card(tree, tree::name(folder), &decisions) {
            Ok(page) => found.extend(stale(&page)),
            Err(problem) => found.push(Finding::new(&card).with("problem", problem)),
        }
    }
    if scope.contains(cards::INDEX) && tree.is_file(cards::INDEX) {
        match cards::index(tree) {
            Ok(page) => found.extend(stale(&page)),
            Err(problem) => found.push(Finding::new(cards::INDEX).with("problem", problem)),
        }
    }
    Ok(found)
}

/// A finding when the page's block is not what `bebop map` writes, naming the first line that
/// differs.
fn stale(page: &Page) -> Option<Finding> {
    if page.kept == page.fresh {
        return None;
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
