//! A run that signs in with a password kept in the person's vault: the plan names it by reference,
//! the operator types it on the run's page, every command on the server signs in with it through
//! ssh's askpass (this binary), and no view, answer or record ever holds it.

use std::collections::BTreeMap;
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::test_secrets;
use crate::plan::{Plan, command, links::ProviderCatalog};
use crate::run::{
    Begun,
    desk::Desk,
    inputs::{Outcome, StepReportInput},
    model::{Act, Driver, StepState},
};
use crate::view::page::{COOKIE, Page};

const VALUE: &str = "pa55-word-typed-on-the-page";
const VM140: &str = "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD";
const HELPER: &str = "/opt/devagotchi/bin/devagotchi";

const PLAN: &str = r#"{"schema": "devagotchi.setup/v1",
  "inputs": [
    {"id": "server", "class": "ask"}, {"id": "ssh_user", "class": "ask"},
    {"id": "ssh_auth", "class": "ask", "choices": ["key", "password"]},
    {"id": "ssh_password", "class": "page", "secret": true, "when": "ssh_auth == password",
     "value": "vaultix://local/setup/servers/{server}#{server}_SSH_PASSWORD", "prompt": "Your server's SSH password."},
    {"id": "ssh_public_key", "class": "derived"}
  ],
  "steps": [
    {"id": "ask", "kind": "operator", "title": "Ask", "needs": ["server", "ssh_user", "ssh_auth"]},
    {"id": "ssh_password", "kind": "operator", "title": "Type the password", "when": "ssh_auth == password",
     "needs": ["ssh_password"]},
    {"id": "ssh_key", "kind": "ai", "title": "Your key", "where": "here", "run": "devagotchi secret ssh-key",
     "produces": ["ssh_public_key"]},
    {"id": "install_key", "kind": "ai", "title": "Install it", "where": "server", "upload": "deploy/compose",
     "run": "bash ssh_login.sh key --key {ssh_public_key}"},
    {"id": "key_login", "kind": "ai", "title": "Prove it", "where": "server", "signs_in_with": "key",
     "run": "echo key_login=$(id -un)"}
  ]}"#;

fn driver() -> Driver {
    Driver {
        client: "test-client".to_string(),
        client_title: None,
        client_version: "1".to_string(),
        model: None,
        renders_views: false,
        seen_at: 0,
    }
}

fn report(run: &str, step: &str, inputs: &[(&str, &str)]) -> StepReportInput {
    StepReportInput {
        run: run.to_string(),
        step: step.to_string(),
        outcome: Outcome::Done,
        note: "said in the chat".to_string(),
        inputs: inputs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// A desk whose vault is in `dir`, a run started on it and answered: vm140, as pat, by password.
async fn answered(dir: &std::path::Path) -> (Arc<Desk>, String) {
    crate::plan::login::use_helper(HELPER.to_string());
    let desk = Arc::new(Desk::new(
        dir,
        Plan::read(PLAN),
        "test",
        Arc::new(ProviderCatalog),
    ));
    desk.keep_secrets_in(test_secrets(&dir.join("state")));
    let run = desk.start(driver()).await.unwrap().run;
    let answers = [
        ("server", "vm140"),
        ("ssh_user", "pat"),
        ("ssh_auth", "password"),
    ];
    desk.change(&run, |r| r.report(&report(&run, "ask", &answers), 2))
        .await
        .unwrap()
        .unwrap();
    desk.act(&run, Act::Confirm, Some("ask"), "test")
        .await
        .unwrap();
    (desk, run)
}

/// Every byte of every file under `dir`, searched for `needle`.
fn anywhere(dir: &std::path::Path, needle: &str) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                anywhere(&path, needle)
            } else {
                let bytes = std::fs::read(&path).unwrap_or_default();
                bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
            }
        })
}

