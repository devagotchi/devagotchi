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
/// baseline, regenerates; and each folder card's generated block and the categories block of
/// `.ai/README.md`, which a document's front matter, a decision's categories or a new category
/// regenerates (ADR 0025 point 9, ADR 0034).
#[test]
fn the_map_is_current() {
    let pages = devagotchi_bebop::map::pages(&workspace())
        .unwrap_or_else(|broken| panic!("bebop stopped:\n  {}", broken.0.join("\n  ")));
    assert!(
        pages
            .iter()
            .any(|page| page.path == devagotchi_bebop::map::PAGE)
            && pages.iter().any(|page| page.path == ".ai/README.md")
            && pages.iter().any(|page| page.path == ".ai/ui/README.md"),
        "the map, the index and the cards are all generated"
    );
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
