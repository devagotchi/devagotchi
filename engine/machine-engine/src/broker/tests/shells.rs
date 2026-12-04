//! Shells run for real on the OS this is built for: each one this machine has, named per call
//! or as the machine's default, with a marker only that shell prints. A shell that may be
//! absent is checked either way: run when get_config lists it, refused `shell_unavailable`
//! when it does not. Never skipped.

use super::lifecycle::account_broker;
use super::settings::{config, set_value};
use super::*;

fn command(key: &str, line: &str, shell: Option<&str>) -> StartInput {
    StartInput {
        idempotency_key: key.into(),
        executable: String::new(),
        args: vec![],
        command: Some(line.into()),
        shell: shell.map(str::to_owned),
        cwd: None,
        deadline_ms: 120_000,
        interactive: None,
        combined_output: true,
        caller: None,
    }
}

/// `line` run in `shell` (or the default): the settled operation and everything it printed.
async fn ran(
    broker: &Broker,
    key: &str,
    line: &str,
    shell: Option<&str>,
) -> (OperationView, String) {
    let id = broker
        .start(command(key, line, shell))
        .unwrap_or_else(|error| panic!("{key} in {shell:?}: {error}"))
        .operation
        .operation_id;
    let view = settle_within(broker, &id, 120).await;
    let output = output_text(broker, &id);
    assert!(
        matches!(view.state, OperationState::Succeeded),
        "{key} in {shell:?}: {view:?}\n{output}"
    );
    (view, output)
}

/// The program an operation ran, by file name without `.exe`, as the shell table names it.
fn program_name(view: &OperationView) -> String {
    let name = Path::new(&view.executable)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_ascii_lowercase();
    name.trim_end_matches(".exe").to_owned()
}

/// A shell that may be missing here: run `line` in it and check `marker` when get_config lists
/// it, and that naming it is refused `shell_unavailable` when it does not.
async fn when_present(broker: &Broker, shells: &[String], name: &str, line: &str, marker: &str) {
    if shells.iter().any(|shell| shell == name) {
        let (view, output) = ran(broker, &format!("marker-{name}"), line, Some(name)).await;
        assert_eq!(program_name(&view), name, "{view:?}");
        assert!(output.contains(marker), "{name}: {output:?}");
    } else {
        let refused = broker
            .start(command(&format!("absent-{name}"), line, Some(name)))
            .unwrap_err();
        assert_eq!(refused.code, "shell_unavailable", "{name}: {refused:?}");
        assert!(refused.message.contains(&shells.join(", ")), "{refused:?}");
    }
}

