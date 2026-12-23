//! The engines that follow links, and the reading they share (`markdown`): links outside code,
//! what is not a path in the tree, a target resolved from its document's folder;
//! `links_resolve` names every link that leads nowhere, `no_links_into` every link into a
//! folder outside the generated blocks.

use super::*;
use crate::engines::markdown::{self, Link};

#[test]
fn links_are_read_outside_code_with_their_lines() {
    let text = "# Doc\n\
                See [a](a.md \"title\") and ![b](img/b.png), [c](c(1).md).\n\
                Inline `[x](not-a-link.md)` code, and [`d`](d.md).\n\
                ```text\n\
                [in a fence](fenced.md)\n\
                ````\n\
                ~~~~\n\
                [still fenced](tilde.md)\n\
                ~~~~\n\
                <!-- bebop:generated begin: lists -->\n\
                - [e](e.md)\n\
                <!-- bebop:generated end -->\n\
                [f](<with space.md>)\n";
    let links = markdown::links(text);
    let shown: Vec<(usize, &str, bool)> = links
        .iter()
        .map(|link| (link.line, link.target.as_str(), link.generated))
        .collect();
    assert_eq!(
        shown,
        [
            (2, "a.md", false),
            (2, "img/b.png", false),
            (2, "c(1).md", false),
            (3, "d.md", false),
            (11, "e.md", true),
            (13, "<with space.md>", false),
        ]
    );
}

#[test]
fn what_is_not_a_path_in_the_tree_is_left_alone() {
    for target in [
        "https://example.org/x.md",
        "mailto:someone@example.org",
        "#a-heading",
        "/docs/site.md",
        "<a template>",
        "areas/{area}/README.md",
        "",
    ] {
        assert_eq!(markdown::local(target), None, "{target}");
    }
    assert_eq!(markdown::local("poam.md#sprint"), Some("poam.md"));
    assert_eq!(markdown::local("../areas/ui/"), Some("../areas/ui/"));
    assert_eq!(
        markdown::resolve(".ai/areas/ui/a.md", "../../poam.md"),
        Some(".ai/poam.md".to_owned())
    );
    assert_eq!(
        markdown::resolve(".ai/README.md", "./areas/ui/"),
        Some(".ai/areas/ui".to_owned())
    );
    assert_eq!(markdown::resolve("AGENTS.md", "../outside.md"), None);
}

fn run_on(check: &Check, files: &[(&str, &str)]) -> Vec<Finding> {
    let (_dir, tree) = tree(files);
    let Outcome::Found(found) = run(check, &tree, &scope(&["**"], &[])).unwrap() else {
        panic!("{} finds", check.engine());
    };
    found
}

