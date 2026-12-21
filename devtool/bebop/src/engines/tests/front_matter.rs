//! `front_matter`: a document in an area folder or the archive says what it is, with the
//! statuses of the root it sits in, the area of its folder, a known kind, a date and a
//! `superseded-by` that leads somewhere; each problem is named with its fix.

use super::*;
use crate::rules::DocRoot;

fn check() -> Check {
    let own = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    Check::FrontMatter {
        roots: vec![
            DocRoot {
                folder: ".ai/areas".to_owned(),
                statuses: own(&["proposed", "active"]),
            },
            DocRoot {
                folder: ".ai/archive".to_owned(),
                statuses: own(&["done", "superseded", "stale"]),
            },
        ],
        kinds: own(&["plan", "research", "work-order", "history"]),
    }
}

fn doc(fields: &str) -> String {
    format!("---\n{fields}\n---\n\n# A plan\n")
}

/// The problem found in each file, with the docs' scope (a card is not a document).
fn problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let (_dir, tree) = tree(files);
    let scope = scope(
        &[".ai/areas/**/*.md", ".ai/archive/**/*.md"],
        &[".ai/areas/*/README.md"],
    );
    let Outcome::Found(found) = run(&check(), &tree, &scope).unwrap() else {
        panic!("front_matter finds");
    };
    found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect()
}

#[test]
fn documents_that_say_what_they_are_keep_the_rule() {
    let live = doc("status: active\narea: ui\nkind: plan\nupdated: 2026-12-20");
    let replaced = doc(
        "status: superseded\narea: ui\nkind: plan\nupdated: 2026-12-11\nsuperseded-by: .ai/areas/ui/components.md",
    );
    let deep = doc("status: done\narea: agenticff\nkind: history\nupdated: 2026-12-04");
    let crlf = live.replace('\n', "\r\n");
    let found = problems(&[
        (".ai/areas/ui/components.md", &live),
        (".ai/areas/ui/mobile.md", &crlf),
        (
            ".ai/areas/ui/README.md",
            "# The UI, a card without front matter\n",
        ),
        (".ai/archive/ui/browser.md", &replaced),
        (".ai/archive/agenticff/absorption/a01.md", &deep),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn each_problem_is_named_with_its_fix() {
    let found = problems(&[
        (".ai/areas/ui/bare.md", "# No front matter\n"),
        (
            ".ai/areas/ui/done.md",
            &doc("status: done\narea: ui\nkind: plan\nupdated: 2026-12-11"),
        ),
        (
            ".ai/areas/ui/wrong.md",
            &doc("status: live\narea: product\nkind: notes\nupdated: last week"),
        ),
        (
            ".ai/areas/ui/short.md",
            &doc("status: active\narea: ui\nupdated: 2026-12-11"),
        ),
        (
            ".ai/archive/ui/replaced.md",
            &doc(
                "status: superseded\narea: ui\nkind: plan\nupdated: 2026-12-11\nsuperseded-by: .ai/areas/ui/gone.md",
            ),
        ),
        (
            ".ai/archive/ui/active.md",
            &doc("status: active\narea: ui\nkind: plan\nupdated: 2026-12-11"),
        ),
        (
            ".ai/areas/loose.md",
            &doc("status: active\narea: ui\nkind: plan\nupdated: 2026-12-11"),
        ),
    ]);
    let problem = |file: &str| {
        found
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, p)| p.as_str())
            .unwrap_or_else(|| panic!("{file} is not found: {found:?}"))
    };
    assert_eq!(found.len(), 7, "{found:?}");
    assert!(
        problem(".ai/areas/ui/bare.md").starts_with(
            "it has no front matter: start it with a line `---`, then `status: <proposed | active>`, `area: ui`"
        ),
        "{found:?}"
    );
    assert!(
        problem(".ai/areas/ui/done.md").contains(
            "`status: done` is not a status in `.ai/areas` (proposed, active): a document that \
             is done belongs in `.ai/archive/ui/` (`git mv` it there)"
        ),
        "{found:?}"
    );
    let wrong = problem(".ai/areas/ui/wrong.md");
    for part in [
        "`status: live` is not a status in `.ai/areas`: set one of proposed, active",
        "`area: product` is not the folder it sits in: write `area: ui`, or move it to `.ai/areas/product/`",
        "`kind: notes` is not a kind: set the one of plan, research, work-order, history",
        "`updated: last week` is not a date as YYYY-MM-DD",
    ] {
        assert!(wrong.contains(part), "{part} in {wrong}");
    }
    assert_eq!(
        problem(".ai/areas/ui/short.md"),
        "`kind` is missing: add `kind: <plan | research | work-order | history>`"
    );
    assert!(
        problem(".ai/archive/ui/replaced.md")
            .starts_with("`superseded-by: .ai/areas/ui/gone.md` names nothing in the tree"),
        "{found:?}"
    );
    assert!(
        problem(".ai/archive/ui/active.md")
            .contains("a document that is active belongs in `.ai/areas/ui/`"),
        "{found:?}"
    );
    assert!(
        problem(".ai/areas/loose.md").starts_with("it sits directly in `.ai/areas`"),
        "{found:?}"
    );
}

#[test]
fn a_finding_carries_its_area_and_the_lists_it_checks_against() {
    let files = [(".ai/archive/deploy/old.md", "# Old\n")];
    let (_dir, tree) = tree(&files);
    let Outcome::Found(found) = run(&check(), &tree, &scope(&["**"], &[])).unwrap() else {
        panic!("front_matter finds");
    };
    assert_eq!(found[0].var("area"), Some("deploy"));
    assert_eq!(found[0].var("statuses"), Some("done, superseded, stale"));
    assert_eq!(
        found[0].var("kinds"),
        Some("plan, research, work-order, history")
    );
}