#[cfg(windows)]
#[tokio::test]
async fn each_windows_shell_runs_the_line_its_own_way() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    let shells = config(&broker).await.shells;
    assert!(shells.starts_with(&["powershell".to_owned()]), "{shells:?}");
    assert!(shells.contains(&"cmd".to_owned()), "{shells:?}");
    let edition = "$PSVersionTable.PSEdition";
    let (view, output) = ran(&broker, "powershell", edition, Some("powershell")).await;
    assert_eq!(program_name(&view), "powershell");
    assert_eq!(output.trim(), "Desktop", "{output:?}");
    // cmd reads the line as typed: the quotes kept, `&` a separator, %OS% expanded.
    let (view, output) = ran(&broker, "cmd", r#"echo "a b" & echo %OS%"#, Some("cmd")).await;
    assert_eq!(program_name(&view), "cmd");
    assert_eq!(
        view.args.last().map(String::as_str),
        Some(r#""echo "a b" & echo %OS%""#)
    );
    let lines: Vec<&str> = output.lines().map(str::trim).collect();
    assert_eq!(lines, [r#""a b""#, "Windows_NT"], "{output:?}");
    when_present(&broker, &shells, "pwsh", edition, "Core").await;
    let bash = "echo \"bash=$BASH_VERSION\"";
    when_present(&broker, &shells, "bash", bash, "bash=").await;
    if shells.contains(&"bash".to_owned()) {
        let (_, output) = ran(&broker, "bash-version", bash, Some("bash")).await;
        assert!(output.trim().len() > "bash=".len(), "{output:?}");
    }
    broker.shutdown().await;
}

/// cmd on a pseudo-console (`interactive: terminal`): its line reaches it as typed there too,
/// though that path builds the command line by hand.
#[cfg(windows)]
#[tokio::test]
async fn cmd_on_a_terminal_reads_its_line_as_typed() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    let mut input = command("terminal-cmd", r#"echo "a b" & echo %OS%"#, Some("cmd"));
    input.interactive = Some(InteractiveInput {
        mode: InputMode::Terminal,
        cols: 80,
        rows: 24,
    });
    input.combined_output = false;
    input.caller = Some(Caller {
        account: "local".into(),
        client: "conversation-a".into(),
    });
    let id = broker.start(input).unwrap().operation.operation_id;
    let view = settle_within(&broker, &id, 120).await;
    let output = output_text(&broker, &id);
    assert!(
        matches!(view.state, OperationState::Succeeded),
        "{view:?}\n{output}"
    );
    assert!(output.contains(r#""a b""#), "{output:?}");
    assert!(output.contains("Windows_NT"), "{output:?}");
    assert!(!output.contains(r#"\"a b\""#), "{output:?}");
    broker.shutdown().await;
}

#[cfg(unix)]
#[tokio::test]
async fn each_posix_shell_runs_the_line() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    let shells = config(&broker).await.shells;
    for required in ["bash", "sh"] {
        assert!(shells.contains(&required.to_owned()), "{shells:?}");
    }
    let (view, output) = ran(&broker, "sh", "echo ok", Some("sh")).await;
    assert_eq!((program_name(&view).as_str(), output.trim()), ("sh", "ok"));
    let bash = "echo \"bash=$BASH_VERSION\"";
    let (view, output) = ran(&broker, "bash", bash, Some("bash")).await;
    assert_eq!(program_name(&view), "bash");
    assert!(output.trim().len() > "bash=".len(), "{output:?}");
    let zsh = "echo \"zsh=$ZSH_VERSION\"";
    when_present(&broker, &shells, "zsh", zsh, "zsh=").await;
    if shells.contains(&"zsh".to_owned()) {
        let (_, output) = ran(&broker, "zsh-version", zsh, Some("zsh")).await;
        assert!(output.trim().len() > "zsh=".len(), "{output:?}");
    }
    for name in ["dash", "ksh", "fish"] {
        when_present(&broker, &shells, name, "echo ok", "ok").await;
    }
    broker.shutdown().await;
}

/// What a request may name: a shell of this OS, only with a command line; and a retry key
/// stays bound to the shell its command ran in.
#[tokio::test]
async fn a_shell_is_named_from_this_os_for_a_command_only() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    let shells = config(&broker).await.shells;
    let unknown = broker
        .start(command("unknown", "echo hi", Some("tcsh")))
        .unwrap_err();
    assert_eq!(unknown.code, "invalid_request", "{unknown:?}");
    let mut program = command("program", "", Some(&shells[0]));
    program.command = None;
    program.executable = test_executable().display().to_string();
    let refused = broker.start(program).unwrap_err();
    assert_eq!(refused.code, "invalid_request", "{refused:?}");
    assert!(refused.message.contains("command line only"), "{refused:?}");
    let first = command("bound", "echo hi", Some(&shells[0]));
    let id = broker.start(first.clone()).unwrap().operation.operation_id;
    settle_within(&broker, &id, 120).await;
    assert!(broker.start(first).unwrap().replayed);
    if let Some(other) = shells.get(1) {
        let moved = broker
            .start(command("bound", "echo hi", Some(other)))
            .unwrap_err();
        assert_eq!(moved.code, "idempotency_conflict", "{moved:?}");
    }
    broker.shutdown().await;
}

/// The machine's default shell: a command with no `shell` runs in it, a granted call names it
/// as its shell profile, it is saved to broker.json and read back when the broker opens again,
/// and "" returns to the OS's own.
#[tokio::test]
async fn the_machines_default_shell_runs_unnamed_commands_and_is_kept() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("broker.json");
    let mut broker_json = limited_config(&directory, &[], 4);
    broker_json.exec_policy = ExecPolicy::Account;
    std::fs::write(&file, serde_json::to_vec(&broker_json).unwrap()).unwrap();
    let state = devagotchi_ipc::private_test_state(directory.path());
    let broker = Broker::open_at(broker_json.clone(), &state, Some(file.clone())).unwrap();
    let before = config(&broker).await;
    // The last shell this machine has, which is not the OS's own default on a runner.
    let chosen = before.shells.last().unwrap().clone();
    let set = SettingValue::Text(chosen.clone());
    let view = set_value(&broker, "default_shell", set).await.unwrap();
    assert_eq!(view.default_shell, chosen);
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(saved["default_shell"], chosen.as_str());
    let (ran_in, _) = ran(&broker, "unnamed", "echo ok", None).await;
    assert_eq!(program_name(&ran_in), chosen, "{ran_in:?}");
    let (spec, _) = broker
        .normalize(&command("granted", "echo ok", None))
        .unwrap();
    let call = super::super::remote::start_call(&spec, GrantLevel::Unsandboxed).unwrap();
    assert_eq!(call.shell_profile.as_deref(), Some(chosen.as_str()));
    broker.shutdown().await;
    drop(broker);
    let reopened: BrokerConfig = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let broker = Broker::open_at(reopened, &state, Some(file.clone())).unwrap();
    assert_eq!(
        config(&broker).await.default_shell,
        chosen,
        "read back on open"
    );
    let back = SettingValue::Text(String::new());
    let view = set_value(&broker, "default_shell", back).await.unwrap();
    assert_eq!(view.default_shell, before.default_shell);
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert!(saved.get("default_shell").is_none(), "{saved}");
    broker.shutdown().await;
}
