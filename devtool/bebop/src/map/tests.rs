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

/// The cards' generated blocks, as the reference generator wrote them on 2026-12-21: live
/// documents by file name with their kind, status and date, the decisions that name the area,
/// the archive's way in when it has one; the first line of a block and every word outside it
/// stay; the index lists each area with its card's first heading.
#[test]
fn the_map_regenerates_the_area_cards_and_the_index() {
    let begin = "<!-- bebop:generated begin: from the front matter; do not edit -->";
    let end = "<!-- bebop:generated end -->";
    let dir = tree(&[
        (".ai/rules/.keep", ""),
        (
            ".ai/areas/ui/README.md",
            &format!("# The UI\n\nGoverns `ui/`.\n\n{begin}\n- stale\n{end}\n\nAfter the block.\n"),
        ),
        (
            ".ai/areas/ui/mobile.md",
            "---\nstatus: proposed\narea: ui\nkind: research\nupdated: 2026-12-19\n---\n\n# The phone\n",
        ),
        (
            ".ai/areas/ui/a-untitled.md",
            "no front matter, no heading\n",
        ),
        (
            ".ai/areas/deploy/README.md",
            &format!("# Deploying\n\n{begin}\n{end}\n"),
        ),
        (
            ".ai/decisions/0002-later.md",
            "---\nstatus: proposed\nareas: [ui, deploy]\n---\n\n# ADR 0002: later\n",
        ),
        (
            ".ai/decisions/0001-first.md",
            "---\nstatus: accepted\nareas: [ui]\n---\n\n# ADR 0001: first\n",
        ),
        (".ai/archive/ui/old.md", "# Old\n"),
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
            ".ai/areas/deploy/README.md",
            ".ai/areas/ui/README.md",
            ".ai/README.md"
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
        text(".ai/areas/ui/README.md"),
        format!(
            "# The UI\n\nGoverns `ui/`.\n\n{begin}\n\n## Live\n\n\
             - [a-untitled.md](a-untitled.md): , , updated \n\
             - [The phone](mobile.md): research, proposed, updated 2026-12-19\n\n\
             ## Decisions\n\n\
             - [ADR 0001: first](../../decisions/0001-first.md): accepted\n\
             - [ADR 0002: later](../../decisions/0002-later.md): proposed\n\n\
             ## Archive\n\n\
             Done, superseded and stale documents: [archive/ui](../../archive/ui/). Read one only \
             when a live document points there.\n\n{end}\n\nAfter the block.\n"
        )
    );
    assert_eq!(
        text(".ai/areas/deploy/README.md"),
        format!(
            "# Deploying\n\n{begin}\n\n## Live\n\n\n## Decisions\n\n\
             - [ADR 0002: later](../../decisions/0002-later.md): proposed\n\n{end}\n"
        )
    );
    assert_eq!(
        text(".ai/README.md"),
        format!(
            "# Index\n\n{begin}\n\n- [`deploy`](areas/deploy/README.md): Deploying\n\
             - [`ui`](areas/ui/README.md): The UI\n\n{end}\n"
        )
    );
}

#[test]
fn a_card_without_its_block_stops_the_map() {
    let dir = tree(&[
        (".ai/rules/.keep", ""),
        (".ai/areas/ui/README.md", "# The UI, its lists by hand\n"),
    ]);
    let broken = pages(&Workspace::load(dir.path()).unwrap()).unwrap_err();
    assert!(
        broken.0[0].starts_with(".ai/areas/ui/README.md has no generated block"),
        "{broken:?}"
    );
}
