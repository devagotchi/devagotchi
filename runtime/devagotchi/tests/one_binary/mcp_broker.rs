//! The broker `devagotchi mcp` starts when none is running: it outlives the adapter, the
//! next agent finds it, and a client's whole process group can go without taking it.

use std::process::Command;

use super::devagotchi;

/// The whole of an AI client's setup is `devagotchi mcp`, as with Desktop Commander's
/// `npx`: with no broker running and nothing configured, the first call starts this user's
/// broker in the background. The broker outlives the adapter, and the next agent finds it.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
fn mcp_starts_this_users_broker_when_none_is_running() {
    let dir = tempfile::tempdir().unwrap();
    // By its resolved path, as a real home is: macOS keeps temporary folders under /var, a
    // symbolic link, and the broker refuses a state directory with a symbolic-link ancestor.
    let home = dunce::canonicalize(dir.path()).unwrap();
    let state = home.join("state");
    let config_dir = home.join("config");
    let env = [
        ("DEVAGOTCHI_STATE_DIR", state.as_os_str().to_owned()),
        ("DEVAGOTCHI_CONFIG_DIR", config_dir.as_os_str().to_owned()),
        // An installed Devagotchi names its own broker.json machine-wide; an empty value
        // is not a path, so the fresh config directory above decides.
        ("DEVAGOTCHI_BROKER_CONFIG", std::ffi::OsString::new()),
        ("HOME", home.as_os_str().to_owned()),
        ("USERPROFILE", home.as_os_str().to_owned()),
    ];
    let stop = Broker(state.clone());

    let tools = tools_of_a_fresh_adapter(&env);
    assert!(tools.contains(&"operation_start".to_string()), "{tools:?}");
    assert!(
        config_dir.join("broker.json").is_file(),
        "the first start wrote its config"
    );
    let endpoint = std::fs::read_to_string(state.join("endpoint")).unwrap();

    // The adapter has exited; the broker it started has not. A second agent uses it.
    let tools = tools_of_a_fresh_adapter(&env);
    assert!(tools.contains(&"operation_start".to_string()), "{tools:?}");
    assert_eq!(
        std::fs::read_to_string(state.join("endpoint")).unwrap(),
        endpoint
    );
    let log = std::fs::read_to_string(state.join("broker.log")).unwrap();
    assert_eq!(
        log.matches("devagotchi broker ready").count(),
        1,
        "one broker, started once:\n{log}"
    );
    drop(stop);
}

/// An AI client that kills everything it started (its whole process group) when it closes
/// leaves the broker its adapter started running: the broker has a session of its own.
#[cfg(target_os = "linux")]
#[test]
fn killing_the_clients_whole_process_group_leaves_the_broker_running() {
    use std::{
        io::{BufRead, BufReader, Write},
        os::unix::process::CommandExt,
        process::Stdio,
    };
    let home = tempfile::tempdir().unwrap();
    let state = home.path().join("state");
    let env = [
        ("DEVAGOTCHI_STATE_DIR", state.as_os_str().to_owned()),
        (
            "DEVAGOTCHI_CONFIG_DIR",
            home.path().join("config").into_os_string(),
        ),
        ("HOME", home.path().as_os_str().to_owned()),
    ];
    let stop = Broker(state.clone());
    let mut adapter = devagotchi()
        .arg("mcp")
        .envs(env.iter().cloned())
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = adapter.stdin.take().unwrap();
    let mut stdout = BufReader::new(adapter.stdout.take().unwrap());
    let initialize = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "group-kill", "version": "0" } } });
    writeln!(stdin, "{initialize}").unwrap();
    let mut line = String::new();
    assert!(
        stdout.read_line(&mut line).unwrap() > 0,
        "the adapter never answered"
    );
    let group = adapter.id().to_string();
    let killed = Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{group}")])
        .status()
        .unwrap();
    assert!(killed.success(), "kill {killed}");
    drop(stdin);
    let status = adapter.wait().unwrap();
    assert!(
        !status.success(),
        "the adapter was killed, not closed: {status}"
    );

    let tools = tools_of_a_fresh_adapter(&env);
    assert!(tools.contains(&"operation_start".to_string()), "{tools:?}");
    let log = std::fs::read_to_string(state.join("broker.log")).unwrap();
    assert_eq!(
        log.matches("devagotchi broker ready").count(),
        1,
        "the first broker survived; no second was started:\n{log}"
    );
    drop(stop);
}

