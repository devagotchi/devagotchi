//! `decision_records`: a decision is named `NNNN-<kebab-case>.md` with a number of its own and
//! says its status and its areas; an area is a hub domain's (`hub-<folder>`, `_` as `-`) or one
//! of the rule's names, and the area folders are named as areas.

use super::*;
use crate::rules::Decisions;

fn check() -> Check {
    let own = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    Check::DecisionRecords(Box::new(Decisions {
        folder: ".ai/decisions".to_owned(),
        statuses: own(&["proposed", "accepted", "superseded"]),
        areas: own(&["ui", "product"]),
        domains: "engine/hub/src".to_owned(),
        domain_prefix: "hub-".to_owned(),
        area_folders: own(&[".ai/areas", ".ai/archive"]),
    }))
}

fn decision(fields: &str) -> String {
    format!("---\n{fields}\n---\n\n# ADR\n")
}

const DOMAINS: [(&str, &str); 2] = [
    ("engine/hub/src/client_catalog/mod.rs", "//! Clients.\n"),
    ("engine/hub/src/identity/mod.rs", "//! Identity.\n"),
];

fn problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut all = DOMAINS.to_vec();
    all.extend_from_slice(files);
    let (_dir, tree) = tree(&all);
    let scope = scope(&[".ai/decisions/*", ".ai/areas/*", ".ai/archive/*"], &[]);
    let Outcome::Found(found) = run(&check(), &tree, &scope).unwrap() else {
        panic!("decision_records finds");
    };
    found
        .into_iter()
        .map(|f| (f.file.clone(), f.var("problem").unwrap_or("").to_owned()))
        .collect()
}

#[test]
fn numbered_decisions_with_their_areas_keep_the_rule() {
    let found = problems(&[
        (
            ".ai/decisions/0001-one-catalog.md",
            &decision("status: accepted\nareas: [hub-client-catalog, ui]\ndate: 2026-12-21"),
        ),
        (
            ".ai/decisions/0002-identity.md",
            &decision("status: superseded\nareas: [hub-identity]"),
        ),
        (".ai/areas/hub-identity/README.md", "# Identity\n"),
        (".ai/archive/product/old.md", "# Old\n"),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_bad_name_a_reused_number_and_bad_front_matter_are_named() {
    let found = problems(&[
        (
            ".ai/decisions/0001-one-catalog.md",
            &decision("status: accepted\nareas: [ui]"),
        ),
        (
            ".ai/decisions/0001-two-under-one-number.md",
            &decision("status: accepted\nareas: [ui]"),
        ),
        (
            ".ai/decisions/0007-Shouting.md",
            &decision("status: accepted\nareas: [ui]"),
        ),
        (".ai/decisions/adr-9.md", "# ADR 9, no front matter\n"),
        (
            ".ai/decisions/0003-unknown.md",
            &decision("status: maybe\nareas: [identity, ui]"),
        ),
        (
            ".ai/decisions/0004-no-areas.md",
            &decision("date: 2026-12-21"),
        ),
        (
            ".ai/decisions/0005-not-a-list.md",
            &decision("status: proposed\nareas: ui"),
        ),
    ]);
    let problem = |file: &str| {
        found
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, p)| p.as_str())
            .unwrap_or_else(|| panic!("{file} is not found: {found:?}"))
    };
    assert_eq!(found.len(), 6, "{found:?}");
    assert_eq!(
        problem(".ai/decisions/0001-two-under-one-number.md"),
        "its number 0001 is also `.ai/decisions/0001-one-catalog.md`'s: a number is used once; \
         renumber it 0008"
    );
    assert!(
        problem(".ai/decisions/0007-Shouting.md").starts_with(
            "`0007-Shouting.md` is not named `NNNN-<what-was-decided>.md` (four digits, a dash, \
             then kebab-case words): rename it, with the next free number 0008"
        ),
        "{found:?}"
    );
    let unnamed = problem(".ai/decisions/adr-9.md");
    assert!(unnamed.contains("`adr-9.md` is not named"), "{unnamed}");
    assert!(
        unnamed.contains("it has no front matter: start it with a line `---`, then `status: <proposed | accepted | superseded>`"),
        "{unnamed}"
    );
    let unknown = problem(".ai/decisions/0003-unknown.md");
    assert!(
        unknown.contains(
            "`status: maybe` is not a decision's status: set one of proposed, accepted, superseded"
        ),
        "{unknown}"
    );
    assert!(
        unknown.contains(
            "`identity` in `areas` is not an area: name one of hub-client-catalog, hub-identity, \
             product, ui"
        ),
        "{unknown}"
    );
    let bare = problem(".ai/decisions/0004-no-areas.md");
    assert!(bare.contains("`status` is missing"), "{bare}");
    assert!(
        bare.contains("`areas` is missing: add `areas: [<area>, …]`"),
        "{bare}"
    );
    assert_eq!(
        problem(".ai/decisions/0005-not-a-list.md"),
        "`areas: ui` is not a list of areas: write `areas: [<area>, …]`"
    );
}

#[test]
fn an_area_folder_not_named_as_an_area_is_found() {
    let found = problems(&[
        (".ai/areas/identity/README.md", "# Identity\n"),
        (".ai/areas/hub-identity/README.md", "# Identity\n"),
        (".ai/archive/client_catalog/old.md", "# Old\n"),
        (".ai/archive/ui/old.md", "# Old\n"),
    ]);
    let files: Vec<&str> = found.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(files, [".ai/archive/client_catalog", ".ai/areas/identity"]);
    assert!(
        found[1].1.starts_with(
            "`identity` is not an area: an area is `hub-<folder>` for a folder of `engine/hub/src/`"
        ),
        "{found:?}"
    );
}
