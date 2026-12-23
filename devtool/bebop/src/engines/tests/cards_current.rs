//! `cards_current` and the cards it holds (`crate::map::cards`): every folder under the
//! taxonomy's root has its card, a category's lists its code, its decisions (its own, and those
//! of other categories that name it), its plans and the way into its archive; a sub-folder's
//! lists every file; the root's lists the categories and every decision by number; a missing or
//! stale card is found.

use std::fs;

use super::*;
use crate::map::cards;
use crate::taxonomy::Taxonomy;
use crate::taxonomy::tests::SMALL;

const BEGIN: &str = "<!-- bebop:generated begin: from .ai/taxonomy.toml; do not edit -->";
const END: &str = "<!-- bebop:generated end -->";

fn check() -> Check {
    Check::CardsCurrent {
        taxonomy: ".ai/taxonomy.toml".to_owned(),
    }
}

fn files() -> Vec<(&'static str, String)> {
    let card = |title: &str| format!("# {title}\n\nIn its own words.\n\n{BEGIN}\n{END}\n");
    vec![
        (".ai/taxonomy.toml", SMALL.to_owned()),
        (".ai/README.md", card("The documents")),
        (".ai/identity/README.md", card("Identity")),
        (".ai/engine/README.md", card("Engine")),
        (
            ".ai/identity/plans/sign-in.md",
            "---\nstatus: active\ncategory: identity\ntype: plan\nupdated: 2026-12-20\n---\n\n# Sign-in\n"
                .to_owned(),
        ),
        (
            ".ai/identity/decisions/0002-one-account.md",
            "---\nstatus: accepted\ncategories: [identity]\ndecides: A person has one account.\n---\n\n# ADR 0002: one account\n"
                .to_owned(),
        ),
        (
            ".ai/engine/decisions/0001-one-store.md",
            "---\nstatus: proposed\ncategories: [every]\ndecides: Data goes through one store.\n---\n\n# ADR 0001: one store\n"
                .to_owned(),
        ),
        ("engine/hub/src/identity/mod.rs", "//! Identity.\n".to_owned()),
    ]
}

/// The tree of `files`, with every card `bebop map` writes written.
fn generated() -> tempfile::TempDir {
    let owned = files();
    let borrowed: Vec<(&str, &str)> = owned.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (dir, tree) = tree(&borrowed);
    let taxonomy = Taxonomy::read(&tree, ".ai/taxonomy.toml").unwrap();
    for page in cards::pages(&tree, &taxonomy, ".ai/taxonomy.toml").unwrap() {
        let path = dir.path().join(&page.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, page.fresh).unwrap();
    }
    dir
}

fn found_in(dir: &tempfile::TempDir) -> Vec<Finding> {
    let tree = Tree::walk(dir.path(), true).unwrap();
    match run(&check(), &tree, &scope(&[".ai/**"], &[])).unwrap() {
        Outcome::Found(found) => found,
        Outcome::Measured(_) => panic!("cards_current finds"),
    }
}

#[test]
fn the_cards_name_the_code_the_decisions_and_every_file() {
    let dir = generated();
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
    let identity = read(".ai/identity/README.md");
    assert!(
        identity.starts_with("# Identity\n\nIn its own words.\n\n"),
        "{identity}"
    );
    assert!(
        identity.contains(
            "Governs: [`engine/hub/src/identity`](../../engine/hub/src/identity), \
             [`engine/hub/src/login`](../../engine/hub/src/login)."
        ),
        "{identity}"
    );
    assert!(identity.contains(
        "- [ADR 0002: one account](decisions/0002-one-account.md): accepted. A person has one account."
    ));
    assert!(identity.contains("Recorded in other categories, and governing this one too:"));
    assert!(identity.contains(
        "- [ADR 0001: one store](../engine/decisions/0001-one-store.md): proposed. Data goes through one store."
    ));
    assert!(identity.contains("- [Sign-in](plans/sign-in.md): plan, active, updated 2026-12-20"));
    let plans = read(".ai/identity/plans/README.md");
    assert!(plans.starts_with("# Identity: plans\n"), "{plans}");
    assert!(
        plans.contains("Up: [Identity](../README.md). Holds: Plans."),
        "{plans}"
    );
    let index = read(".ai/README.md");
    assert!(index.contains("- [Identity](identity/README.md): Accounts. (decisions: 1, plans: 1)"));
    let one = index.find("ADR 0001: one store").unwrap();
    let two = index.find("ADR 0002: one account").unwrap();
    assert!(one < two, "every decision by number: {index}");
    assert!(found_in(&dir).is_empty(), "{:?}", found_in(&dir));
}

#[test]
fn a_missing_card_and_a_stale_block_are_found() {
    let dir = generated();
    fs::remove_file(dir.path().join(".ai/identity/plans/README.md")).unwrap();
    let card = dir.path().join(".ai/engine/README.md");
    let stale = fs::read_to_string(&card)
        .unwrap()
        .replace("proposed.", "accepted.");
    fs::write(&card, stale).unwrap();
    let found = found_in(&dir);
    let files: Vec<&str> = found.iter().map(|f| f.file.as_str()).collect();
    assert_eq!(
        files,
        [".ai/engine/README.md", ".ai/identity/plans/README.md"]
    );
    assert!(
        found[0]
            .var("problem")
            .unwrap()
            .starts_with("its generated block is stale: line")
    );
    assert!(
        found[1]
            .var("problem")
            .unwrap()
            .starts_with("it is missing")
    );
}