/// Stops the broker a test started in the background (found by its state directory,
/// which it was started with), however the test ends.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(super) struct Broker(pub(super) std::path::PathBuf);

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
impl Drop for Broker {
    fn drop(&mut self) {
        let state = self.0.display().to_string();
        #[cfg(unix)]
        let _ = Command::new("pkill").args(["-INT", "-f", &state]).status();
        #[cfg(windows)]
        let _ = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Get-CimInstance Win32_Process -Filter \"Name='devagotchi.exe'\" | Where-Object {{ $_.CommandLine -like '*{}*' }} | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force }}",
                    state.replace('\'', "''")
                ),
            ])
            .status();
    }
}

/// Run `devagotchi mcp` as an AI client does: initialize, list the tools, hang up.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn tools_of_a_fresh_adapter(env: &[(&str, std::ffi::OsString)]) -> Vec<String> {
    use std::{
        io::{BufRead, BufReader, Write},
        process::Stdio,
    };
    let mut adapter = devagotchi()
        .arg("mcp")
        .envs(env.iter().cloned())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // What the adapter and the broker said, for any failure below.
    let stderr = adapter.stderr.take().unwrap();
    let said = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let collected = said.clone();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let mut said = collected.lock().unwrap();
            said.push_str(&line);
            said.push('\n');
        }
    });
    let state = env
        .iter()
        .find(|(k, _)| *k == "DEVAGOTCHI_STATE_DIR")
        .map(|(_, v)| std::path::PathBuf::from(v))
        .unwrap();
    let why = |what: &str| {
        let log = std::fs::read_to_string(state.join("broker.log")).unwrap_or_default();
        format!(
            "{what}\n--- adapter stderr ---\n{}--- broker.log ---\n{log}",
            said.lock().unwrap()
        )
    };
    let mut stdin = adapter.stdin.take().unwrap();
    let mut stdout = BufReader::new(adapter.stdout.take().unwrap());
    let mut rpc = |id: u64, method: &str, params: serde_json::Value| -> serde_json::Value {
        let message =
            serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let _ = writeln!(stdin, "{message}");
        let _ = stdin.flush();
        loop {
            let mut line = String::new();
            if stdout.read_line(&mut line).unwrap_or(0) == 0 {
                // Give the reader a moment to collect what the adapter said last.
                std::thread::sleep(std::time::Duration::from_millis(500));
                panic!("{}", why("adapter closed"));
            }
            let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == id {
                return reply;
            }
        }
    };
    rpc(
        1,
        "initialize",
        serde_json::json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "on-demand-test", "version": "0" } }),
    );
    let tools = rpc(2, "tools/list", serde_json::json!({}));
    drop(rpc);
    drop(stdin);
    let status = adapter.wait().unwrap();
    // Once the adapter has exited its stdout and stderr end: nothing it started, the broker
    // included, may hold an AI client's pipes open (a client waits for that end before it
    // sees the server close).
    let (ended, end) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut rest = Vec::new();
        let _ = std::io::Read::read_to_end(&mut stdout, &mut rest);
        let _ = reader.join();
        let _ = ended.send(());
    });
    assert!(
        end.recv_timeout(std::time::Duration::from_secs(10)).is_ok(),
        "{}",
        why("the adapter's pipes stayed open after it exited")
    );
    assert!(
        status.success(),
        "{}",
        why(&format!("adapter exit {status}"))
    );
    tools["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{}", why(&format!("no tools: {tools}"))))
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_string))
        .collect()
}
