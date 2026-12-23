//! The runbook an AI follows to set up a server (`deploy/setup.json`, `deploy/SETUP.md`;
//! `.ai/deployment/plans/ai-operated-deployment.md`, S1) is held to its schema
//! (`deploy/setup.schema.json`), to the installer and to its own rules: every flag it passes is
//! one the installer takes, every placeholder is a declared input, every command says where it
//! runs, no secret is ever asked for in the conversation, and the prose names every input the
//! data does.

mod support;

use std::collections::BTreeSet;

use serde_json::Value;

const CLASSES: [&str; 5] = ["ask", "page", "derived", "exposed", "shown-once"];

fn read(path: &str) -> String {
    std::fs::read_to_string(support::workspace_root().join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn runbook() -> (Value, String, String) {
    let setup: Value = serde_json::from_str(&read("deploy/setup.json")).expect("setup.json reads");
    (setup, read("deploy/SETUP.md"), read("deploy/compose/install.sh"))
}

fn inputs(setup: &Value) -> Vec<&Value> {
    setup["inputs"].as_array().expect("inputs").iter().collect()
}

fn steps(setup: &Value) -> Vec<&Value> {
    setup["steps"].as_array().expect("steps").iter().collect()
}

/// Every string a step runs, checks or hands the operator, and what a check expects.
fn commands(setup: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for step in steps(setup) {
        for key in ["run", "check", "operator_runs", "expect"] {
            match &step[key] {
                Value::String(text) => out.push(text.clone()),
                Value::Object(by_edition) => out.extend(
                    by_edition
                        .values()
                        .filter_map(|v| v.as_str().map(str::to_string)),
                ),
                _ => {}
            }
        }
    }
    out
}

#[test]
fn the_plan_follows_its_schema() {
    let (setup, _, _) = runbook();
    let schema: Value =
        serde_json::from_str(&read("deploy/setup.schema.json")).expect("the schema reads");
    let validator = jsonschema::options()
        .offline()
        .build(&schema)
        .expect("deploy/setup.schema.json compiles");
    let errors: Vec<String> = validator
        .iter_errors(&setup)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "setup.json against its schema:\n{}",
        errors.join("\n")
    );
    // The schema refuses what the plan must never hold, not only what it holds today.
    let refused = |step: Value| {
        let mut plan = setup.clone();
        plan["steps"] = Value::Array(vec![step]);
        !validator.is_valid(&plan)
    };
    let run = serde_json::json!({"id": "x", "kind": "ai", "title": "x", "run": "true"});
    assert!(refused(run), "a run without where");
    let check = serde_json::json!({"id": "x", "kind": "check", "title": "x", "check": "true"});
    assert!(refused(check), "a check without check_where");
    let bare = serde_json::json!({"id": "x", "kind": "operator", "title": "x"});
    assert!(refused(bare), "an operator step with no link and no reason");
}

#[test]
fn every_step_says_who_does_it_and_depends_only_on_steps_before_it() {
    let (setup, _, _) = runbook();
    let mut seen = BTreeSet::new();
    for step in steps(&setup) {
        let id = step["id"].as_str().expect("an id");
        for before in step["depends_on"].as_array().into_iter().flatten() {
            let before = before.as_str().unwrap();
            assert!(seen.contains(before), "{id} depends on {before}, not before it");
        }
        assert!(seen.insert(id), "{id} twice");
        if step["run"].is_string() || step["run"].is_object() {
            assert!(
                matches!(step["where"].as_str(), Some("here" | "server")),
                "{id}: a run says where it runs"
            );
            let runs = match &step["run"] {
                Value::String(text) => vec![text.as_str()],
                Value::Object(by_edition) => by_edition.values().filter_map(Value::as_str).collect(),
                _ => unreachable!(),
            };
            for run in runs {
                assert!(
                    !run.trim_start().starts_with("ssh "),
                    "{id}: `where` says server; the run is the command itself"
                );
            }
        }
        if let Some(check) = step["check"].as_str() {
            assert!(
                step["check_where"].is_string(),
                "{id}: `{check}` says where it runs"
            );
        }
    }
}

#[test]
fn every_input_has_a_class_and_no_secret_is_asked_in_the_conversation() {
    let (setup, _, _) = runbook();
    let mut ids = BTreeSet::new();
    for input in inputs(&setup) {
        let id = input["id"].as_str().expect("an id");
        assert!(ids.insert(id), "{id} twice");
        let class = input["class"].as_str().expect("a class");
        assert!(CLASSES.contains(&class), "{id}: {class}");
        let secret = ["password", "token", "secret", "key", "code", "account", "sign_in"]
            .iter()
            .any(|word| id.contains(word));
        if secret {
            assert_ne!(class, "ask", "{id} is a secret: never asked in the conversation");
            assert_eq!(input["secret"], true, "{id} is marked secret");
        }
        if input["secret"] == true {
            assert!(
                ["page", "shown-once"].contains(&class),
                "{id} is secret: typed by the operator, never through the AI"
            );
        }
    }
    for wanted in ["domain", "server", "ssh_user", "edition"] {
        let input = inputs(&setup)
            .into_iter()
            .find(|input| input["id"] == wanted)
            .unwrap_or_else(|| panic!("{wanted} is an input"));
        assert_eq!(input["class"], "ask", "{wanted} is the operator's to state");
    }
}

#[test]
fn every_step_needs_declared_inputs_and_every_placeholder_is_one() {
    let (setup, _, _) = runbook();
    let ids: BTreeSet<String> = inputs(&setup)
        .into_iter()
        .map(|input| input["id"].as_str().unwrap().to_string())
        .collect();
    for step in steps(&setup) {
        for need in step["needs"].as_array().into_iter().flatten() {
            assert!(ids.contains(need.as_str().unwrap()), "{}: {need}", step["id"]);
        }
    }
    for command in commands(&setup) {
        for name in placeholders(&command) {
            assert!(ids.contains(name), "{command}: {{{name}}} is no input");
        }
    }
}

/// The `{name}`s of a command.
fn placeholders(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let close = after.find('}').expect("a closed placeholder");
        out.push(&after[..close]);
        rest = &after[close + 1..];
    }
    out
}

