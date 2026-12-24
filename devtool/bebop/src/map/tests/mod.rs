//! The map's tests, a file per subject, over small trees written to a temporary folder: the
//! hub's map, the cards, the skills, the crate map and the links of a copied text.

mod cards;
mod crates;
mod hub;
mod page;
mod skills;

use std::fs;

use crate::tree::Tree;

/// The rule that names the taxonomy the cards are made from, as this repository holds it.
const CARDS_RULE: &str = include_str!("../../../../../.ai/rules/docs/cards-current/rule.toml");

/// A temporary folder holding `files`, each with its text.
fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

/// `files` in a temporary folder, walked.
fn walked(files: &[(&str, &str)]) -> (tempfile::TempDir, Tree) {
    let dir = tree(files);
    let walked = Tree::walk(dir.path(), true).unwrap();
    (dir, walked)
}

/// A workspace of one crate, and the page whose block maps it, as the rule names them.
const ONE_CRATE: [(&str, &str); 3] = [
    ("Cargo.toml", "[workspace]\nmembers = [\"engine/hub\"]\n"),
    ("engine/hub/src/lib.rs", "//! The hub. It routes.\n"),
    (
        "docs/architecture.md",
        "# Architecture\n\n| Layer |\n|---|\n| `engine/` |\n\n## The crates\n\n\
         <!-- bebop:generated begin: from the manifest -->\n<!-- bebop:generated end -->\n",
    ),
];
