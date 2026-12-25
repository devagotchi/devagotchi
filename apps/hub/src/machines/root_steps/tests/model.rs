//! What makes two asks the same step, and the shells a root step runs in.

use super::super::model::{Ask, shell};

fn asked() -> Ask {
    Ask {
        account: "acct_1".into(),
        client: "claude-code".into(),
        machine: "web-1".into(),
        generation: "g1".into(),
        command: "systemctl restart web".into(),
        shell: "/bin/sh".into(),
        cwd: "/".into(),
        timeout_ms: 60_000,
    }
}

#[test]
fn the_same_ask_is_the_same_step_and_any_change_is_another() {
    assert_eq!(asked().digest(), asked().digest());
    let changes: Vec<fn(&mut Ask)> = vec![
        |a| a.account = "acct_2".into(),
        |a| a.client = "codex".into(),
        |a| a.machine = "web-2".into(),
        |a| a.generation = "g2".into(),
        |a| a.command = "systemctl stop web".into(),
        |a| a.shell = "/bin/bash".into(),
        |a| a.cwd = "/srv".into(),
        |a| a.timeout_ms = 1,
    ];
    for (i, change) in changes.into_iter().enumerate() {
        let mut other = asked();
        change(&mut other);
        assert_ne!(other.digest(), asked().digest(), "change {i}");
    }
    assert_eq!(asked().argv(), ["/bin/sh", "-c", "systemctl restart web"]);
}

#[test]
fn a_root_step_runs_in_sh_or_bash() {
    assert_eq!(shell(None).unwrap(), "/bin/sh");
    assert_eq!(shell(Some("bash")).unwrap(), "/bin/bash");
    assert_eq!(shell(Some("zsh")).unwrap_err().code, "invalid_shell");
    assert_eq!(shell(Some("pwsh")).unwrap_err().code, "invalid_shell");
}
