//! The one binary, driven as a person would: `devagotchi start` with nothing but an
//! environment, then `devagotchi mcp` finding that broker on its own (the board: `board.rs`).
//! `mcp`'s first broker start runs on Linux, macOS and Windows, the rest of the broker's
//! journey on Linux (the others have install checks); the help tree runs everywhere.

use std::process::Command;

fn devagotchi() -> Command {
    Command::new(env!("CARGO_BIN_EXE_devagotchi"))
}

// One file per subject: the broker `mcp` starts on its own, `start` then `mcp`, and the
// clients `connect` and `setup` wire.
#[cfg(target_os = "linux")]
mod clients;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod mcp_broker;
#[cfg(target_os = "linux")]
mod start;

#[test]
fn hub_serve_without_postgres_refuses_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    for explicit in [false, true] {
        let state = dir
            .path()
            .join(if explicit { "explicit" } else { "default" });
        let config = dir.path().join("hub.json");
        let mut value = serde_json::json!({
            "listen":"127.0.0.1:8787","public_url":"http://127.0.0.1:8787",
            "auth":{"mode":"dev","tokens_file":dir.path().join("unused-tokens.json")},
            "brokers":[],"grants":[]
        });
        if explicit {
            value["storage"] = serde_json::json!({"url":format!("sqlite:{}",dir.path().join("forbidden.sqlite3").display())});
        }
        std::fs::write(&config, serde_json::to_vec(&value).unwrap()).unwrap();
        let out = devagotchi()
            .args(["hub", "serve", "--state-dir"])
            .arg(&state)
            .arg("--config")
            .arg(&config)
            .env_remove("DEVAGOTCHI_HUB_STORAGE_URL")
            .env_remove("DEVAGOTCHI_HUB_STORAGE_SCHEMA")
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("the hub keeps everything in Postgres"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!state.exists());
        assert!(!dir.path().join("forbidden.sqlite3").exists());
    }
}

#[test]
fn help_names_every_command_and_each_answers_help() {
    let out = devagotchi().arg("--help").output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for word in [
        "setup", "start", "mcp", "connect", "board", "ai", "broker", "hub", "link", "login",
        "logout", "whoami", "version",
    ] {
        assert!(
            text.contains(&format!("\n  {word}")),
            "{word} missing from:\n{text}"
        );
    }
    for command in [
        "setup", "start", "mcp", "connect", "board", "ai", "broker", "hub", "link", "login",
        "logout", "whoami",
    ] {
        let out = devagotchi().args([command, "--help"]).output().unwrap();
        assert!(
            out.status.success(),
            "{command} --help: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!out.stdout.is_empty(), "{command} --help printed nothing");
    }
    // `devagotchi <semver> (<build>)`: the build is what CI set DEVAGOTCHI_BUILD to, else `dev`.
    for flag in ["version", "--version", "-V"] {
        let out = devagotchi().arg(flag).output().unwrap();
        assert!(out.status.success());
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        let build = text
            .strip_prefix(&format!("devagotchi {} (", env!("CARGO_PKG_VERSION")))
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{flag} printed {text:?}"));
        assert!(
            !build.is_empty() && !build.contains(char::is_whitespace),
            "{flag} printed {text:?}"
        );
        // build.rs sets the same name for this test as for the binary.
        assert_eq!(build, env!("DEVAGOTCHI_BUILD"), "{flag} printed {text:?}");
    }
    let out = devagotchi().arg("nonsense").output().unwrap();
    assert_eq!(out.status.code(), Some(64));
}

#[test]
fn mcp_hub_without_an_account_answers_on_the_wire_and_refuses_bad_flags() {
    use std::io::{BufRead, BufReader, Write};
    let dir = tempfile::tempdir().unwrap();
    let out = devagotchi()
        .args(["mcp", "--hub", "--socket"])
        .env("DEVAGOTCHI_CONFIG_DIR", dir.path())
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(64),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // Not signed in: the front still serves MCP, answering each request with the reason.
    let mut front = devagotchi()
        .args(["mcp", "--hub", "https://hub.example"])
        .env("DEVAGOTCHI_CONFIG_DIR", dir.path())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = front.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
    )
    .unwrap();
    drop(stdin);
    let mut line = String::new();
    BufReader::new(front.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(reply["id"], 1);
    assert!(
        reply["error"]["message"]
            .as_str()
            .unwrap()
            .contains("devagotchi login"),
        "{line}"
    );
    assert!(front.wait().unwrap().success());
}

/// Where no execution provider exists yet, `mcp` says so instead of starting a broker.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
#[test]
fn mcp_without_a_broker_says_what_to_run() {
    let dir = tempfile::tempdir().unwrap();
    let out = devagotchi()
        .arg("mcp")
        .env("DEVAGOTCHI_STATE_DIR", dir.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(69));
    assert!(String::from_utf8_lossy(&out.stderr).contains("devagotchi start"));
}
