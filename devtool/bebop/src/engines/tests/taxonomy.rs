//! `taxonomy`: a tree in its taxonomy keeps the rule; a file directly in the root or a
//! category, a folder that is no category or kind, a folder without its card, a name that is
//! not its kind's, a code folder in no category or in two, and a category's missing code are
//! each found, with the fix.

use super::*;
use crate::taxonomy::tests::SMALL;

fn check() -> Check {
    Check::Taxonomy {
        file: ".ai/taxonomy.toml".to_owned(),
    }
}

/// The small taxonomy with a dated research folder and a nested archive beside its plans.
fn taxonomy() -> String {
    format!(
        "{SMALL}\n[[kinds]]\nfolder = \"research\"\ntitle = \"research\"\nholds = \"Research\"\n\
         statuses = [\"proposed\", \"active\"]\ntypes = [\"research\"]\ndated = true\n\n\
         [[kinds]]\nfolder = \"patterns\"\ntitle = \"patterns\"\nholds = \"How\"\n\n\
         [[kinds]]\nfolder = \"archive\"\ntitle = \"archive\"\nholds = \"History\"\n\
         statuses = [\"done\"]\ntypes = [\"plan\"]\nkeeps_dates = true\nnested = true\n"
    )
}

/// The base of a tree that keeps the rule: the root's card, each category's, the code each names.
fn base(taxonomy: &str) -> Vec<(&'static str, String)> {
    vec![
        (".ai/taxonomy.toml", taxonomy.to_owned()),
        (".ai/README.md", "# The documents\n".to_owned()),
        (".ai/identity/README.md", "# Identity\n".to_owned()),
        (".ai/engine/README.md", "# Engine\n".to_owned()),
        (
            "engine/hub/src/identity/mod.rs",
            "//! Identity.\n".to_owned(),
        ),
        ("engine/hub/src/login/mod.rs", "//! Login.\n".to_owned()),
        ("engine/hub/src/api/mod.rs", "//! The API.\n".to_owned()),
    ]
}

fn problems(extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let taxonomy = taxonomy();
    let owned = base(&taxonomy);
    let mut files: Vec<(&str, &str)> = owned.iter().map(|(p, t)| (*p, t.as_str())).collect();
    files.extend_from_slice(extra);
    let (_dir, tree) = tree(&files);
    let Outcome::Found(found) = run(&check(), &tree, &scope(&["**"], &[])).unwrap() else {
        panic!("taxonomy finds");
    };
    found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect()
}

#[test]
fn a_tree_in_its_taxonomy_keeps_the_rule() {
    let found = problems(&[
        (".ai/identity/plans/README.md", "# Identity: plans\n"),
        (".ai/identity/plans/sign-in.md", "# Sign-in\n"),
        (".ai/identity/research/README.md", "# Identity: research\n"),
        (
            ".ai/identity/research/2026-12-20-passkeys.md",
            "# Passkeys\n",
        ),
        (".ai/identity/archive/README.md", "# Identity: archive\n"),
        (
            ".ai/identity/archive/2026-11-01-old.md",
            "# Old research, dated\n",
        ),
        (
            ".ai/identity/archive/group/README.md",
            "# A group kept together\n",
        ),
        (".ai/identity/archive/group/s1-files.json", "{}\n"),
        (".ai/engine/patterns/README.md", "# Engine: patterns\n"),
        (
            ".ai/engine/patterns/template/mod.rs",
            "//! A verbatim template.\n",
        ),
        (
            ".ai/engine/patterns/template/tests/mod.rs",
            "//! Inside it, no card.\n",
        ),
        (".ai/rules/docs/x/rule.toml", "# its own shape\n"),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_document_out_of_its_place_is_found_with_its_fix() {
    let found = problems(&[
        (".ai/notes.md", "# Left at the top\n"),
        (".ai/areas/ui/README.md", "# An old area\n"),
        (".ai/identity/sign-in.md", "# Directly in the category\n"),
        (".ai/identity/drafts/README.md", "# Not a kind\n"),
        (
            ".ai/identity/plans/2026-12-20-sign-in.md",
            "# A plan with a date\n",
        ),
        (".ai/identity/plans/Sign_In.md", "# Not kebab-case\n"),
        (".ai/identity/research/README.md", "# Identity: research\n"),
        (
            ".ai/identity/research/passkeys.md",
            "# Research with no date\n",
        ),
        (
            ".ai/identity/plans/inner/x.md",
            "# A folder in a kind that is not nested\n",
        ),
        ("engine/hub/src/billing/mod.rs", "//! In no category.\n"),
    ]);
    let problem = |file: &str| {
        found
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, p)| p.clone())
            .unwrap_or_else(|| panic!("no finding for {file}: {found:?}"))
    };
    assert!(problem(".ai/notes.md").contains("sits directly in `.ai/`"));
    assert!(problem(".ai/areas").contains("`areas` is not a category"));
    assert!(problem(".ai/identity/sign-in.md").contains("directly in the category `identity`"));
    assert!(
        problem(".ai/identity/drafts").contains("`drafts` is not one of the standard sub-folders")
    );
    let plans = problem(".ai/identity/plans");
    assert!(plans.contains("it has no card"), "{plans}");
    assert!(problem(".ai/identity/plans/2026-12-20-sign-in.md").contains("starts with a date"));
    assert!(problem(".ai/identity/plans/Sign_In.md").contains("is not kebab-case"));
    assert!(problem(".ai/identity/research/passkeys.md").contains("`YYYY-MM-DD-<subject>.md`"));
    assert!(problem(".ai/identity/plans/inner").contains("holds documents, not folders"));
    assert!(problem("engine/hub/src/billing").contains("it belongs to no category"));
}

#[test]
fn a_code_folder_in_two_categories_and_a_missing_code_path_are_found() {
    let twice = format!(
        "{}\n[[categories]]\nname = \"ops\"\ntitle = \"Ops\"\nholds = \"Running it\"\n\
         code = [\"engine/hub/src/identity\", \"engine/hub/src/gone\"]\n",
        taxonomy()
    );
    let owned = base(&twice);
    let mut files: Vec<(&str, &str)> = owned.iter().map(|(p, t)| (*p, t.as_str())).collect();
    files.push((".ai/ops/README.md", "# Ops\n"));
    let (_dir, tree) = tree(&files);
    let Outcome::Found(found) = run(&check(), &tree, &scope(&["**"], &[])).unwrap() else {
        panic!("taxonomy finds");
    };
    let shown: Vec<(String, String)> = found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect();
    assert!(shown.iter().any(|(f, p)| f == "engine/hub/src/identity"
        && p.contains("the code of 2 categories (identity, ops)")));
    assert!(shown.iter().any(|(f, p)| f == ".ai/taxonomy.toml"
        && p.contains("names `engine/hub/src/gone` as its code, and nothing is there")));
}