#[test]
fn links_that_lead_somewhere_keep_links_resolve() {
    let found = run_on(
        &Check::LinksResolve,
        &[
            (
                "AGENTS.md",
                "[index](.ai/README.md), [hub](engine/hub/AGENTS.md#before), [root](./)\n",
            ),
            (
                ".ai/README.md",
                "[card](areas/ui/README.md), [decisions](decisions/), [up](../AGENTS.md)\n\
                 [site](/docs), [web](https://x.org), [anchor](#here), [t](areas/{area}/README.md)\n",
            ),
            (".ai/areas/ui/README.md", "[back](../../README.md)\n"),
            (".ai/decisions/0001-a.md", "# A\n"),
            ("engine/hub/AGENTS.md", "[repo](../..)\n"),
        ],
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_link_that_leads_nowhere_is_named_on_its_line() {
    let found = run_on(
        &Check::LinksResolve,
        &[
            (
                "AGENTS.md",
                "# A\n\nRead [the plans](.ai/dev/plans/README.md#x).\n",
            ),
            (
                ".ai/README.md",
                "[ok](../AGENTS.md)\n[gone](areas/gone.md)\n[out](../../../outside.md)\n",
            ),
        ],
    );
    let files: Vec<&str> = found.iter().map(|f| f.file.as_str()).collect();
    assert_eq!(files, [".ai/README.md", "AGENTS.md"]);
    assert_eq!(
        found[0].var("links"),
        Some("`areas/gone.md` (line 2), `../../../outside.md` (line 3)")
    );
    assert_eq!(found[0].line, Some(2));
    assert_eq!(
        found[1].var("links"),
        Some("`.ai/dev/plans/README.md#x` (line 3)")
    );
    assert_eq!(found[1].var("line"), Some("3"));
}

fn into() -> Check {
    Check::NoLinksInto {
        folder: ".ai/*/archive".to_owned(),
    }
}

#[test]
fn a_live_document_that_keeps_off_the_archive_keeps_no_links_into() {
    let card = "# The UI\n\n<!-- bebop:generated begin: lists -->\n\
                Done documents: [archive/](archive/README.md).\n\
                <!-- bebop:generated end -->\n";
    let found = run_on(
        &into(),
        &[
            (".ai/ui/README.md", card),
            (
                ".ai/ui/plans/a.md",
                "---\nsuperseded-by: .ai/ui/archive/x.md\n---\n[card](../README.md)\n",
            ),
            (".ai/ui/archive/x.md", "# X\n"),
            (".ai/ui/archive/README.md", "# UI: archive\n"),
        ],
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_link_into_an_archive_is_named_outside_the_generated_blocks() {
    let found = run_on(
        &into(),
        &[
            (
                ".ai/ui/README.md",
                "# The UI\n\nHistory: [the old home](archive/home.md).\n",
            ),
            (
                ".ai/ui/plans/a.md",
                "# A\n[ok](../README.md)\n[old](../archive/home.md#rules)\n[all](../archive)\n[theirs](../../identity/archive/x.md)\n",
            ),
            (".ai/ui/archive/home.md", "# Home\n"),
            (".ai/identity/archive/x.md", "# X\n"),
        ],
    );
    let files: Vec<&str> = found.iter().map(|f| f.file.as_str()).collect();
    assert_eq!(files, [".ai/ui/README.md", ".ai/ui/plans/a.md"]);
    assert_eq!(
        found[1].var("links"),
        Some(
            "`../archive/home.md#rules` (line 3), `../archive` (line 4), \
             `../../identity/archive/x.md` (line 5)"
        )
    );
    assert_eq!(found[1].line, Some(3));
    assert_eq!(found[1].var("folder"), Some(".ai/*/archive"));
    let one = Link {
        line: 3,
        target: "x.md".to_owned(),
        generated: false,
    };
    assert_eq!(markdown::listed(&[&one]), "`x.md` (line 3)");
}

fn mentions() -> Check {
    Check::MentionsResolve {
        prefixes: vec![".ai/".to_owned(), "docs/".to_owned()],
    }
}

#[test]
fn a_mention_that_names_what_is_there_keeps_mentions_resolve() {
    let found = run_on(
        &mentions(),
        &[
            (".ai/ui/plans/components.md", "# Components\n"),
            (
                "docs/product.md",
                "# The product: `.ai/ui/plans/components.md`.\n",
            ),
            (
                "engine/hub/src/ui/mod.rs",
                "//! The screens (`.ai/ui/plans/components.md`, [plan](../../../../.ai/ui/plans/components.md)),\n\
                 //! docs/product.md, .ai/ui/ and `.ai/<category>/plans/`; https://example.org/docs/x and\n\
                 //! apps/website/docs/y are not paths here.\n",
            ),
        ],
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_mention_that_leads_nowhere_is_named_on_its_line() {
    let found = run_on(
        &mentions(),
        &[
            (".ai/ui/plans/components.md", "# Components\n"),
            (
                "engine/hub/src/ui/mod.rs",
                "//! The screens\n//! (`.ai/areas/ui/components.md`), and \"docs/spec-phone-app.md\".\n",
            ),
        ],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].file, "engine/hub/src/ui/mod.rs");
    assert_eq!(
        found[0].var("mentions"),
        Some("`.ai/areas/ui/components.md` (line 2), `docs/spec-phone-app.md` (line 2)")
    );
    assert_eq!(found[0].line, Some(2));
}
