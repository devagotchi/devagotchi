//! bebop on this repository, in CI: every enforced rule holds on the tree (with its baseline),
//! and every rule's examples pass. These replace the layout tests that lived in
//! `runtime/devagotchi/tests/layout.rs` (the 500-line ratchet and one home per module).

use std::path::{Path, PathBuf};

use devagotchi_bebop::checks::{self, Selection, Workspace, examples};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn workspace() -> Workspace {
    Workspace::load(&repository())
        .unwrap_or_else(|broken| panic!("the rules do not load:\n  {}", broken.0.join("\n  ")))
}

#[test]
fn the_workspace_keeps_every_enforced_rule() {
    let workspace = workspace();
    assert!(
        workspace.tree.is_file("devtool/bebop/tests/workspace.rs"),
        "the walk did not find this test: the repository root is wrong"
    );
    let enforced = workspace.rules.iter().filter(|r| r.is_enforced()).count();
    assert!(enforced >= 2, "only {enforced} enforced rules were found");
    let report = checks::check(&workspace, &Selection::All)
        .unwrap_or_else(|broken| panic!("bebop stopped:\n  {}", broken.0.join("\n  ")));
    assert!(report.is_clean(), "{}", report.text());
}

/// Every page `bebop map` writes is what it makes of the tree now: the map (`docs/map.md`),
/// which a change to a domain's files, front door, endpoints, tools or tables, or to a
/// baseline, regenerates; each folder card's generated block and the categories block of
/// `.ai/README.md`, which a document's front matter, a decision's categories or a new category
/// regenerates (ADR 0025 point 9, ADR 0034); every skill, in both skills folders (POA&M 265,
/// 266); and the crate map of `docs/architecture.md` (POA&M 264).
#[test]
fn the_map_is_current() {
    let pages = devagotchi_bebop::map::pages(&workspace())
        .unwrap_or_else(|broken| panic!("bebop stopped:\n  {}", broken.0.join("\n  ")));
    for path in [
        devagotchi_bebop::map::PAGE,
        ".ai/README.md",
        ".ai/ui/README.md",
        ".claude/skills/write-a-decision-record/SKILL.md",
        ".agents/skills/write-a-decision-record/SKILL.md",
        ".claude/skills/work-on-deployment/SKILL.md",
        ".agents/skills/work-on-deployment/SKILL.md",
        "docs/architecture.md",
    ] {
        assert!(
            pages.iter().any(|page| page.path == path),
            "{path} is not generated"
        );
    }
    let stale: Vec<&str> = pages
        .iter()
        .filter(|page| {
            let kept = std::fs::read_to_string(repository().join(&page.path))
                .unwrap_or_default()
                .replace("\r\n", "\n");
            kept != page.text
        })
        .map(|page| page.path.as_str())
        .collect();
    assert!(
        stale.is_empty(),
        "{} stale: run `cargo run -p devagotchi-bebop -- map` and commit what it writes",
        stale.join(", ")
    );
}

