//! The pages made from the taxonomy the rule `cards_current` names, as `bebop map` writes them:
//! every card (each category's, each sub-folder's, a new one where a folder has none, and the
//! root's), then the crate map of the page the rule names; and a card without its block stops
//! the map.

use super::{CARDS_RULE, ONE_CRATE, tree};
use crate::checks::Workspace;
use crate::map::{PAGE, pages};

/// `bebop map` writes every card of the taxonomy the `cards_current` rule names: each
/// category's, each sub-folder's (a new one when the folder has none) and the root's; the first
/// line of a block and every word outside it stay. Then the crate map.
#[test]
fn the_map_writes_every_card_of_the_taxonomy_its_rule_names() {
    let begin = "<!-- bebop:generated begin: from the taxonomy; do not edit -->";
    let end = "<!-- bebop:generated end -->";
    let identity =
        format!("# Identity\n\nIn its own words.\n\n{begin}\n- stale\n{end}\n\nAfter the block.\n");
    let engine = format!("# Engine\n\n{begin}\n{end}\n");
    let index = format!("# Index\r\n\r\n{begin}\r\n- stale\r\n{end}\r\n");
    let mut files = vec![
        (".ai/rules/docs/cards-current/rule.toml", CARDS_RULE),
        (
            ".ai/ui/README.md",
            "# The rule's example path, outside the small taxonomy\n",
        ),
        (".ai/taxonomy.toml", crate::taxonomy::tests::SMALL),
        (".ai/identity/README.md", &identity),
        (".ai/engine/README.md", &engine),
        (
            ".ai/identity/plans/sign-in.md",
            "---\nstatus: proposed\ncategory: identity\ntype: plan\nupdated: 2026-12-19\n---\n\n# Sign-in\n",
        ),
        (
            ".ai/identity/decisions/0001-one-account.md",
            "---\nstatus: accepted\ncategories: [identity, engine]\ndecides: One account.\n---\n\n# ADR 0001: one account\n",
        ),
        (".ai/README.md", &index),
    ];
    files.extend(ONE_CRATE);
    let dir = tree(&files);
    let workspace = Workspace::load(dir.path()).unwrap();
    let pages = pages(&workspace).unwrap();
    let paths: Vec<&str> = pages.iter().map(|page| page.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            PAGE,
            ".ai/identity/README.md",
            ".ai/engine/README.md",
            ".ai/identity/decisions/README.md",
            ".ai/identity/plans/README.md",
            ".ai/README.md",
            "docs/architecture.md",
        ]
    );
    let text = |path: &str| {
        pages
            .iter()
            .find(|page| page.path == path)
            .map(|page| page.text.as_str())
            .unwrap()
    };
    assert_eq!(
        text(".ai/identity/README.md"),
        format!(
            "# Identity\n\nIn its own words.\n\n{begin}\n\nHolds: Accounts.\n\n\
             Governs: [`engine/hub/src/identity`](../../engine/hub/src/identity), \
             [`engine/hub/src/login`](../../engine/hub/src/login).\n\n\
             ## Decisions\n\n\
             - [ADR 0001: one account](decisions/0001-one-account.md): accepted. One account.\n\n\
             ## Plans\n\n\
             - [Sign-in](plans/sign-in.md): plan, proposed, updated 2026-12-19\n\n{end}\n\nAfter the block.\n"
        )
    );
    assert!(
        text(".ai/engine/README.md").contains(
            "Recorded in other categories, and governing this one too:\n\n\
             - [ADR 0001: one account](../identity/decisions/0001-one-account.md): accepted. One account."
        ),
        "{}",
        text(".ai/engine/README.md")
    );
    assert!(
        text(".ai/identity/plans/README.md")
            .starts_with("# Identity: plans\n\n<!-- bebop:generated begin"),
        "a new card: {}",
        text(".ai/identity/plans/README.md")
    );
    assert!(text(".ai/README.md").contains(
        "## Every decision, by number\n\n\
         - [ADR 0001: one account](identity/decisions/0001-one-account.md): accepted. One account."
    ));
    assert!(
        text("docs/architecture.md").contains(
            "| [`engine/hub`](../engine/hub/src/lib.rs) | The hub. | by folder: \
             [Identity](../.ai/identity/README.md), [Engine](../.ai/engine/README.md) |"
        ),
        "{}",
        text("docs/architecture.md")
    );
}

#[test]
fn a_card_without_its_block_stops_the_map() {
    let mut files = vec![
        (".ai/rules/docs/cards-current/rule.toml", CARDS_RULE),
        (
            ".ai/ui/README.md",
            "# The rule's example path, outside the small taxonomy\n",
        ),
        (".ai/taxonomy.toml", crate::taxonomy::tests::SMALL),
        (".ai/identity/README.md", "# Identity, its lists by hand\n"),
        (
            ".ai/README.md",
            "# Index\n<!-- bebop:generated begin: x -->\n<!-- bebop:generated end -->\n",
        ),
    ];
    files.extend(ONE_CRATE);
    let broken = pages(&Workspace::load(tree(&files).path()).unwrap()).unwrap_err();
    assert!(
        broken.0[0].starts_with(".ai/identity/README.md has no generated block"),
        "{broken:?}"
    );
}
