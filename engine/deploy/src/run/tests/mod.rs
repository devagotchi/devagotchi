mod sign_in;

use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

use super::{
    Begun, Ended, Run,
    inputs::{Outcome, StepReportInput},
    model::{Act, Driver, RunState, StepState, Turn},
};
use crate::plan::{Plan, links::ProviderCatalog};

/// A plan in the runbook's shape: the operator's questions, a check shown first that prints the
/// claim link, an operator's step checked after, an optional one, and a last step of the AI's.
const PLAN: &str = r#"{"schema": "devagotchi.setup/v1",
  "inputs": [
    {"id": "edition", "class": "ask", "choices": ["commercial", "self-hosted"]},
    {"id": "server", "class": "ask"}, {"id": "ssh_user", "class": "ask"},
    {"id": "domain", "class": "ask"}, {"id": "token", "class": "page", "secret": true},
    {"id": "suffix", "class": "derived", "value": "hub.{domain}"},
    {"id": "claim_url", "class": "exposed"}
  ],
  "steps": [
    {"id": "ask", "kind": "operator", "title": "Ask", "needs": ["edition", "server", "ssh_user", "domain"]},
    {"id": "install", "kind": "ai", "title": "Install", "where": "server", "show_first": true,
     "run": "install --domain {domain}", "produces": ["claim_url"], "expect": "claim_url="},
    {"id": "token", "kind": "operator", "title": "Paste the token", "check": "test -f /t && echo ok=1",
     "check_where": "server", "expect": "ok=1", "paste_on": "/cloud/settings/providers"},
    {"id": "extra", "kind": "operator", "title": "Optional", "optional": true},
    {"id": "commercial_only", "kind": "ai", "title": "Only commercial", "when": "edition == commercial",
     "where": "server", "run": "true"},
    {"id": "note", "kind": "ai", "title": "Tell them", "do": "Say it is done."}
  ]}"#;

fn run() -> Run {
    let driver = Driver {
        client: "claude-code".to_string(),
        client_title: Some("Claude Code".to_string()),
        client_version: "2.1.354".to_string(),
        model: Some("a model".to_string()),
        renders_views: false,
        seen_at: 0,
    };
    Run::new(
        "r1".to_string(),
        Plan::read(PLAN).unwrap(),
        driver,
        "record.jsonl".to_string(),
        1,
        Arc::new(ProviderCatalog),
        PathBuf::from("/runs/r1/upload"),
    )
}

