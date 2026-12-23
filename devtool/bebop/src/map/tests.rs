//! The map over a small tree: a domain's summary, files, endpoints, tools and the tables its
//! code touches (as the migrations leave them: made, renamed, dropped), and a wiring folder
//! listed after the domains.

use std::fs;

use super::*;

fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

#[test]
fn the_map_reads_each_domain_from_its_files() {
    let dir = tree(&[
        (
            "engine/hub/src/widgets/mod.rs",
            "//! Widgets: what a widget is. A second sentence\n//! wraps here.\n//!\n//! # Owns\n\nmod http;\n",
        ),
        (
            "engine/hub/src/widgets/http.rs",
            "pub const WIDGETS_LIST: Endpoint = Endpoint {\n    name: \"widgets_list\",\n};\nconst Q: &str = \"SELECT id FROM widget_items WHERE x\";\n",
        ),
        (
            "engine/hub/src/widgets/mcp/mod.rs",
            "#[tool(name = \"widget_move\", description = \"\")]\nfn a() {}\n// widget_itemsx is not the table\n",
        ),
        (
            "engine/hub/src/serve/mod.rs",
            "//! The start: it wires the domains.\n",
        ),
        ("engine/hub/src/loose.rs", "//! not a domain\n"),
        (
            "engine/hub/migrations/0001_widgets.sql",
            "CREATE TABLE devagotchi.widget_old (id TEXT);\nCREATE TABLE devagotchi.widget_gone (id TEXT);\n",
        ),
        (
            "engine/hub/migrations/0002_rename.sql",
            "ALTER TABLE devagotchi.widget_old RENAME TO widget_items;\nDROP TABLE IF EXISTS devagotchi.widget_gone;\n",
        ),
    ]);
    let workspace = Workspace::load(dir.path()).unwrap();
    let page = build(&workspace).unwrap();
    assert!(
        page.contains(
            "| [`widgets`](../engine/hub/src/widgets/mod.rs) | Widgets: what a widget is. | 1 | 1 | 1 | 0 |"
        ),
        "{page}"
    );
    assert!(
        page.contains("- Files: `http.rs`, `mcp/`, `mod.rs`"),
        "{page}"
    );
    assert!(page.contains("- Endpoints: `widgets_list`"), "{page}");
    assert!(page.contains("- MCP tools: `widget_move`"), "{page}");
    assert!(page.contains("- Tables named: `widget_items`"), "{page}");
    assert!(
        !page.contains("widget_gone") && !page.contains("widget_old"),
        "{page}"
    );
    assert!(page.contains("## serve (wiring)"), "{page}");
    assert!(
        page.find("## widgets").unwrap() < page.find("## serve").unwrap(),
        "the wiring comes after the domains"
    );
    assert!(
        !page.contains("loose"),
        "a file beside the domains is not one"
    );
}

/// The rule that names the taxonomy the cards are made from, as this repository holds it.
const CARDS_RULE: &str = include_str!("../../../../.ai/rules/docs/cards-current/rule.toml");

/// `bebop map` writes every card of the taxonomy the `cards_current` rule names: each
/// category's, each sub-folder's (a new one when the folder has none) and the root's; the first
/// line of a block and every word outside it stay.
#[test]
fn the_map_writes_every_card_of_the_taxonomy_its_rule_names() {
    let begin = "<!-- bebop:generated begin: from the taxonomy; do not edit -->";
    let end = "<!-- bebop:generated end -->";
    let dir = tree(&[
        (".ai/rules/docs/cards-current/rule.toml", CARDS_RULE),
        (
            ".ai/ui/README.md",
            "# The rule's example path, outside the small taxonomy\n",
        ),
        (".ai/taxonomy.toml", crate::taxonomy::tests::SMALL),
        (
            ".ai/identity/README.md",
            &format!(
                "# Identity\n\nIn its own words.\n\n{begin}\n- stale\n{end}\n\nAfter the block.\n"
            ),
        ),
        (
            ".ai/engine/README.md",
            &format!("# Engine\n\n{begin}\n{end}\n"),
        ),
        (
            ".ai/identity/plans/sign-in.md",
            "---\nstatus: proposed\ncategory: identity\ntype: plan\nupdated: 2026-12-19\n---\n\n# Sign-in\n",
        ),
        (
            ".ai/identity/decisions/0001-one-account.md",
            "---\nstatus: accepted\ncategories: [identity, engine]\ndecides: One account.\n---\n\n# ADR 0001: one account\n",
        ),
        (
            ".ai/README.md",
            &format!("# Index\r\n\r\n{begin}\r\n- stale\r\n{end}\r\n"),
        ),
    ]);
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
}

#[test]
fn a_card_without_its_block_stops_the_map() {
    let dir = tree(&[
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
    ]);
    let broken = pages(&Workspace::load(dir.path()).unwrap()).unwrap_err();
    assert!(
        broken.0[0].starts_with(".ai/identity/README.md has no generated block"),
        "{broken:?}"
    );
}

#[test]
fn with_no_rule_that_names_a_taxonomy_the_map_writes_only_itself() {
    let dir = tree(&[
        (".ai/rules/.keep", ""),
        (".ai/identity/README.md", "# Identity\n"),
    ]);
    let pages = pages(&Workspace::load(dir.path()).unwrap()).unwrap();
    let paths: Vec<&str> = pages.iter().map(|page| page.path.as_str()).collect();
    assert_eq!(paths, [PAGE]);
}

#[test]
fn a_front_door_link_is_made_from_the_map_folder() {
    assert_eq!(
        rebased(
            "engine/hub/src/updates/mod.rs",
            "Updates ([the plan](../../../../.ai/deployment/plans/updates.md#handshake), [web](https://x.org/a))."
        ),
        "Updates ([the plan](../.ai/deployment/plans/updates.md#handshake), [web](https://x.org/a))."
    );
}
