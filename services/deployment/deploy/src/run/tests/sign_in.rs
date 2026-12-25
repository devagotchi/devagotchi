//! Who the run signs in as: the server says it (a step `produces` it), the plan branches on it
//! (`when`), and signed in as root the run asks for the admin, proves the admin's own login
//! (`signs_in_as`) and signs in as the admin from then on; a failure says the plan's words.

use std::{path::PathBuf, sync::Arc};

use super::{report, state};
use crate::plan::{Plan, command::SUDO_CHECK, links::ProviderCatalog};
use crate::run::{
    Begun, Ended, Run,
    inputs::Outcome,
    model::{Act, Driver, RunState, StepState},
};

/// The runbook's sign-in steps, small: the questions, the server's answer, a fix of the
/// operator's when sudo asks a password, the admin's name, its proof, root's login closed, and a
/// last step as root.
const PLAN: &str = r#"{"schema": "devagotchi.setup/v1",
  "inputs": [
    {"id": "server", "class": "ask"}, {"id": "ssh_user", "class": "ask"},
    {"id": "login", "class": "derived", "line": "login=",
     "choices": ["root", "sudo", "sudo_password", "no_sudo"]},
    {"id": "server_os", "class": "derived", "line": "os="},
    {"id": "admin_user", "class": "ask", "when": "login == root", "pattern": "^[a-z][a-z0-9_-]{0,31}$"}
  ],
  "steps": [
    {"id": "ask", "kind": "operator", "title": "Ask", "needs": ["server", "ssh_user"]},
    {"id": "who", "kind": "ai", "title": "Who", "where": "server", "run": "bash admin.sh who",
     "produces": ["login", "server_os"], "do": "Signs in as {ssh_user}."},
    {"id": "fix", "kind": "operator", "title": "Fix sudo", "when": "login == sudo_password",
     "no_link": "x", "check": "sudo -n true && echo sudo=ok", "check_where": "server", "expect": "sudo=ok"},
    {"id": "name", "kind": "operator", "title": "Name", "when": "login == root", "needs": ["admin_user"],
     "no_link": "x", "do": "Your admin is {admin_user}."},
    {"id": "prove", "kind": "ai", "title": "Prove", "when": "login == root", "where": "server",
     "signs_in_as": "admin_user", "run": "sudo -n true",
     "if_it_fails": "Nothing about root changed; {admin_user} did not sign in."},
    {"id": "close", "kind": "ai", "title": "Close", "when": "login == root", "where": "server",
     "as": "root", "run": "bash admin.sh close-root --user {admin_user}"},
    {"id": "last", "kind": "ai", "title": "Last", "where": "server", "as": "root", "run": "true"}
  ]}"#;

/// The run past its questions, the plan approved, signed in as `user`.
fn signed_in_as(user: &str) -> Run {
    let driver = Driver {
        client: "a-client".to_string(),
        client_title: None,
        client_version: "1".to_string(),
        model: None,
        renders_views: false,
        seen_at: 0,
    };
    let mut run = Run::new(
        "r1".to_string(),
        Plan::read(PLAN).unwrap(),
        driver,
        "record.jsonl".to_string(),
        1,
        Arc::new(ProviderCatalog),
        PathBuf::from("/runs/r1/upload"),
    );
    let answers = [("server", "203.0.113.5"), ("ssh_user", user)];
    run.report(&report("ask", Outcome::Done, &answers), 2)
        .unwrap();
    run.act(Act::Confirm, Some("ask"), "page", 3).unwrap();
    run.act(Act::ApprovePlan, None, "page", 3).unwrap();
    run
}

/// Run step `id`, its last command printing `output` and ending with `code`.
fn ran(run: &mut Run, id: &str, output: &str, code: i32) -> Vec<crate::plan::command::Command> {
    let Begun::Commands(commands) = run.begin(id, 10).unwrap() else {
        panic!("{id} runs")
    };
    let last = commands.len() - 1;
    for n in 0..last {
        run.command_ended(id, n, Ended::Exited(0), 11);
    }
    run.output(id, last, output, 12);
    run.command_ended(id, last, Ended::Exited(code), 13);
    commands
}

const ROOT: &str = "user=root\nos=ubuntu 26.04 (Ubuntu 26.04.1 LTS)\nlogin=root\n";

#[test]
fn a_user_whose_sudo_asks_no_password_skips_every_root_step_and_goes_straight_on() {
    let mut run = signed_in_as("helper");
    ran(
        &mut run,
        "who",
        "os=ubuntu 26.04 (Ubuntu 26.04.1 LTS)\nlogin=sudo\n",
        0,
    );
    assert_eq!(run.inputs.get("login").map(String::as_str), Some("sudo"));
    assert_eq!(
        run.inputs.get("server_os").map(String::as_str),
        Some("ubuntu 26.04 (Ubuntu 26.04.1 LTS)")
    );
    for id in ["fix", "name", "prove", "close"] {
        assert_eq!(state(&run, id), StepState::Skipped, "{id}");
    }
    assert_eq!(state(&run, "last"), StepState::Next);
    let Begun::Commands(commands) = run.begin("last", 20).unwrap() else {
        panic!("last runs")
    };
    assert_eq!(commands[0].label, SUDO_CHECK, "root through sudo -n");
    assert!(commands[1].args.contains(&"helper@203.0.113.5".to_string()));
}

