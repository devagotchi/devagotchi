//! `front_matter`: a document in a sub-folder with statuses (plans, research, the archive, as
//! the taxonomy names them) says what it is: a status of its sub-folder, the category it sits
//! in, a type its sub-folder holds, a date and a `superseded-by` that leads somewhere; cards,
//! numbered records and pattern pages are left alone; each problem is named with its fix.

use super::*;
use crate::taxonomy::tests::SMALL;

/// The small taxonomy with an archive and a research folder beside its plans.
fn taxonomy() -> String {
    format!(
        "{SMALL}\n[[kinds]]\nfolder = \"research\"\ntitle = \"research\"\nholds = \"Research\"\n\
         statuses = [\"proposed\", \"active\"]\ntypes = [\"research\"]\ndated = true\n\n\
         [[kinds]]\nfolder = \"patterns\"\ntitle = \"patterns\"\nholds = \"How\"\n\n\
         [[kinds]]\nfolder = \"archive\"\ntitle = \"archive\"\nholds = \"History\"\n\
         statuses = [\"done\", \"superseded\", \"stale\"]\ntypes = [\"plan\", \"research\", \"history\"]\n\
         nested = true\n"
    )
}

fn check() -> Check {
    Check::FrontMatter {
        taxonomy: ".ai/taxonomy.toml".to_owned(),
    }
}

fn doc(fields: &str) -> String {
    format!("---\n{fields}\n---\n\n# A plan\n")
}

/// The problem found in each file.
fn problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let taxonomy = taxonomy();
    let mut all = vec![(".ai/taxonomy.toml", taxonomy.as_str())];
    all.extend_from_slice(files);
    let (_dir, tree) = tree(&all);
    let Outcome::Found(found) = run(&check(), &tree, &scope(&[".ai/**/*.md"], &[])).unwrap() else {
        panic!("front_matter finds");
    };
    found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect()
}

#[test]
fn documents_that_say_what_they_are_keep_the_rule() {
    let live = doc("status: active\ncategory: identity\ntype: plan\nupdated: 2026-12-20");
    let replaced = doc(
        "status: superseded\ncategory: identity\ntype: plan\nupdated: 2026-12-11\nsuperseded-by: .ai/identity/plans/sign-in.md",
    );
    let deep = doc("status: done\ncategory: identity\ntype: history\nupdated: 2026-12-04");
    let research = doc("status: proposed\ncategory: engine\ntype: research\nupdated: 2026-12-19");
    let crlf = live.replace('\n', "\r\n");
    let found = problems(&[
        (".ai/identity/plans/sign-in.md", &live),
        (".ai/identity/plans/passkeys.md", &crlf),
        (
            ".ai/identity/plans/README.md",
            "# A card, no front matter\n",
        ),
        (".ai/identity/archive/browser.md", &replaced),
        (".ai/identity/archive/older/wave.md", &deep),
        (".ai/engine/research/2026-12-19-maps.md", &research),
        (
            ".ai/engine/patterns/layout.md",
            "# A pattern, no front matter\n",
        ),
        (
            ".ai/engine/decisions/0001-one.md",
            "# A decision is another rule's\n",
        ),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn each_problem_is_named_with_where_the_document_belongs() {
    let found = problems(&[
        (".ai/identity/plans/bare.md", "# No front matter\n"),
        (
            ".ai/identity/plans/home.md",
            &doc("status: done\ncategory: identity\ntype: plan\nupdated: 2026-12-11"),
        ),
        (
            ".ai/identity/archive/browser.md",
            &doc(
                "status: superseded\ncategory: engine\ntype: plan\nupdated: yesterday\nsuperseded-by: .ai/identity/plans/gone.md",
            ),
        ),
        (
            ".ai/engine/research/2026-12-19-maps.md",
            &doc("status: active\ncategory: engine\ntype: plan\nupdated: 2026-12-19"),
        ),
        (".ai/identity/plans/half.md", &doc("status: active")),
    ]);
    let problem = |file: &str| {
        found
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, p)| p.clone())
            .unwrap_or_default()
    };
    assert!(problem(".ai/identity/plans/bare.md").starts_with("it has no front matter"));
    assert!(problem(".ai/identity/plans/bare.md").contains("`category: identity`"));
    assert!(
        problem(".ai/identity/plans/home.md")
            .contains("belongs in `.ai/identity/archive/` (`git mv` it there)"),
        "{found:?}"
    );
    let browser = problem(".ai/identity/archive/browser.md");
    assert!(
        browser.contains("`category: engine` is not the category it sits in"),
        "{browser}"
    );
    assert!(
        browser.contains("`updated: yesterday` is not a date"),
        "{browser}"
    );
    assert!(
        browser.contains("`superseded-by: .ai/identity/plans/gone.md` names nothing"),
        "{browser}"
    );
    assert!(
        problem(".ai/engine/research/2026-12-19-maps.md")
            .contains("`type: plan` is not a type `research/` holds"),
        "{found:?}"
    );
    let half = problem(".ai/identity/plans/half.md");
    assert!(
        half.contains("`category` is missing: add `category: identity`"),
        "{half}"
    );
    assert!(half.contains("`type` is missing"), "{half}");
    assert!(half.contains("`updated` is missing"), "{half}");
}
