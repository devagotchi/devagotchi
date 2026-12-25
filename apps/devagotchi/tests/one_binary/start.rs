//! `devagotchi start` with nothing but an environment, then `devagotchi mcp` finding that
//! broker on its own, working through it, and Ctrl+C settling it.

use std::process::Command;

use super::devagotchi;

#[cfg(target_os = "linux")]
#[test]
fn start_then_mcp_from_one_binary() {
    use std::{
        io::{BufRead, BufReader, Write},
        path::Path,
        process::Stdio,
        time::{Duration, Instant},
    };

    let home = tempfile::tempdir().unwrap();
    let state = home.path().join("state");
    let config_dir = home.path().join("config");
    let env = [
        ("DEVAGOTCHI_STATE_DIR", state.as_os_str().to_owned()),
        ("DEVAGOTCHI_CONFIG_DIR", config_dir.as_os_str().to_owned()),
        ("HOME", home.path().as_os_str().to_owned()),
    ];

    // start: writes the config, creates the state directory, runs until told to stop.
    let mut broker = devagotchi()
        .args(["start", "--workspace"])
        .arg(home.path())
        .envs(env.iter().cloned())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = broker.stderr.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let started = Instant::now();
    let mut lines = Vec::new();
    let endpoint_file = state.join("endpoint");
    while !endpoint_file.is_file() {
        if let Ok(line) = rx.recv_timeout(Duration::from_millis(200)) {
            lines.push(line);
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "broker never wrote its endpoint:\n{}",
            lines.join("\n")
        );
        assert!(
            broker.try_wait().unwrap().is_none(),
            "broker exited:\n{}",
            lines.join("\n")
        );
    }
    let endpoint = std::fs::read_to_string(&endpoint_file).unwrap();
    assert!(Path::new(endpoint.trim()).is_absolute(), "{endpoint}");
    let config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(config_dir.join("broker.json")).unwrap())
            .unwrap();
    assert_eq!(
        config["workspace"],
        serde_json::json!(std::fs::canonicalize(home.path()).unwrap())
    );

    // mcp: no --socket, finds the broker through the endpoint file; a real MCP exchange.
    let mut adapter = devagotchi()
        .arg("mcp")
        .envs(env.iter().cloned())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = adapter.stdin.take().unwrap();
    let mut stdout = BufReader::new(adapter.stdout.take().unwrap());
    let mut rpc = |id: u64, method: &str, params: serde_json::Value| -> serde_json::Value {
        let message =
            serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
        loop {
            let mut line = String::new();
            assert!(stdout.read_line(&mut line).unwrap() > 0, "adapter closed");
            let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == id {
                return reply;
            }
        }
    };
    let init = rpc(
        1,
        "initialize",
        serde_json::json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "one-binary-test", "version": "0" } }),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "devagotchi", "{init}");
    let tools = rpc(2, "tools/list", serde_json::json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    for tool in [
        "run",
        "read_file",
        "list_directory",
        "write_file",
        "edit_file",
        "operation_start",
        "operation_list",
    ] {
        assert!(names.contains(&tool), "{tool} missing from {names:?}");
    }

    // What an AI does first with Desktop Commander, one call each: a shell line, then a
    // file written, edited, read and listed. A first start runs commands as the person's
    // own account, so a file outside the workspace is in reach too.
    assert_eq!(config["exec_policy"], "account", "{config}");
    let mut id = 2;
    let mut tool = |name: &str, arguments: serde_json::Value| -> serde_json::Value {
        id += 1;
        let reply = rpc(
            id,
            "tools/call",
            serde_json::json!({ "name": name, "arguments": arguments }),
        );
        assert_ne!(reply["result"]["isError"], true, "{name}: {reply}");
        devagotchi_mcp::outputs::payload_of(&reply["result"])
    };
    let ran = tool(
        "run",
        serde_json::json!({ "command": "echo devagotchi-ran && pwd" }),
    );
    assert_eq!(ran["state"], "succeeded", "{ran}");
    assert_eq!(ran["exit_code"], 0, "{ran}");
    let output = ran["output"].as_str().unwrap();
    assert!(output.contains("devagotchi-ran"), "{ran}");
    assert!(
        output.contains(
            std::fs::canonicalize(home.path())
                .unwrap()
                .to_str()
                .unwrap()
        ),
        "run starts in the workspace: {ran}"
    );
    let notes = home.path().join("notes").join("today.md");
    let written = tool(
        "write_file",
        serde_json::json!({ "path": notes, "text": "first line\n", "create_dirs": true }),
    );
    assert_eq!(written["created"], true, "{written}");
    let edited = tool(
        "edit_file",
        serde_json::json!({ "path": notes, "old_text": "first", "new_text": "edited" }),
    );
    assert_eq!(edited["replacements"], 1, "{edited}");
    let read = tool("read_file", serde_json::json!({ "path": notes }));
    assert_eq!(read["text"], "edited line\n", "{read}");
    let listed = tool(
        "list_directory",
        serde_json::json!({ "path": home.path().join("notes") }),
    );
    assert_eq!(listed["entries"][0]["path"], "today.md", "{listed}");
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(
        outside.path().join("elsewhere.txt"),
        "outside the workspace",
    )
    .unwrap();
    let read = tool(
        "read_file",
        serde_json::json!({ "path": outside.path().join("elsewhere.txt") }),
    );
    assert_eq!(read["text"], "outside the workspace", "{read}");
    let listed = tool("operation_list", serde_json::json!({}));
    assert!(
        listed["operations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|op| op["operation_id"] == ran["operation_id"]),
        "{listed}"
    );
    drop(tool);
    drop(rpc);
    drop(stdin);
    let _ = adapter.wait();

    // The account, from the same config directory: nothing on file, the local choice, forgotten.
    let whoami = |expect: &str| {
        let out = devagotchi()
            .arg("whoami")
            .envs(env.iter().cloned())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && text.contains(expect), "{text}");
    };
    whoami("not signed in");
    let out = devagotchi()
        .args(["login", "--local"])
        .envs(env.iter().cloned())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(config_dir.join("account.json").is_file());
    whoami("runs locally");
    let out = devagotchi()
        .arg("logout")
        .envs(env.iter().cloned())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!config_dir.join("account.json").exists());
    whoami("not signed in");

    // Stop the broker the way a terminal does; it settles and removes the endpoint file.
    Command::new("kill")
        .args(["-INT", &broker.id().to_string()])
        .status()
        .unwrap();
    let status = broker.wait().unwrap();
    assert!(status.success(), "broker exit {status}");
    assert!(!endpoint_file.exists(), "endpoint file left behind");
}
