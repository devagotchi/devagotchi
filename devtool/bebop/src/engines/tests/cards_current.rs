//! `area_cards_current`: every area folder has its card with a generated block, and the cards'
//! and the index's blocks read as `bebop map` writes them; a stale block is named by its first
//! line that differs.

use super::*;

const BEGIN: &str = "<!-- bebop:generated begin: the lists; do not edit them by hand -->\n";
const END: &str = "<!-- bebop:generated end -->\n";

fn card(title: &str, body: &str) -> String {
    format!("# {title}\n\nWhat it governs.\n\n{BEGIN}{body}{END}")
}

const UI_BODY: &str = "\n## Live\n\n\
                       - [Components first](components.md): plan, active, updated 2026-12-20\n\
                       \n## Decisions\n\n\
                       - [ADR 0001: one UI](../../decisions/0001-one-ui.md): accepted\n\
                       \n## Archive\n\n\
                       Done, superseded and stale documents: [archive/ui](../../archive/ui/). Read one only when a live document points there.\n\
                       \n";
const DEPLOY_BODY: &str = "\n## Live\n\n\n## Decisions\n\n- None recorded for this area yet.\n\n";
const INDEX_BODY: &str = "\n- [`deploy`](areas/deploy/README.md): Deploying a hub\n\
                          - [`ui`](areas/ui/README.md): The UI\n\n";

fn files(ui: &str, deploy: &str, index: &str) -> Vec<(&'static str, String)> {
    vec![
        (".ai/areas/ui/README.md", card("The UI", ui)),
        (".ai/areas/deploy/README.md", card("Deploying a hub", deploy)),
        (
            ".ai/areas/ui/components.md",
            "---\nstatus: active\narea: ui\nkind: plan\nupdated: 2026-12-20\n---\n\n# Components first\n"
                .to_owned(),
        ),
        (
            ".ai/decisions/0001-one-ui.md",
            "---\nstatus: accepted\nareas: [ui]\n---\n\n# ADR 0001: one UI\n".to_owned(),
        ),
        (".ai/archive/ui/old.md", "# Old\n".to_owned()),
        (".ai/README.md", format!("# Contracts\n\n{BEGIN}{index}{END}\nAfter.\n")),
    ]
}

fn problems(files: &[(&str, String)]) -> Vec<(String, String, Option<usize>)> {
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (_dir, tree) = tree(&files);
    let scope = scope(&[".ai/areas/*", ".ai/README.md"], &[]);
    let Outcome::Found(found) = run(&Check::AreaCardsCurrent, &tree, &scope).unwrap() else {
        panic!("area_cards_current finds");
    };
    found
        .into_iter()
        .map(|f| {
            let problem = f.var("problem").unwrap_or("").to_owned();
            (f.file, problem, f.line)
        })
        .collect()
}

#[test]
fn cards_that_read_as_generated_keep_the_rule() {
    let found = problems(&files(UI_BODY, DEPLOY_BODY, INDEX_BODY));
    assert!(found.is_empty(), "{found:?}");
    let crlf: Vec<(&str, String)> = files(UI_BODY, DEPLOY_BODY, INDEX_BODY)
        .into_iter()
        .map(|(path, text)| (path, text.replace('\n', "\r\n")))
        .collect();
    assert!(problems(&crlf).is_empty(), "line endings aside");
}

#[test]
fn a_stale_card_is_named_by_its_first_line_that_differs() {
    let stale = UI_BODY.replace("updated 2026-12-20", "updated 2026-12-01");
    let found = problems(&files(&stale, DEPLOY_BODY, INDEX_BODY));
    assert_eq!(found.len(), 1, "{found:?}");
    let (file, problem, line) = &found[0];
    assert_eq!(file, ".ai/areas/ui/README.md");
    assert_eq!(*line, Some(9));
    assert_eq!(
        problem,
        "its generated block is stale: line 9 reads `- [Components first](components.md): plan, \
         active, updated 2026-12-01` where the documents make it `- [Components first](components.md): \
         plan, active, updated 2026-12-20`"
    );
}

#[test]
fn a_stale_index_and_a_card_without_its_block_or_file_are_found() {
    let mut all = files(
        UI_BODY,
        DEPLOY_BODY,
        "\n- [`ui`](areas/ui/README.md): The UI\n\n",
    );
    all.push((
        ".ai/areas/product/README.md",
        "# The product\n\n- by hand\n".to_owned(),
    ));
    all.push((
        ".ai/areas/link/link.md",
        "# A plan with no card\n".to_owned(),
    ));
    let found = problems(&all);
    let files: Vec<&str> = found.iter().map(|(f, _, _)| f.as_str()).collect();
    assert_eq!(
        files,
        [
            ".ai/README.md",
            ".ai/areas/link/README.md",
            ".ai/areas/product/README.md"
        ]
    );
    assert!(
        found[0]
            .1
            .starts_with("its generated block is stale: line 5 reads `- [`ui`]"),
        "{found:?}"
    );
    assert!(
        found[1]
            .1
            .starts_with(".ai/areas/link/README.md is missing"),
        "{found:?}"
    );
    assert!(
        found[2]
            .1
            .starts_with(".ai/areas/product/README.md has no generated block: add a line"),
        "{found:?}"
    );
}
