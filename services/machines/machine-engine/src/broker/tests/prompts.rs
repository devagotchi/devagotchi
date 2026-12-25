//! A program waiting at a prompt, on a real broker: `operation_wait` answers when it waits,
//! `operation_get` and `operation_list` say so with the prompt, and the answer typed in goes on.
//! A CLI sign-in's page and code, in its output, are offered in the view (parity C8).

use super::*;

/// A shell line that asks `Continue? [y/N] ` (no line end) and prints what it read.
fn asks() -> (PathBuf, Vec<String>) {
    #[cfg(unix)]
    return shell(&[
        "printf 'Continue? [y/N] ';",
        "read answer;",
        "echo got-$answer",
    ]);
    #[cfg(windows)]
    return shell(&[
        "set",
        "/p",
        "answer=Continue? [y/N] ",
        "&",
        "echo",
        "got-it",
    ]);
}

#[tokio::test]
async fn a_wait_answers_when_the_program_waits_at_its_prompt() {
    let directory = tempfile::tempdir().unwrap();
    let (program, args) = asks();
    let broker = open_broker(&directory, &[&program]);
    let owner = Caller {
        account: "local".into(),
        client: "conversation-a".into(),
    };
    let id = broker
        .start(StartInput {
            idempotency_key: "asks".into(),
            executable: program.display().to_string(),
            args,
            command: None,
            shell: None,
            cwd: None,
            deadline_ms: 60_000,
            interactive: Some(InteractiveInput {
                mode: InputMode::Pipe,
                cols: 80,
                rows: 24,
            }),
            combined_output: false,
            caller: Some(owner.clone()),
        })
        .unwrap()
        .operation
        .operation_id;
    // No output_after: before prompts counted, this wait held until the program ended.
    let waited = broker.wait(wait_for(&id, None, MAX_WAIT_MS)).await.unwrap();
    assert!(
        matches!(waited.state, OperationState::Running),
        "{waited:?}"
    );
    let prompt = waited
        .interactive
        .as_ref()
        .and_then(|i| i.awaiting_input.clone());
    assert_eq!(prompt.as_deref(), Some("Continue? [y/N]"), "{waited:?}");
    let got = broker.get(&id, Some(&owner)).unwrap();
    assert_eq!(got.interactive.unwrap().awaiting_input, prompt);
    let listed = broker
        .list(ListInput {
            offset: 0,
            limit: 10,
            scope: None,
            caller: Some(owner.clone()),
        })
        .unwrap();
    assert_eq!(listed.operations[0].awaiting_input, prompt);
    broker
        .input(SendInput {
            operation_id: id.clone(),
            text: Some("y".into()),
            // The end of input too: cmd.exe's `set /p` on a pipe returns only then.
            keys: vec![Key::Enter, Key::CtrlD],
            take_over: false,
            caller: Some(owner.clone()),
        })
        .await
        .unwrap();
    let settled = settle(&broker, &id).await;
    assert!(
        matches!(settled.state, OperationState::Succeeded),
        "{settled:?}"
    );
    assert_eq!(
        settled.interactive.unwrap().awaiting_input,
        None,
        "an ended program waits for nothing"
    );
    assert!(output_text(&broker, &id).contains("got-"));
}

#[tokio::test]
async fn a_program_that_is_not_interactive_never_waits_at_a_prompt() {
    let directory = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let (program, args) = shell(&["printf 'Continue? [y/N] ';", "sleep 2"]);
    #[cfg(windows)]
    let (program, args) = shell(&[
        "set",
        "/p",
        "x=Continue? [y/N] ",
        "<nul",
        "&",
        &system32("PING.EXE").display().to_string(),
        "-n",
        "3",
        "127.0.0.1",
        ">nul",
    ]);
    let broker = open_broker(&directory, &[&program]);
    let id = start(&broker, "plain", &program, args, 20_000);
    // It printed a prompt's shape and went quiet, but nobody can type into it.
    let waited = broker.wait(wait_for(&id, None, MAX_WAIT_MS)).await.unwrap();
    assert!(
        waited.state.terminal(),
        "the wait held until it ended: {waited:?}"
    );
    assert!(waited.interactive.is_none());
}

#[tokio::test]
async fn a_cli_sign_in_offers_its_page_and_code_while_it_waits() {
    let directory = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let (program, args) = shell(&[
        "printf '! First copy your one-time code: ABCD-1234\nOpen https://github.com/login/device to sign in\n';",
        "read x",
    ]);
    #[cfg(windows)]
    let (program, args) = shell(&[
        "echo",
        "First copy your one-time code: ABCD-1234",
        "&",
        "echo",
        "Open https://github.com/login/device to sign in",
        "&",
        "set",
        "/p",
        "x=",
    ]);
    let broker = open_broker(&directory, &[&program]);
    let owner = Caller {
        account: "local".into(),
        client: "conversation-a".into(),
    };
    let id = broker
        .start(StartInput {
            idempotency_key: "sign-in".into(),
            executable: program.display().to_string(),
            args,
            command: None,
            shell: None,
            cwd: None,
            deadline_ms: 60_000,
            interactive: Some(InteractiveInput {
                mode: InputMode::Pipe,
                cols: 80,
                rows: 24,
            }),
            combined_output: false,
            caller: Some(owner.clone()),
        })
        .unwrap()
        .operation
        .operation_id;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let links = loop {
        let got = broker.get(&id, Some(&owner)).unwrap();
        let links = got.interactive.map(|i| i.links).unwrap_or_default();
        if !links.is_empty() || std::time::Instant::now() > deadline {
            break links;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    };
    assert_eq!(
        links,
        [devagotchi_contracts::OfferedLink {
            url: "https://github.com/login/device".into(),
            code: Some("ABCD-1234".into()),
            local: false,
        }]
    );
    broker
        .input(SendInput {
            operation_id: id.clone(),
            text: None,
            keys: vec![Key::Enter, Key::CtrlD],
            take_over: false,
            caller: Some(owner.clone()),
        })
        .await
        .unwrap();
    let settled = settle(&broker, &id).await;
    assert!(settled.state.terminal(), "{settled:?}");
    assert!(
        settled.interactive.unwrap().links.is_empty(),
        "an ended program offers nothing"
    );
}