#[tokio::test]
async fn the_password_step_asks_by_name_and_is_done_only_once_the_value_is_in_the_vault() {
    let dir = tempfile::tempdir().unwrap();
    let (desk, run) = answered(dir.path()).await;
    let view = desk.view(&run).await.unwrap();
    let step = view.steps.iter().find(|s| s.id == "ssh_password").unwrap();
    assert_eq!(step.state, StepState::AwaitingOperator);
    let ask = step.secret.clone().unwrap();
    assert_eq!(ask.reference, VM140);
    assert_eq!(
        (ask.name.as_str(), ask.folder.as_str()),
        ("VM140_SSH_PASSWORD", "servers/vm140")
    );
    assert_eq!(ask.saved_at, None);
    assert_eq!(ask.prompt, "Your server's SSH password.");

    // Not saved yet: the operator's yes alone does not do it.
    let refused = desk
        .act(&run, Act::Confirm, Some("ssh_password"), "test")
        .await
        .unwrap_err();
    assert_eq!(refused.code, "deploy_secret_missing");
    // Only a secret the run asks for is taken.
    let other = desk
        .save_secret(
            &run,
            "vaultix://local/setup#SOMETHING_ELSE",
            zeroize::Zeroizing::new(VALUE.to_string()),
            "test",
        )
        .await
        .unwrap_err();
    assert_eq!(other.code, "deploy_secret_not_asked");

    let view = desk
        .save_secret(
            &run,
            VM140,
            zeroize::Zeroizing::new(VALUE.to_string()),
            "on the page",
        )
        .await
        .unwrap();
    let step = view.steps.iter().find(|s| s.id == "ssh_password").unwrap();
    assert_eq!(step.state, StepState::Done, "saving it does the step");
    assert!(step.secret.as_ref().unwrap().saved_at.is_some());
    assert!(
        view.events
            .iter()
            .any(|e| e.words.contains(&format!("Saved {VM140}")))
    );
    let json = serde_json::to_string(&view).unwrap();
    assert!(!json.contains(VALUE), "no answer holds the value");
    let source = desk.secrets().unwrap();
    assert_eq!(
        devagotchi_vault::source::resolve(source.as_ref(), VM140)
            .unwrap()
            .as_str(),
        VALUE
    );
    assert!(
        !anywhere(dir.path(), VALUE),
        "the record and the vault hold it sealed only"
    );
}

#[tokio::test]
async fn every_command_on_the_server_signs_in_with_the_saved_password_through_this_binary() {
    let dir = tempfile::tempdir().unwrap();
    let (desk, run) = answered(dir.path()).await;
    desk.save_secret(
        &run,
        VM140,
        zeroize::Zeroizing::new(VALUE.to_string()),
        "test",
    )
    .await
    .unwrap();
    desk.change(&run, |r| {
        r.plan_approved = true;
        r.inputs.insert(
            "ssh_public_key".to_string(),
            "ssh-ed25519 AAAAC3Nza test".to_string(),
        );
        // The key step is the AI's, here: its `devagotchi` is this very binary.
        let Ok(Begun::Commands(here)) = r.begin("ssh_key", 3) else {
            panic!("ssh_key begins")
        };
        assert_eq!(here[0].program, HELPER);
        assert_eq!(here[0].args, ["secret", "ssh-key"]);
        r.command_ended("ssh_key", 0, crate::run::Ended::Exited(0), 4);
    })
    .await
    .unwrap();
    let view = desk.view(&run).await.unwrap();
    assert_eq!(
        view.steps.iter().find(|s| s.id == "ssh_key").unwrap().state,
        StepState::Failed,
        "a step that produces a line and prints none fails"
    );

    let mut fresh = crate::run::Run::new(
        "r2".to_string(),
        Plan::read(PLAN).unwrap(),
        driver(),
        "r2.jsonl".to_string(),
        1,
        Arc::new(ProviderCatalog),
        dir.path().join("upload"),
    );
    fresh.inputs.extend(
        [
            ("server", "vm140"),
            ("ssh_user", "pat"),
            ("ssh_auth", "password"),
            ("ssh_public_key", "ssh-ed25519 AAAAC3Nza test"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string())),
    );
    fresh
        .inputs
        .insert("ssh_password".to_string(), VM140.to_string());
    let step = fresh.plan.step("install_key").unwrap().clone();
    let upload = dir.path().join("upload");
    let commands = command::commands(&step, None, &fresh.inputs, "r2", 1, Some(&upload)).unwrap();
    assert_eq!(
        commands.len(),
        4,
        "make the folder, copy, check the copy, run"
    );
    for made in &commands {
        assert_eq!(made.program, HELPER, "{}", made.label);
        assert_eq!(
            &made.args[..5],
            [
                "secret",
                "ssh",
                VM140,
                "--",
                if made.label.starts_with("Copy") {
                    "scp"
                } else {
                    "ssh"
                }
            ]
        );
        assert!(
            made.args.iter().any(|a| a == "BatchMode=no"),
            "{:?}",
            made.args
        );
        assert!(made.args.iter().any(|a| a == "NumberOfPasswordPrompts=1"));
        assert!(
            made.shown.contains(&format!("the password {VM140}")),
            "{}",
            made.shown
        );
        assert_eq!(made.password.as_deref(), Some(VM140));
        assert!(!made.args.iter().any(|a| a.contains(VALUE)));
    }
    // The proof of the key signs in with the key alone.
    let step = fresh.plan.step("key_login").unwrap().clone();
    let proof = command::commands(&step, None, &fresh.inputs, "r2", 1, None).unwrap();
    assert_eq!(proof[0].program, "ssh");
    assert!(proof[0].args.iter().any(|a| a == "BatchMode=yes"));
    assert_eq!(proof[0].password, None);
}

