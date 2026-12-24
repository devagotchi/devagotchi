//! The runbook an AI follows to set up a server (`deploy/setup.json`, `deploy/SETUP.md`;
//! `.ai/deployment/plans/ai-operated-deployment.md`, S1, S16 and S17) is held to its schema
//! (`deploy/setup.schema.json`), to the installer and to its own rules (`plan`), every link it
//! gives the operator to the provider catalog and the hub's own pages (`links`), each hub page to
//! what its form takes (`pages`), the VM made
//! for it to what the install needs (`vm`), and who the run signs in to the server as (`sign_in`).

#[path = "../support/mod.rs"]
mod support;

mod links;
mod pages;
mod plan;
mod sign_in;
mod vm;

use serde_json::Value;

fn read(path: &str) -> String {
    std::fs::read_to_string(support::workspace_root().join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn runbook() -> (Value, String, String) {
    let setup: Value = serde_json::from_str(&read("deploy/setup.json")).expect("setup.json reads");
    (
        setup,
        read("deploy/SETUP.md"),
        read("deploy/compose/install.sh"),
    )
}

fn inputs(setup: &Value) -> Vec<&Value> {
    setup["inputs"].as_array().expect("inputs").iter().collect()
}

fn steps(setup: &Value) -> Vec<&Value> {
    setup["steps"].as_array().expect("steps").iter().collect()
}

fn input<'a>(setup: &'a Value, id: &str) -> &'a Value {
    inputs(setup)
        .into_iter()
        .find(|input| input["id"] == id)
        .unwrap_or_else(|| panic!("{id} is an input"))
}

/// A step's commands: `run` (one, or one per edition), `check` and `operator_runs`.
fn step_commands(step: &Value) -> Vec<String> {
    let mut out = Vec::new();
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
    out
}

/// Every string a step runs, checks or hands the operator, and what a check expects.
fn commands(setup: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for step in steps(setup) {
        out.extend(step_commands(step));
        if let Some(expect) = step["expect"].as_str() {
            out.push(expect.to_string());
        }
    }
    out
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
