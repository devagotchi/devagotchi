//! The taxonomy's reading: its file parsed and checked, where a path sits, and whose code a
//! folder is.

use super::*;

pub(crate) const SMALL: &str = r#"
root = ".ai"
files = ["README.md", "taxonomy.toml"]
own_shape = ["rules"]
verbatim = [".ai/engine/patterns/template"]
every = "every"
units = ["engine/hub/src/*"]

[[kinds]]
folder = "decisions"
title = "decisions"
holds = "Decision records"
statuses = ["proposed", "accepted"]
numbered = true

[[kinds]]
folder = "plans"
title = "plans"
holds = "Plans"
statuses = ["proposed", "active"]
types = ["plan"]

[[categories]]
name = "identity"
title = "Identity"
holds = "Accounts"
code = ["engine/hub/src/identity", "engine/hub/src/login"]

[[categories]]
name = "engine"
title = "Engine"
holds = "Plumbing"
code = ["engine/hub/src/api"]
"#;

fn small() -> Taxonomy {
    Taxonomy::parse("taxonomy.toml", SMALL).unwrap()
}

#[test]
fn a_path_is_placed_by_its_category_and_kind() {
    let t = small();
    let at = |path| t.place(path);
    assert_eq!(
        at(".ai/identity/plans/sign-in.md"),
        Some(Place {
            category: "identity",
            kind: Some("plans"),
            rest: "sign-in.md"
        })
    );
    assert_eq!(
        at(".ai/identity/plans"),
        Some(Place {
            category: "identity",
            kind: Some("plans"),
            rest: ""
        })
    );
    assert_eq!(
        at(".ai/identity/README.md"),
        Some(Place {
            category: "identity",
            kind: None,
            rest: "README.md"
        })
    );
    assert_eq!(at(".ai/identity").map(|p| p.rest), Some(""));
    assert_eq!(at(".ai/areas/ui/x.md"), None, "no category");
    assert_eq!(at(".ai/poam.md"), None, "directly in the root");
    assert_eq!(at("docs/identity/x.md"), None, "outside the root");
}

#[test]
fn own_shape_verbatim_and_owners_are_read_from_the_file() {
    let t = small();
    assert!(t.is_own_shape(".ai/rules/docs/x/rule.toml"));
    assert!(!t.is_own_shape(".ai/rulesx"));
    assert!(t.is_verbatim(".ai/engine/patterns/template/mod.rs"));
    assert!(!t.is_verbatim(".ai/engine/patterns/templates.md"));
    let owners = |folder| {
        t.owners(folder)
            .iter()
            .map(|c| c.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(owners("engine/hub/src/identity"), ["identity"]);
    assert_eq!(owners("engine/hub/src/identity/passkeys"), ["identity"]);
    assert!(owners("engine/hub/src/identityx").is_empty());
    assert!(t.split_below("engine/hub/src"));
    assert!(!t.split_below("engine/hub/src/identity"));
    assert_eq!(Taxonomy::card(".ai/identity"), ".ai/identity/README.md");
}

#[test]
fn a_taxonomy_that_names_a_folder_twice_or_not_in_kebab_case_is_refused() {
    let twice = SMALL.replace("name = \"engine\"", "name = \"identity\"");
    let problem = Taxonomy::parse("t.toml", &twice).unwrap_err();
    assert!(problem.contains("`identity` is named twice"), "{problem}");
    let shouting = SMALL.replace("name = \"engine\"", "name = \"Engine\"");
    let problem = Taxonomy::parse("t.toml", &shouting).unwrap_err();
    assert!(
        problem.contains("`Engine` is not a kebab-case"),
        "{problem}"
    );
    let half = SMALL.replace("types = [\"plan\"]", "");
    let problem = Taxonomy::parse("t.toml", &half).unwrap_err();
    assert!(
        problem.contains("statuses and kinds come together"),
        "{problem}"
    );
    assert!(Taxonomy::parse("t.toml", "root = 3").is_err());
}

/// `SMALL` with skills, `extra` lines added to its `[skills]`.
fn skilled(extra: &str) -> String {
    format!(
        "{SMALL}\n[skills]\nfolders = [\".claude/skills\", \".agents/skills\"]\n\
         per_category = \"work-on-\"\nlists = [\"plans\"]\ncurrent = [\"active\"]\nreading = [\"Read.\"]\n{extra}"
    )
}

#[test]
fn the_skills_are_read_with_the_names_and_descriptions_the_specification_allows() {
    let t = Taxonomy::parse("t.toml", &skilled("")).unwrap();
    let skills = t.skills.unwrap();
    assert_eq!(skills.of_category("identity"), "work-on-identity");
    for bad in ["Work-on", "-work", "work-", "work--on", &"a".repeat(65), ""] {
        assert!(skills::name_problem(bad).is_some(), "{bad:?}");
    }
    assert!(skills::name_problem(&"a".repeat(64)).is_none());
    assert!(skills::description_problem("").is_some());
    assert!(skills::description_problem(&"a".repeat(1025)).is_some());
    assert!(skills::description_problem(&"a".repeat(1024)).is_none());
}

#[test]
fn skills_the_specification_or_the_taxonomy_refuses_stop_the_reading() {
    let document = |name: &str, description: &str| {
        format!(
            "\n[[skills.documents]]\nname = \"{name}\"\nsource = \"a.md\"\ndescription = \"{description}\"\n"
        )
    };
    let refused = |text: String, expected: &str| {
        let problem = Taxonomy::parse("t.toml", &text).unwrap_err();
        assert!(problem.contains(expected), "{expected}\n{problem}");
    };
    refused(
        skilled(&document("Write-A-Plan", "Use it.")),
        "`Write-A-Plan` is not a skill's name",
    );
    refused(
        skilled(&document("write-a-plan", "")),
        "a description holds 1 to 1024 characters, and this one 0",
    );
    refused(
        skilled(&document("work-on-identity", "Use it.")),
        "`work-on-identity` is named twice",
    );
    refused(
        skilled("").replace("\"plans\"]\ncurrent", "\"decisions\"]\ncurrent"),
        "`decisions` is listed whole by a skill already",
    );
    refused(
        skilled("").replace("\".agents/skills\"", "\"skills\""),
        "every folder sits at the same depth",
    );
}