#[test]
fn every_installer_flag_the_runbook_passes_is_one_the_installer_takes() {
    let (setup, prose, installer) = runbook();
    let mut flags = BTreeSet::new();
    for command in commands(&setup)
        .iter()
        .filter(|command| command.split_whitespace().any(|word| word == "install.sh"))
    {
        for word in command.split_whitespace() {
            if word.starts_with("--") {
                flags.insert(word.to_string());
            }
        }
    }
    assert!(flags.contains("--domain") && flags.contains("--track"), "{flags:?}");
    for flag in &flags {
        assert!(
            installer.contains(&format!("    {flag})")),
            "install.sh takes no {flag}"
        );
        assert!(prose.contains(flag.as_str()), "SETUP.md does not say {flag}");
    }
}

#[test]
fn the_installer_prints_each_line_the_runbook_reads() {
    let (setup, prose, installer) = runbook();
    for input in inputs(&setup) {
        let Some(line) = input["line"].as_str() else {
            continue;
        };
        assert!(
            installer.contains(&format!("printf '\\n{line}%s")),
            "install.sh prints no `{line}` line"
        );
        assert!(
            prose.contains(&format!("`{line}<link>`")),
            "SETUP.md does not say {line}"
        );
    }
}

#[test]
fn the_prose_names_every_input_the_data_does() {
    let (setup, prose, _) = runbook();
    for input in inputs(&setup) {
        let id = input["id"].as_str().unwrap();
        assert!(prose.contains(&format!("`{id}`")), "SETUP.md does not name {id}");
    }
}
