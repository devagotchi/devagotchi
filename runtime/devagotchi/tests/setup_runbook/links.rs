//! Every link the plan gives the operator resolves (POA&M 247 and 249): a provider's comes from
//! its catalog entry, the runbook's own pass the catalog's link check, a hub page is one of the
//! hub's routes, an exposed input is exposed and a file exists; every secret is typed on a page
//! or at a prompt in the operator's own terminal and named in no command; every input the
//! operator fulfils has its links or says why not; every step the hub marks done is one of its
//! setup steps; and `SETUP.md`'s checklist is the plan's steps, in order.

use std::collections::BTreeSet;
use std::path::Path;

use devagotchi_providers::{Kind, Link, link_problems, of_kind, registered};
use serde_json::Value;

use super::{commands, input, inputs, placeholders, read, runbook, steps, support};

/// Every link the plan names: each step's and each ask input's, with whose it is.
fn link_refs(setup: &Value) -> Vec<(String, &Value)> {
    let mut out = Vec::new();
    for step in steps(setup) {
        for link in step["links"].as_array().into_iter().flatten() {
            out.push((format!("step {}", step["id"]), link));
        }
    }
    for input in inputs(setup) {
        for link in input["links"].as_array().into_iter().flatten() {
            out.push((format!("input {}", input["id"]), link));
        }
    }
    out
}

/// The hub's own pages: the app's routes (`ui/src/routes`, route groups left out, a page where
/// a `+page.svelte` is), the server-drawn ones (the panel's `OPS` paths in
/// `engine/hub/src/hosts/paths/model.rs`) and those Cloud Admin's buttons name
/// (`ui/src/routes/(cloud)/cloud/content.ts`, `paths`), which the commercial binary serves.
fn route_exists(route: &str) -> bool {
    let path = route.split('#').next().unwrap();
    let root = support::workspace_root();
    if ui_routes(&root.join("ui/src/routes"), "").contains(path) {
        return true;
    }
    let ops = read("engine/hub/src/hosts/paths/model.rs");
    let ops_line = ops
        .lines()
        .find(|line| line.starts_with("const OPS:"))
        .expect("the panel's paths");
    if ops_line.contains(&format!("\"{path}\"")) {
        return true;
    }
    read("ui/src/routes/(cloud)/cloud/content.ts").contains(&format!("\"{route}\""))
}

fn ui_routes(dir: &Path, prefix: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if dir.join("+page.svelte").is_file() {
        out.insert(if prefix.is_empty() {
            "/".to_string()
        } else {
            prefix.to_string()
        });
    }
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().into_string().unwrap();
        let next = if name.starts_with('(') {
            prefix.to_string()
        } else {
            format!("{prefix}/{name}")
        };
        out.extend(ui_routes(&entry.path(), &next));
    }
    out
}

#[test]
fn every_link_the_plan_gives_resolves() {
    let (setup, _, _) = runbook();
    let own = setup["links"].as_object().expect("the runbook's own links");
    for (id, link) in own {
        let link: Link = serde_json::from_value(link.clone()).expect("a link");
        let hosts: Vec<String> = registered(&link.docs).into_iter().collect();
        let problems = link_problems(id, &link, &hosts);
        assert!(problems.is_empty(), "setup.json links: {problems:?}");
    }
    for (whose, link) in link_refs(&setup) {
        assert!(
            link["label"]
                .as_str()
                .is_some_and(|label| !label.is_empty()),
            "{whose}: a label"
        );
        if let Some(route) = link["route"].as_str() {
            assert!(
                route_exists(route),
                "{whose}: {route} is no page of the hub"
            );
            continue;
        }
        let reference = link["ref"].as_str().expect("a ref or a route");
        let (scheme, rest) = reference.split_once(':').unwrap();
        match scheme {
            "catalog" => catalog_link(&setup, &whose, rest),
            "setup" => assert!(
                own.contains_key(rest),
                "{whose}: setup.json has no link {rest}"
            ),
            "input" => assert_eq!(
                input(&setup, rest)["class"],
                "exposed",
                "{whose}: only an exposed input's value is a link"
            ),
            "file" => assert!(
                support::workspace_root().join(rest).is_file(),
                "{whose}: {rest} is no file of this repository"
            ),
            other => panic!("{whose}: {other} is no kind of link"),
        }
    }
}

/// `<kind>/<id>#<link-id>`: the entry's link, or for `{input}` every entry of the kind's.
fn catalog_link(setup: &Value, whose: &str, rest: &str) {
    let (entry, link) = rest.split_once('#').expect("kind/id#link");
    let (kind, id) = entry.split_once('/').expect("kind/id");
    let kind = Kind::parse(kind).unwrap_or_else(|| panic!("{whose}: {kind} is no catalog kind"));
    let entries: Vec<_> = match id.strip_prefix('{').and_then(|id| id.strip_suffix('}')) {
        Some(from) => {
            input(setup, from);
            of_kind(kind).collect()
        }
        None => of_kind(kind).filter(|provider| provider.id == id).collect(),
    };
    assert!(
        !entries.is_empty(),
        "{whose}: no {} entry {id}",
        kind.as_str()
    );
    for provider in entries {
        assert!(
            provider.link_url(link).is_some(),
            "{whose}: {}/{} has no link {link}",
            kind.as_str(),
            provider.id
        );
    }
}