/// Every skill `bebop map` writes keeps the Agent Skills specification
/// (https://agentskills.io/specification): its front matter is `name` and `description` and
/// nothing else, its name is its folder's and at most 64 lowercase letters, digits and single
/// hyphens, its description 1 to 1024 characters; and its words are the same in every skills
/// folder. A category of the taxonomy has its skill.
#[test]
fn every_skill_keeps_the_specification_and_every_category_has_one() {
    use devagotchi_bebop::taxonomy::{Taxonomy, skills};
    let workspace = workspace();
    let pages = devagotchi_bebop::map::pages(&workspace)
        .unwrap_or_else(|broken| panic!("bebop stopped:\n  {}", broken.0.join("\n  ")));
    let taxonomy = Taxonomy::read(&workspace.tree, ".ai/taxonomy.toml").unwrap();
    let declared = taxonomy.skills.as_ref().expect("the taxonomy names skills");
    let skill_pages: Vec<_> = pages
        .iter()
        .filter(|page| page.path.ends_with("/SKILL.md"))
        .collect();
    assert_eq!(
        skill_pages.len(),
        (taxonomy.categories.len() + declared.documents.len()) * declared.folders.len()
    );
    for category in &taxonomy.categories {
        let name = declared.of_category(&category.name);
        for folder in &declared.folders {
            let path = format!("{folder}/{name}/SKILL.md");
            assert!(skill_pages.iter().any(|page| page.path == path), "{path}");
        }
    }
    for page in &skill_pages {
        let folder = page.path.trim_end_matches("/SKILL.md");
        let named = folder.rsplit('/').next().unwrap();
        let front = page
            .text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .map(|(front, _)| front)
            .unwrap_or_else(|| panic!("{}: no front matter", page.path));
        let lines: Vec<&str> = front.lines().collect();
        assert_eq!(lines.len(), 2, "{}: only name and description", page.path);
        let name = lines[0].strip_prefix("name: ").expect("name first");
        assert_eq!(name, named, "{}: the name is its folder's", page.path);
        assert_eq!(skills::name_problem(name), None, "{}", page.path);
        let quoted = lines[1]
            .strip_prefix("description: \"")
            .and_then(|rest| rest.strip_suffix('"'))
            .expect("description second, quoted");
        let description = quoted.replace("\\\"", "\"").replace("\\\\", "\\");
        assert_eq!(
            skills::description_problem(&description),
            None,
            "{}",
            page.path
        );
        let first = &declared.folders[0];
        let twin = pages
            .iter()
            .find(|other| other.path == format!("{first}/{named}/SKILL.md"))
            .unwrap();
        assert_eq!(
            page.text, twin.text,
            "{}: the same in every folder",
            page.path
        );
    }
}

/// The domain template fills: every placeholder is one `bebop new domain` replaces, and the
/// front door it writes has the four sections `shape.front-door` asks for.
#[test]
fn the_domain_template_fills_every_placeholder() {
    use devagotchi_bebop::scaffold::{FILES, PLACEHOLDERS, TAXONOMY, fill};
    let text = std::fs::read_to_string(repository().join(TAXONOMY)).unwrap();
    let taxonomy = devagotchi_bebop::taxonomy::Taxonomy::parse(TAXONOMY, &text).unwrap();
    let at = taxonomy
        .template
        .expect("the taxonomy names the domain template");
    for file in FILES {
        let template = std::fs::read_to_string(repository().join(&at).join(file))
            .unwrap_or_else(|e| panic!("{at}/{file}: {e}"));
        let filled = fill(&template, "shop_items", "shop_");
        for placeholder in PLACEHOLDERS {
            assert!(!filled.contains(placeholder), "{file} keeps {placeholder}");
        }
        assert!(
            !filled.contains("__"),
            "{file} has a placeholder bebop does not fill"
        );
        if file == "mod.rs" {
            for section in [
                "//! # Owns",
                "//! # Serves",
                "//! # Settings",
                "//! # Depends on",
            ] {
                assert!(
                    filled.contains(section),
                    "the template's front door lacks {section}"
                );
            }
        }
    }
}

#[test]
fn every_rule_passes_its_examples() {
    let workspace = workspace();
    let outcomes = examples::test_examples(&workspace, None)
        .unwrap_or_else(|broken| panic!("bebop stopped:\n  {}", broken.0.join("\n  ")));
    assert_eq!(outcomes.len(), workspace.rules.len());
    let failed: Vec<String> = outcomes
        .iter()
        .filter(|o| !o.passed())
        .map(|o| format!("{}:\n    {}", o.rule, o.problems.join("\n    ")))
        .collect();
    assert!(
        failed.is_empty(),
        "rule examples failed:\n  {}",
        failed.join("\n  ")
    );
}

#[test]
fn the_binary_exits_as_documented() {
    let bebop = env!("CARGO_BIN_EXE_bebop");
    let run = |args: &[&str]| {
        std::process::Command::new(bebop)
            .args(args)
            .arg("--root")
            .arg(repository())
            .output()
            .unwrap()
    };
    let clean = run(&["check", "--all", "--format", "xml"]);
    let xml = String::from_utf8_lossy(&clean.stdout);
    assert_eq!(clean.status.code(), Some(0), "{xml}");
    assert!(xml.starts_with("<bebop-report rules=\""), "{xml}");
    assert!(xml.contains("violations=\"0\""), "{xml}");
    let usage = run(&["check", "--format", "json"]);
    assert_eq!(usage.status.code(), Some(2));
}
