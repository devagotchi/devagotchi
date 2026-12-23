//! `decision_records`: a decision in a category's `decisions/` is named `NNNN-<kebab-case>.md`
//! with a number no other category uses, and says its status, the categories it governs (or
//! `every`) and the one sentence it decides.

use super::*;
use crate::taxonomy::tests::SMALL;

fn check() -> Check {
    Check::DecisionRecords {
        taxonomy: ".ai/taxonomy.toml".to_owned(),
    }
}

fn decision(fields: &str) -> String {
    format!("---\n{fields}\n---\n\n# ADR\n")
}

fn problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut all = vec![(".ai/taxonomy.toml", SMALL)];
    all.extend_from_slice(files);
    let (_dir, tree) = tree(&all);
    let Outcome::Found(found) = run(&check(), &tree, &scope(&[".ai/**"], &[])).unwrap() else {
        panic!("decision_records finds");
    };
    found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect()
}

#[test]
fn numbered_decisions_in_their_categories_keep_the_rule() {
    let good = decision("status: accepted\ncategories: [identity, engine]\ndecides: One account.");
    let every =
        decision("status: proposed\ncategories: [every]\ndecides: Every change is audited.");
    let found = problems(&[
        (".ai/identity/decisions/0001-one-account.md", &good),
        (".ai/engine/decisions/0002-every-change-audited.md", &every),
        (
            ".ai/identity/decisions/README.md",
            "# The card is not a record\n",
        ),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_number_is_used_once_in_every_category_and_each_field_is_checked() {
    let good = decision("status: accepted\ncategories: [identity]\ndecides: One account.");
    let found = problems(&[
        (".ai/identity/decisions/0001-one-account.md", &good),
        (".ai/engine/decisions/0001-two-under-one-number.md", &good),
        (".ai/engine/decisions/adr-9.md", "# no front matter\n"),
        (
            ".ai/engine/decisions/0003-unknown.md",
            &decision("status: maybe\ncategories: [hub-identity]"),
        ),
        (
            ".ai/engine/decisions/0004-not-a-list.md",
            &decision("status: accepted\ncategories: identity\ndecides: A list is needed."),
        ),
    ]);
    let problem = |file: &str| {
        found
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, p)| p.clone())
            .unwrap_or_default()
    };
    assert!(
        problem(".ai/engine/decisions/0001-two-under-one-number.md").contains(
            "its number 0001 is also `.ai/identity/decisions/0001-one-account.md`'s: a number is \
             used once in every category; renumber it 0005"
        ),
        "{found:?}"
    );
    let unnamed = problem(".ai/engine/decisions/adr-9.md");
    assert!(unnamed.contains("is not named `NNNN-<what-was-decided>.md`"));
    assert!(unnamed.contains("next free number 0005"), "{unnamed}");
    assert!(unnamed.contains("it has no front matter"));
    let unknown = problem(".ai/engine/decisions/0003-unknown.md");
    assert!(
        unknown.contains("`status: maybe` is not a decision's status"),
        "{unknown}"
    );
    assert!(unknown.contains("`decides` is missing"), "{unknown}");
    assert!(
        unknown.contains(
            "`hub-identity` in `categories` is not a category: name one of engine, every, identity"
        ),
        "{unknown}"
    );
    assert!(
        problem(".ai/engine/decisions/0004-not-a-list.md")
            .contains("`categories: identity` is not a list of categories")
    );
}
