//! The map of the hub over a small tree: a domain's summary, files, endpoints, tools and the
//! tables its code touches (as the migrations leave them: made, renamed, dropped), and a wiring
//! folder listed after the domains.

use super::tree;
use crate::checks::Workspace;
use crate::map::{PAGE, build, pages, rebased};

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
