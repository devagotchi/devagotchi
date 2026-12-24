//! `decision_records`: a decision in a category's `decisions/` is named `NNNN-<kebab-case>.md`
//! with a number no other category uses, and says its status, the categories it governs (or
//! `every`) and the one sentence it decides; from 0035 on, it has its title line and the
//! sections of the repository's rule, in order, then only amendments.

use super::*;
use crate::taxonomy::tests::SMALL;

fn check() -> Check {
    Check::DecisionRecords {
        taxonomy: ".ai/taxonomy.toml".to_owned(),
        sections: None,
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

/// The sections a record holds from 0035 on, as the repository's rule names them.
fn sectioned() -> Check {
    let rule: toml::Table = toml::from_str(include_str!(
        "../../../../../.ai/rules/docs/decision-records/rule.toml"
    ))
    .unwrap();
    let sections: crate::rules::Sections = rule["check"]["sections"].clone().try_into().unwrap();
    Check::DecisionRecords {
        taxonomy: ".ai/taxonomy.toml".to_owned(),
        sections: Some(sections),
    }
}

fn shaped(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut all = vec![(".ai/taxonomy.toml", SMALL)];
    all.extend_from_slice(files);
    let (_dir, tree) = tree(&all);
    let Outcome::Found(found) = run(&sectioned(), &tree, &scope(&[".ai/**"], &[])).unwrap() else {
        panic!("decision_records finds");
    };
    found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect()
}

/// A record with `title` and these `## ` sections.
fn record(title: &str, sections: &[&str]) -> String {
    let mut text = decision("status: proposed\ncategories: [identity]\ndecides: One account.")
        .replace("# ADR\n", &format!("# {title}\n"));
    for section in sections {
        text.push_str(&format!("\n## {section}\n\nWords.\n\n### A point inside\n"));
    }
    text
}

const WHOLE: [&str; 10] = [
    "Context and problem statement",
    "Decision drivers",
    "Decision",
    "Considered options",
    "Consequences",
    "Confirmation",
    "The work it creates",
    "For the operator to decide",
    "Accepted with",
    "Sources",
];

#[test]
fn a_record_from_0035_on_holds_its_title_and_sections_in_order() {
    let mut amended = record("ADR 0036: one account, amended", &WHOLE);
    amended.push_str(
        "\n## Amendment 2026-12-30: a second account\n\n```markdown\n## Not a heading\n```\n",
    );
    let found = shaped(&[
        (
            ".ai/identity/decisions/0035-one-account.md",
            &record("ADR 0035: one account", &WHOLE),
        ),
        (
            ".ai/identity/decisions/0036-one-account-amended.md",
            &amended,
        ),
        (
            ".ai/identity/decisions/0037-no-open-choice.md",
            &record(
                "ADR 0037: no open choice",
                &[&WHOLE[..7], &WHOLE[9..]].concat(),
            ),
        ),
        (
            ".ai/identity/decisions/0034-an-older-shape.md",
            &record("Decision 34", &["Decision outcome"]),
        ),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_record_from_0035_on_without_its_title_or_its_sections_in_order_is_found() {
    let swapped = [
        WHOLE[0],
        WHOLE[2],
        WHOLE[1],
        "Trade-offs",
        WHOLE[3],
        WHOLE[4],
        WHOLE[5],
    ];
    let mut late = record("ADR 0036: late", &WHOLE);
    late.push_str("\n## Amendment 2026-12-30: x\n\n## Sources\n");
    let found = shaped(&[
        (
            ".ai/identity/decisions/0035-swapped.md",
            &record("ADR 35: swapped", &swapped),
        ),
        (".ai/identity/decisions/0036-late.md", &late),
    ]);
    let problem = |file: &str| {
        found
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, p)| p.clone())
            .unwrap_or_default()
    };
    let swapped = problem(".ai/identity/decisions/0035-swapped.md");
    for part in [
        "its title line is `# ADR 35: swapped`: write `# ADR 0035: <the decision, as a sentence>`",
        "`## Decision drivers` is out of order or written twice: the sections go `## Context and problem statement`, `## Decision drivers`",
        "`## Trade-offs` is not a section of a record: make it a `###` inside the section it belongs to",
        "it has no `## The work it creates`",
        "it has no `## Sources`",
    ] {
        assert!(swapped.contains(part), "{part}\n{swapped}");
    }
    for optional in ["For the operator to decide", "Accepted with"] {
        assert!(
            !swapped.contains(&format!("it has no `## {optional}`")),
            "an optional section may be absent: {swapped}"
        );
    }
    assert!(
        problem(".ai/identity/decisions/0036-late.md")
            .contains("`## Sources` follows an amendment"),
        "{found:?}"
    );
}