#[test]
fn signed_in_as_root_the_run_makes_the_admin_proves_its_login_then_signs_in_as_it() {
    let mut run = signed_in_as("root");
    ran(&mut run, "who", ROOT, 0);
    assert_eq!(state(&run, "fix"), StepState::Skipped);
    assert_eq!(state(&run, "name"), StepState::AwaitingOperator);
    let refused = run
        .report(
            &report("name", Outcome::Done, &[("admin_user", "Alice")]),
            14,
        )
        .unwrap_err();
    assert_eq!(
        refused.code, "deploy_input_invalid",
        "the usual Linux rules: lowercase"
    );
    run.report(
        &report("name", Outcome::Done, &[("admin_user", "alice")]),
        15,
    )
    .unwrap();
    run.act(Act::Confirm, Some("name"), "page", 16).unwrap();
    let view = run.view();
    let name = view.steps.iter().find(|s| s.id == "name").unwrap();
    assert_eq!(name.what.as_deref(), Some("Your admin is alice."));
    // The proof signs in as the admin, as itself: no sudo check before it, root untouched.
    let proof = ran(&mut run, "prove", "", 0);
    assert_eq!(proof.len(), 1);
    assert!(proof[0].args.contains(&"alice@203.0.113.5".to_string()));
    assert_eq!(state(&run, "prove"), StepState::Done);
    assert_eq!(
        run.inputs.get("ssh_user").map(String::as_str),
        Some("alice")
    );
    assert!(
        run.view()
            .events
            .iter()
            .any(|e| e.words.contains("every step signs in as alice")),
        "the switch is said"
    );
    // Every later step signs in as the admin, and asks sudo for root.
    let Begun::Commands(close) = run.begin("close", 20).unwrap() else {
        panic!("close runs")
    };
    assert_eq!(close[0].label, SUDO_CHECK);
    assert!(close[1].args.contains(&"alice@203.0.113.5".to_string()));
    assert!(
        close[1]
            .args
            .last()
            .unwrap()
            .contains("close-root --user alice")
    );
}

#[test]
fn a_failed_admin_login_holds_the_run_with_the_plans_words_and_root_stays_the_login() {
    let mut run = signed_in_as("root");
    ran(&mut run, "who", ROOT, 0);
    run.report(
        &report("name", Outcome::Done, &[("admin_user", "alice")]),
        15,
    )
    .unwrap();
    run.act(Act::Confirm, Some("name"), "page", 16).unwrap();
    ran(
        &mut run,
        "prove",
        "alice@203.0.113.5: Permission denied (publickey).\n",
        255,
    );
    let view = run.view();
    assert_eq!(view.state, RunState::Failed);
    let prove = view.steps.iter().find(|s| s.id == "prove").unwrap();
    assert!(
        prove
            .reason
            .as_deref()
            .unwrap()
            .contains("Permission denied"),
        "{prove:?}"
    );
    assert_eq!(
        prove.next.as_deref(),
        Some("Nothing about root changed; alice did not sign in.")
    );
    assert_eq!(run.inputs.get("ssh_user").map(String::as_str), Some("root"));
    assert_eq!(
        state(&run, "close"),
        StepState::Waiting,
        "root's login is not closed"
    );
    assert_eq!(
        run.begin("close", 20).unwrap_err().code,
        "deploy_run_failed"
    );
}

#[test]
fn a_user_whose_sudo_asks_a_password_gets_the_operators_fix_and_its_check() {
    let mut run = signed_in_as("asker");
    ran(
        &mut run,
        "who",
        "login=sudo_password\nos=debian 13 (Debian 13)\n",
        0,
    );
    assert_eq!(state(&run, "fix"), StepState::AwaitingOperator);
    assert_eq!(
        run.begin("fix", 14).unwrap_err().code,
        "deploy_step_operators"
    );
    run.act(Act::Confirm, Some("fix"), "page", 15).unwrap();
    ran(&mut run, "fix", "sudo=ok\n", 0);
    assert_eq!(state(&run, "fix"), StepState::Done);
    assert_eq!(state(&run, "name"), StepState::Skipped);
    assert_eq!(state(&run, "last"), StepState::Next);
}

#[test]
fn what_the_server_says_is_never_the_ais_to_say() {
    let driver = signed_in_as("root").driver.clone();
    let mut run = Run::new(
        "r2".to_string(),
        Plan::read(PLAN).unwrap(),
        driver,
        "record.jsonl".to_string(),
        1,
        Arc::new(ProviderCatalog),
        PathBuf::from("/runs/r2/upload"),
    );
    let answers = [
        ("server", "203.0.113.5"),
        ("ssh_user", "root"),
        ("login", "sudo"),
    ];
    let refused = run
        .report(&report("ask", Outcome::Done, &answers), 2)
        .unwrap_err();
    assert_eq!(refused.code, "deploy_input_produced");
}

#[test]
fn a_step_that_does_not_say_what_it_produces_or_says_what_the_plan_cannot_follow_fails() {
    let mut run = signed_in_as("root");
    ran(&mut run, "who", "os=ubuntu 26.04\n", 0);
    let view = run.view();
    assert_eq!(view.state, RunState::Failed);
    let who = view.steps.iter().find(|s| s.id == "who").unwrap();
    assert!(who.reason.as_deref().unwrap().contains("login="), "{who:?}");
    run.act(Act::Retry, Some("who"), "page", 20).unwrap();
    ran(&mut run, "who", "login=maybe\nos=x\n", 0);
    let view = run.view();
    let who = view.steps.iter().find(|s| s.id == "who").unwrap();
    assert!(
        who.reason.as_deref().unwrap().contains("login=maybe"),
        "{who:?}"
    );
    assert_eq!(run.inputs.get("login"), None, "nothing it said is kept");
}
