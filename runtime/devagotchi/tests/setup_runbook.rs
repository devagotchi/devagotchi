//! The runbook an AI follows to set up a server (`deploy/setup.json`, `deploy/SETUP.md`;
//! `.ai/deployment/plans/ai-operated-deployment.md`, S1) is held to the installer and to its own rules:
//! every flag it passes is one the installer takes, every placeholder is a declared input, no
//! secret is ever asked for in the conversation, and the prose names every input the data does.

mod support;

use std::collections::BTreeSet;

use serde_json::Value;

const CLASSES: [&str; 5] = ["ask", "page", "derived", "exposed", "shown-once"];

fn runbook() -> (Value, String, String) {
    let root = support::workspace_root();
    let setup: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("deploy/setup.json")).unwrap())
            .expect("deploy/setup.json reads");
    let prose = std::fs::read_to_string(root.join("deploy/SETUP.md")).unwrap();
    let installer = std::fs::read_to_string(root.join("deploy/compose/install.sh")).unwrap();
    (setup, prose, installer)
}

fn inputs(setup: &Value) -> Vec<&Value> {
    setup["inputs"].as_array().expect("inputs").iter().collect()
}

/// Every string a step runs, checks or hands the operator.
fn commands(setup: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for step in setup["steps"].as_array().expect("steps") {
        for key in ["run", "check", "operator_runs"] {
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
fn every_input_has_a_class_and_no_secret_is_asked_in_the_conversation() {
    let (setup, _, _) = runbook();
    assert_eq!(setup["schema"], "devagotchi.setup/v1");
    let mut ids = BTreeSet::new();
    for input in inputs(&setup) {
        let id = input["id"].as_str().expect("an id");
        assert!(ids.insert(id), "{id} twice");
        let class = input["class"].as_str().expect("a class");
        assert!(CLASSES.contains(&class), "{id}: {class}");
        let secret = ["password", "token", "secret", "key", "code"]
            .iter()
            .any(|word| id.contains(word));
        if secret {
            assert_ne!(
                class, "ask",
                "{id} is a secret: never asked in the conversation"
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
    for step in setup["steps"].as_array().unwrap() {
        for need in step["needs"].as_array().into_iter().flatten() {
            assert!(
                ids.contains(need.as_str().unwrap()),
                "{}: {need}",
                step["id"]
            );
        }
    }
    for command in commands(&setup) {
        let mut rest = command.as_str();
        while let Some(open) = rest.find('{') {
            let after = &rest[open + 1..];
            let close = after.find('}').expect("a closed placeholder");
            let name = &after[..close];
            assert!(ids.contains(name), "{command}: {{{name}}} is no input");
            rest = &after[close + 1..];
        }
    }
}

#[test]
fn every_installer_flag_the_runbook_passes_is_one_the_installer_takes() {
    let (setup, prose, installer) = runbook();
    let mut flags = BTreeSet::new();
    for command in commands(&setup)
        .iter()
        .filter(|command| command.starts_with("install.sh"))
    {
        for word in command.split_whitespace() {
            if word.starts_with("--") {
                flags.insert(word.to_string());
            }
        }
    }
    assert!(
        flags.contains("--domain") && flags.contains("--track"),
        "{flags:?}"
    );
    for flag in &flags {
        assert!(
            installer.contains(&format!("    {flag})")),
            "install.sh takes no {flag}"
        );
        assert!(
            prose.contains(flag.as_str()),
            "SETUP.md does not say {flag}"
        );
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
        assert!(
            prose.contains(&format!("`{id}`")),
            "SETUP.md does not name {id}"
        );
    }
}