#[test]
fn every_page_a_secret_is_typed_on_is_the_hubs_and_no_command_names_one() {
    let (setup, _, _) = runbook();
    let secrets: BTreeSet<&str> = inputs(&setup)
        .into_iter()
        .filter(|input| input["secret"] == true)
        .map(|input| input["id"].as_str().unwrap())
        .collect();
    for step in steps(&setup) {
        let id = &step["id"];
        if let Some(page) = step["paste_on"].as_str() {
            assert!(route_exists(page), "{id}: {page} is no page of the hub");
        }
        let needs: Vec<&str> = step["needs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|need| secrets.contains(need))
            .collect();
        if needs.is_empty() {
            continue;
        }
        assert_eq!(
            step["kind"], "operator",
            "{id} needs {needs:?}: only the operator types it"
        );
        assert!(
            step["paste_on"].is_string() || step["operator_runs"].is_string(),
            "{id} needs {needs:?}: it says the page, or the prompt in the operator's terminal"
        );
    }
    for command in commands(&setup) {
        for name in placeholders(&command) {
            assert!(!secrets.contains(name), "{command} names the secret {name}");
        }
    }
}

#[test]
fn every_input_the_operator_fulfils_has_a_link_or_says_why_not() {
    let (setup, _, _) = runbook();
    for input in inputs(&setup) {
        let id = input["id"].as_str().unwrap();
        match input["class"].as_str().unwrap() {
            "ask" => assert!(
                input["links"].is_array() || input["no_link"].is_string(),
                "{id}: where the operator looks it up, or why no link helps"
            ),
            "page" | "exposed" => {
                let fulfilled = steps(&setup).into_iter().any(|step| {
                    step["kind"] == "operator"
                        && step["needs"]
                            .as_array()
                            .is_some_and(|needs| needs.contains(&Value::from(id)))
                        && (step["links"].is_array() || step["no_link"].is_string())
                });
                assert!(fulfilled, "{id}: an operator step with its links needs it");
            }
            _ => {}
        }
    }
}

#[test]
fn every_step_the_hub_marks_done_is_one_of_its_setup_steps() {
    let (setup, _, _) = runbook();
    let model = read("engine/hub/src/tenancy/service/model.rs");
    let body = model
        .split("pub enum SetupStepId {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("the hub's setup steps");
    let ids: BTreeSet<String> = body
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//") && line.ends_with(','))
        .map(|variant| snake(variant.trim_end_matches(',')))
        .collect();
    assert!(
        ids.contains("ownership") && ids.contains("sign_up"),
        "{ids:?}"
    );
    for step in steps(&setup) {
        if let Some(id) = step["hub_setup"].as_str() {
            assert!(
                ids.contains(id),
                "{}: {id} is no setup step of the hub",
                step["id"]
            );
        }
    }
}

fn snake(variant: &str) -> String {
    let mut out = String::new();
    for (index, c) in variant.chars().enumerate() {
        if c.is_ascii_uppercase() && index > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[test]
fn the_checklist_in_the_prose_is_the_plan_in_order() {
    let (setup, prose, _) = runbook();
    let prose = prose.replace("\r\n", "\n");
    let section = prose
        .split("## The checklist\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("SETUP.md has a checklist");
    let listed: Vec<&str> = section
        .lines()
        .filter(|line| {
            line.split_once(". ")
                .is_some_and(|(n, _)| n.parse::<u32>().is_ok())
        })
        .take_while(|line| line.contains("(`"))
        .collect();
    let wanted: Vec<String> = steps(&setup)
        .into_iter()
        .enumerate()
        .map(|(index, step)| {
            let optional = if step["optional"] == true {
                ", optional"
            } else {
                ""
            };
            let when = step["when"]
                .as_str()
                .map(|when| format!(", when {when}"))
                .unwrap_or_default();
            format!(
                "{}. {} (`{}`, {}{optional}{when})",
                index + 1,
                step["title"].as_str().unwrap(),
                step["id"].as_str().unwrap(),
                step["kind"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        listed, wanted,
        "SETUP.md's checklist is setup.json's steps, in order"
    );
}

#[test]
fn the_connect_skill_sends_an_ai_asked_to_set_up_a_server_to_the_runbook() {
    let skill = read("plugins/devagotchi/skills/connect/SKILL.md");
    for wanted in ["deploy/SETUP.md", "deploy/setup.json"] {
        assert!(skill.contains(wanted), "the connect skill names {wanted}");
    }
}