#[tokio::test]
async fn a_produced_line_becomes_an_input_of_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let (desk, run) = answered(dir.path()).await;
    desk.save_secret(
        &run,
        VM140,
        zeroize::Zeroizing::new(VALUE.to_string()),
        "test",
    )
    .await
    .unwrap();
    let line = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExample devagotchi";
    desk.change(&run, |r| {
        r.plan_approved = true;
        let Ok(Begun::Commands(_)) = r.begin("ssh_key", 3) else {
            panic!("ssh_key begins")
        };
        r.output(
            "ssh_key",
            0,
            &format!("ssh_key=made\nssh_public_key={line}\n"),
            4,
        );
        r.command_ended("ssh_key", 0, crate::run::Ended::Exited(0), 5);
        assert_eq!(
            r.inputs.get("ssh_public_key").map(String::as_str),
            Some(line)
        );
    })
    .await
    .unwrap();
    let view = desk.view(&run).await.unwrap();
    let install = view.steps.iter().find(|s| s.id == "install_key").unwrap();
    assert!(
        install
            .preview
            .iter()
            .any(|l| l.contains("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExample")),
        "{:?}",
        install.preview
    );
}

#[tokio::test]
async fn the_ai_asks_for_a_secret_by_name_and_the_page_field_saves_it() {
    let dir = tempfile::tempdir().unwrap();
    let (desk, run) = answered(dir.path()).await;
    let ask = desk
        .ask_secret(
            &run,
            "CLOUDFLARE_DNS_TOKEN",
            Some("providers/cloudflare"),
            "The DNS token for example.com.",
        )
        .await
        .unwrap();
    assert_eq!(ask.saved_at, None);
    let view = desk.view(&run).await.unwrap();
    assert_eq!(view.secrets.len(), 1);
    assert_eq!(view.secrets[0].name, "CLOUDFLARE_DNS_TOKEN");
    assert!(
        desk.ask_secret(&run, "lower_case", None, "x")
            .await
            .is_err()
    );

    // The page: its session and origin, then the field's value into the vault, never back out.
    let page = Page::open(desk.clone()).await.unwrap();
    let port: u16 = page.origin.rsplit(':').next().unwrap().parse().unwrap();
    let link = page.link(&run).unwrap();
    let path = link.strip_prefix(&page.origin).unwrap().to_string();
    let (_, head, _) = http(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
    )
    .await;
    let session = head
        .split_once(&format!("{COOKIE}="))
        .unwrap()
        .1
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let body = format!(
        r#"{{"reference":"vaultix://local/setup/providers/cloudflare#CLOUDFLARE_DNS_TOKEN","value":"{VALUE}"}}"#
    );
    let secret = format!("/deploy/{run}/secret");
    let (status, _, answer) = http(
        port,
        &post(port, &secret, &session, Some("https://evil.example"), &body),
    )
    .await;
    assert_eq!(status, 403, "another origin: {answer}");
    let (status, _, answer) = http(
        port,
        &post(port, &secret, "not-a-session", Some(&page.origin), &body),
    )
    .await;
    assert_eq!(status, 403, "no session: {answer}");
    let (status, _, answer) = http(
        port,
        &post(port, &secret, &session, Some(&page.origin), &body),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert!(!answer.contains(VALUE), "the answer never echoes it");
    let view: serde_json::Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(view["secrets"].as_array().unwrap().len(), 0, "answered");
    // Asked again, it is there: no field.
    let again = desk
        .ask_secret(
            &run,
            "CLOUDFLARE_DNS_TOKEN",
            Some("providers/cloudflare"),
            "again",
        )
        .await
        .unwrap();
    assert!(again.saved_at.is_some());
    assert_eq!(again.folder, "providers/cloudflare");
    assert!(desk.view(&run).await.unwrap().secrets.is_empty());
    assert!(!anywhere(dir.path(), VALUE));
}

#[test]
fn a_plan_never_puts_a_secret_on_a_command_line() {
    let base = |step: &str| {
        format!(
            r#"{{"schema": "devagotchi.setup/v1",
              "inputs": [{{"id": "server", "class": "ask"}},
                {{"id": "ssh_password", "class": "page", "secret": true, "value": "vaultix://local/setup/servers/{{server}}#{{server}}_PW"}}],
              "steps": [{step}]}}"#
        )
    };
    for (step, says) in [
        (
            r#"{"id": "a", "kind": "ai", "title": "A", "where": "server", "run": "echo {ssh_password}"}"#,
            "names a secret",
        ),
        (
            r#"{"id": "a", "kind": "ai", "title": "A", "where": "server", "run": "echo vaultix://local/setup#X"}"#,
            "names a secret",
        ),
        (
            r#"{"id": "a", "kind": "ai", "title": "A", "where": "here", "run": "true", "signs_in_with": "key"}"#,
            "signs in with",
        ),
        (
            r#"{"id": "a", "kind": "ai", "title": "A", "where": "server", "run": "true", "signs_in_with": "password"}"#,
            "signs in with",
        ),
    ] {
        let error = Plan::read(&base(step)).unwrap_err();
        assert!(error.0.contains(says), "{step}: {}", error.0);
    }
    let plain = r#"{"schema": "devagotchi.setup/v1",
      "inputs": [{"id": "pw", "class": "page", "secret": true, "value": "hunter2"}], "steps": []}"#;
    assert!(Plan::read(plain).unwrap_err().0.contains("reference"));
    let unknown = r#"{"schema": "devagotchi.setup/v1",
      "inputs": [{"id": "pw", "class": "page", "secret": true, "value": "vaultix://local/setup#{nowhere}_PW"}], "steps": []}"#;
    assert!(Plan::read(unknown).unwrap_err().0.contains("nowhere"));
}

async fn http(port: u16, request: &str) -> (u16, String, String) {
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await.unwrap();
    let answer = String::from_utf8_lossy(&answer).into_owned();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (status, head.to_string(), body.to_string())
}

fn post(port: u16, path: &str, cookie: &str, origin: Option<&str>, body: &str) -> String {
    let origin = origin
        .map(|o| format!("Origin: {o}\r\n"))
        .unwrap_or_default();
    format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: {COOKIE}={cookie}\r\n{origin}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