fn report(step: &str, outcome: Outcome, inputs: &[(&str, &str)]) -> StepReportInput {
    StepReportInput {
        run: "r1".to_string(),
        step: step.to_string(),
        outcome,
        note: "noted".to_string(),
        inputs: inputs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn state(run: &Run, id: &str) -> StepState {
    run.view().steps.iter().find(|s| s.id == id).unwrap().state
}

const ANSWERS: &[(&str, &str)] = &[
    ("edition", "self-hosted"),
    ("server", "203.0.113.5"),
    ("ssh_user", "root"),
    ("domain", "example.com"),
];

/// The run past its questions, the operator's yes given.
fn answered() -> Run {
    let mut run = run();
    run.report(&report("ask", Outcome::Done, ANSWERS), 2)
        .unwrap();
    run.act(Act::Confirm, Some("ask"), "page", 3).unwrap();
    run.act(Act::ApprovePlan, None, "page", 3).unwrap();
    run
}

#[test]
fn nothing_runs_before_the_operator_approves_the_whole_plan_every_command_filled_in() {
    let mut run = run();
    run.report(&report("ask", Outcome::Done, ANSWERS), 2)
        .unwrap();
    run.act(Act::Confirm, Some("ask"), "page", 3).unwrap();
    let view = run.view();
    assert_eq!(view.turn, Turn::Operator);
    assert!(view.acts.contains(&Act::ApprovePlan));
    let install = view.steps.iter().find(|s| s.id == "install").unwrap();
    assert_eq!(
        install.preview.len(),
        1,
        "what it will run is shown, filled in"
    );
    assert!(
        install.preview[0].contains("install --domain example.com"),
        "{:?}",
        install.preview
    );
    assert_eq!(
        run.begin("install", 4).unwrap_err().code,
        "deploy_plan_unapproved"
    );
    assert_eq!(
        run.act(Act::Run, Some("install"), "page", 4)
            .unwrap_err()
            .code,
        "deploy_plan_unapproved",
        "not even the operator's own press runs before the plan's approval"
    );
    run.act(Act::ApprovePlan, None, "page", 5).unwrap();
    assert!(!run.view().acts.contains(&Act::ApprovePlan));
    assert!(matches!(
        run.begin("install", 6).unwrap(),
        Begun::AwaitingApproval
    ));
}

#[test]
fn the_questions_are_the_ais_to_ask_and_the_operators_to_confirm() {
    let mut run = run();
    assert_eq!(state(&run, "ask"), StepState::AwaitingOperator);
    assert_eq!(run.view().turn, Turn::Ai, "the AI asks first");
    let refused = run.act(Act::Confirm, Some("ask"), "page", 2).unwrap_err();
    assert_eq!(
        refused.code, "deploy_act_not_now",
        "nothing to confirm before the answers"
    );
    let secret = run
        .report(&report("ask", Outcome::Done, &[("token", "abc123456")]), 2)
        .unwrap_err();
    assert_eq!(secret.code, "deploy_input_secret");
    let missing = run
        .report(&report("ask", Outcome::Done, &[("server", "h")]), 2)
        .unwrap_err();
    assert_eq!(missing.code, "deploy_inputs_missing");
    run.report(&report("ask", Outcome::Done, ANSWERS), 2)
        .unwrap();
    assert_eq!(
        run.view().turn,
        Turn::Operator,
        "the operator's yes is next"
    );
    assert_eq!(
        run.inputs.get("suffix").map(String::as_str),
        Some("hub.example.com")
    );
    run.act(Act::Change, Some("ask"), "page", 3).unwrap();
    assert_eq!(
        run.view().turn,
        Turn::Ai,
        "asked to change, the AI asks again"
    );
    run.report(&report("ask", Outcome::Done, ANSWERS), 4)
        .unwrap();
    run.act(Act::Confirm, Some("ask"), "page", 5).unwrap();
    assert_eq!(state(&run, "ask"), StepState::Done);
    assert_eq!(state(&run, "install"), StepState::Next);
}

#[test]
fn a_step_shown_first_runs_only_after_the_operators_yes_and_its_output_is_checked() {
    let mut run = answered();
    assert!(matches!(
        run.begin("install", 4).unwrap(),
        Begun::AwaitingApproval
    ));
    assert_eq!(
        run.view().steps[1].commands.len(),
        1,
        "what it would run is shown"
    );
    assert_eq!(
        run.begin("install", 5).unwrap_err().code,
        "deploy_step_awaiting_approval"
    );
    let commands = run
        .act(Act::Run, Some("install"), "page", 6)
        .unwrap()
        .commands
        .expect("pressed, it runs");
    assert_eq!(commands.len(), 1);
    run.command_started("install", 0, 8);
    run.output(
        "install",
        0,
        "installing\nclaim_url=https://203.0.113.5:8443/claim#c0de\n",
        9,
    );
    assert_eq!(run.view().turn, Turn::Engine);
    run.command_ended("install", 0, Ended::Exited(0), 10);
    assert_eq!(state(&run, "install"), StepState::Done);
    let view = run.view();
    assert_eq!(
        view.claim_url.as_deref(),
        Some("https://203.0.113.5:8443/claim#c0de")
    );
    assert_eq!(view.hub.as_deref(), Some("https://203.0.113.5:8443"));
    let paste = view.steps[2].paste_on.as_ref().unwrap();
    assert_eq!(
        paste.url.as_deref(),
        Some("https://203.0.113.5:8443/cloud/settings/providers")
    );
}

#[test]
fn output_that_lacks_what_the_plan_expects_fails_the_step_and_stops_the_run() {
    let mut run = answered();
    run.begin("install", 4).unwrap();
    run.act(Act::Run, Some("install"), "page", 5).unwrap();
    run.output("install", 0, "done, but no link\n", 7);
    run.command_ended("install", 0, Ended::Exited(0), 8);
    let view = run.view();
    assert_eq!(view.state, RunState::Failed);
    assert_eq!(view.steps[1].state, StepState::Failed);
    assert!(
        view.steps[1]
            .reason
            .as_deref()
            .unwrap()
            .contains("claim_url=")
    );
    assert!(view.steps[1].next.is_some(), "it says what to do");
    assert_eq!(
        run.begin("install", 9).unwrap_err().code,
        "deploy_run_failed"
    );
    run.act(Act::Retry, Some("install"), "page", 10).unwrap();
    assert!(
        matches!(run.begin("install", 11).unwrap(), Begun::Commands(_)),
        "Try again is the yes"
    );
    assert_eq!(run.view().steps[1].attempt, 2);
}

#[test]
fn an_ssh_failure_says_so_in_plain_words() {
    let mut run = answered();
    run.begin("install", 4).unwrap();
    run.act(Act::Run, Some("install"), "page", 5).unwrap();
    run.output(
        "install",
        0,
        "ssh: connect to host 203.0.113.5 port 22: Connection refused\n",
        7,
    );
    run.command_ended("install", 0, Ended::Exited(255), 8);
    let reason = run.view().steps[1].reason.clone().unwrap();
    assert!(reason.contains("could not be reached over SSH"), "{reason}");
    assert!(reason.contains("Connection refused"), "{reason}");
}

#[test]
fn an_operators_step_is_theirs_and_its_check_runs_after_they_say_it_is_done() {
    let mut run = answered();
    run.begin("install", 4).unwrap();
    run.act(Act::Run, Some("install"), "page", 5).unwrap();
    run.output("install", 0, "claim_url=https://h/claim#c\n", 7);
    run.command_ended("install", 0, Ended::Exited(0), 8);
    assert_eq!(state(&run, "token"), StepState::AwaitingOperator);
    assert_eq!(
        run.begin("token", 9).unwrap_err().code,
        "deploy_step_operators"
    );
    assert_eq!(
        run.report(&report("token", Outcome::Done, &[]), 9)
            .unwrap_err()
            .code,
        "deploy_step_operators",
        "the AI cannot say the operator's step is done"
    );
    run.act(Act::Confirm, Some("token"), "page", 10).unwrap();
    assert_eq!(state(&run, "token"), StepState::Checking);
    let Begun::Commands(check) = run.begin("token", 11).unwrap() else {
        panic!("the check runs")
    };
    assert_eq!(check[0].label, crate::plan::command::CHECK);
    run.output("token", 0, "ok=1\n", 12);
    run.command_ended("token", 0, Ended::Exited(0), 13);
    assert_eq!(state(&run, "token"), StepState::Done);
    // The optional step is the operator's to leave out; the commercial one skips itself.
    assert_eq!(state(&run, "extra"), StepState::AwaitingOperator);
    run.act(Act::Skip, Some("extra"), "page", 14).unwrap();
    assert_eq!(state(&run, "commercial_only"), StepState::Skipped);
    assert_eq!(state(&run, "note"), StepState::Next);
    assert_eq!(
        run.finish("set up", 15).unwrap_err().code,
        "deploy_run_not_done"
    );
    run.report(&report("note", Outcome::Done, &[]), 16).unwrap();
    run.finish("set up", 17).unwrap();
    assert_eq!(run.view().state, RunState::Finished);
    assert_eq!(run.view().turn, Turn::Nobody);
}

#[test]
fn a_paused_run_takes_no_step_and_a_stopped_one_takes_nothing() {
    let mut run = answered();
    run.act(Act::Pause, None, "page", 4).unwrap();
    assert_eq!(
        run.begin("install", 5).unwrap_err().code,
        "deploy_run_paused"
    );
    run.act(Act::Resume, None, "page", 6).unwrap();
    run.begin("install", 7).unwrap();
    run.act(Act::Run, Some("install"), "page", 8).unwrap();
    let effect = run.act(Act::Stop, None, "page", 10).unwrap();
    assert!(effect.cancel, "a running command is to be stopped");
    assert_eq!(run.view().state, RunState::Stopped);
    assert_eq!(
        run.begin("install", 11).unwrap_err().code,
        "deploy_run_over"
    );
    assert_eq!(
        run.act(Act::Resume, None, "page", 12).unwrap_err().code,
        "deploy_run_over"
    );
}

#[test]
fn steps_go_in_order_and_every_change_is_an_event_in_order() {
    let mut run = answered();
    assert_eq!(
        run.begin("note", 4).unwrap_err().code,
        "deploy_step_not_next"
    );
    let view = run.view();
    let seqs: Vec<u64> = view.events.iter().map(|e| e.seq).collect();
    assert!(seqs.windows(2).all(|w| w[0] < w[1]), "{seqs:?}");
    assert!(
        view.events[0].words.contains("Claude Code (a model)"),
        "{:?}",
        view.events[0]
    );
    assert_eq!(
        run.take_unwritten().len(),
        view.events.len(),
        "every event is for the record"
    );
}

#[test]
fn the_acts_a_step_lists_are_the_ones_the_run_takes_and_no_others() {
    let acts = |run: &Run, id: &str| {
        run.view()
            .steps
            .iter()
            .find(|s| s.id == id)
            .unwrap()
            .acts
            .clone()
    };
    let mut run = run();
    assert!(
        acts(&run, "ask").is_empty(),
        "nothing to confirm before the answers"
    );
    assert_eq!(run.view().acts, [Act::Pause, Act::Stop]);
    run.report(&report("ask", Outcome::Done, ANSWERS), 2)
        .unwrap();
    assert_eq!(acts(&run, "ask"), [Act::Confirm, Act::Change]);
    assert!(
        acts(&run, "install").is_empty(),
        "a later step offers nothing yet"
    );
    run.act(Act::Confirm, Some("ask"), "page", 3).unwrap();
    assert_eq!(run.view().acts, [Act::ApprovePlan, Act::Pause, Act::Stop]);
    assert!(
        acts(&run, "install").is_empty(),
        "nothing runs before the plan's approval"
    );
    run.act(Act::ApprovePlan, None, "page", 3).unwrap();
    assert_eq!(
        acts(&run, "install"),
        [Act::Run],
        "the operator may run it themselves"
    );
    run.begin("install", 4).unwrap();
    assert_eq!(acts(&run, "install"), [Act::Run]);
    run.act(Act::Pause, None, "page", 5).unwrap();
    assert!(
        acts(&run, "install").is_empty(),
        "a paused run offers no step's act"
    );
    assert_eq!(run.view().acts, [Act::Resume, Act::Stop]);
    assert_eq!(
        run.act(Act::Run, Some("install"), "page", 6)
            .unwrap_err()
            .code,
        "deploy_run_paused",
        "and takes none"
    );
}

/// A runner that only says what it was asked to run.
struct Recorder(std::sync::Mutex<Vec<(String, usize)>>);

impl super::desk::Runner for Recorder {
    fn run(
        &self,
        _run: String,
        step: String,
        commands: Vec<crate::plan::command::Command>,
        _upload: Option<super::desk::Upload>,
    ) {
        self.0.lock().unwrap().push((step, commands.len()));
    }
}

#[tokio::test]
async fn the_operators_run_it_on_the_page_hands_the_steps_commands_to_the_runner() {
    let dir = tempfile::tempdir().unwrap();
    let desk = super::desk::Desk::new(
        dir.path(),
        Plan::read(PLAN),
        "test",
        Arc::new(ProviderCatalog),
    );
    let recorder = Arc::new(Recorder(std::sync::Mutex::new(Vec::new())));
    desk.set_runner(recorder.clone());
    let driver = run().driver.clone();
    let id = desk.start(driver).await.unwrap().run;
    desk.change(&id, |r| r.report(&report("ask", Outcome::Done, ANSWERS), 2))
        .await
        .unwrap()
        .unwrap();
    desk.act(&id, Act::Confirm, Some("ask"), "page")
        .await
        .unwrap();
    desk.act(&id, Act::ApprovePlan, None, "page").await.unwrap();
    // The AI asks to run the step shown first; it waits for the operator.
    let begun = desk
        .change(&id, |r| r.begin("install", 4))
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(begun, Begun::AwaitingApproval));
    assert!(recorder.0.lock().unwrap().is_empty());
    let view = desk
        .act(&id, Act::Run, Some("install"), "page")
        .await
        .unwrap();
    assert_eq!(*recorder.0.lock().unwrap(), [("install".to_string(), 1)]);
    let install = view.steps.iter().find(|s| s.id == "install").unwrap();
    assert_eq!(install.state, StepState::Running);
}
