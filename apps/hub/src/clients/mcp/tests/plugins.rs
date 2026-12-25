//! The plugins in `services/clients/plugins/` (Claude Code, Codex, and Grok through Claude's format), held to
//! the code they front: the hooks are the handler's own, every tool a skill names is one the
//! hub serves, no manifest names a hub, the connect skill's steps are there, and Codex's version
//! is this release's. The real clients install, sign in and call the tools in
//! `tests/plugins_connect.py` (`.ai/clients/plans/plugins.md`, receipts).

use std::path::{Path, PathBuf};

use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn json(path: &str) -> Value {
    let full = root().join(path);
    let text = std::fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("{}: {error}", full.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// A file's text with Windows line endings made plain (a Windows checkout has CRLF).
fn text(path: &str) -> String {
    std::fs::read_to_string(root().join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
        .replace("\r\n", "\n")
}

#[test]
fn the_agenticff_plugin_ships_exactly_the_hooks_the_handler_prints() {
    let shipped = json("services/clients/plugins/devagotchi-agenticff/hooks/hooks.json");
    let printed: Value =
        serde_json::from_str(&crate::agenticff::cli::plugin_hooks()).expect("plugin hooks");
    assert_eq!(shipped, printed, "regenerate from plugin_hooks()");
    for command in shipped["hooks"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|groups| groups.as_array().unwrap())
        .flat_map(|group| group["hooks"].as_array().unwrap())
        .map(|hook| hook["command"].as_str().unwrap())
    {
        assert!(command.ends_with("--as auto --if-board"), "{command}");
    }
}

#[test]
fn every_tool_a_skill_names_is_one_the_hub_serves() {
    let tools = crate::clients::mcp::tool_names();
    let prefixes = [
        "board_",
        "approval_",
        "operation_",
        "machine_",
        "workflow_",
        "read_",
        "write_",
        "edit_",
        "list_",
        "get_",
        "create_",
        "move_",
        "search_",
        "set_",
    ];
    let mut named = 0;
    for skill in ["agenticff", "machines", "connect"] {
        let body = text(&format!(
            "services/clients/plugins/devagotchi/skills/{skill}/SKILL.md"
        ));
        assert!(
            body.starts_with(&format!("---\nname: {skill}\ndescription: ")),
            "{skill}: frontmatter names it and says when to use it"
        );
        for token in body.split('`').skip(1).step_by(2) {
            let tool_like = ["run", "machines", "whoami"].contains(&token)
                || prefixes.iter().any(|p| token.starts_with(p))
                    && token.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
            if tool_like {
                named += 1;
                assert!(
                    tools.iter().any(|tool| tool == token),
                    "{skill} names `{token}`, which the hub does not serve"
                );
            }
        }
    }
    assert!(named > 20, "the skills name the tools they teach ({named})");
}

#[test]
fn no_manifest_names_a_hub_until_the_person_gives_one_and_claude_names_its_seat() {
    // Plugins plan G15: the person chooses their hub (hosted, or their own address); no
    // manifest carries a default. Claude Code asks at install, and refuses an empty answer.
    let claude = json("services/clients/plugins/devagotchi/.claude-plugin/plugin.json");
    assert_eq!(claude["name"], "devagotchi");
    let hub_url = &claude["userConfig"]["hub_url"];
    assert!(
        hub_url.get("default").is_none(),
        "no default hub: {hub_url}"
    );
    assert_eq!(hub_url["required"], true);
    let server = &claude["mcpServers"]["devagotchi"];
    assert_eq!(server["type"], "http");
    assert_eq!(server["url"], "${user_config.hub_url}/mcp");
    let seat = server["headers"]["X-Devagotchi-Seat"].as_str().unwrap();
    assert_eq!(seat, "claude");
    // The plugin says its version on its own connection, so the hub's telemetry counts it
    // and the plugin itself sends nothing (docs/telemetry.md).
    let (header, version) = server["headers"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(crate::ops::telemetry::PLUGIN_HEADER))
        .expect("the connector says the plugin's version");
    assert_eq!(header, "X-Devagotchi-Plugin");
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
    assert_eq!(
        crate::agenticff::cli::plugin_host(|name| (name == "CLAUDE_PLUGIN_ROOT")
            .then(|| std::ffi::OsString::from("/plugins/devagotchi"))),
        Some(seat.to_string()),
        "the hooks' --as auto names the same seat as the connector"
    );
    // A Codex plugin cannot ask for a value or have its server's URL changed, so it ships the
    // skills and no connector: the connect skill adds the person's hub with `codex mcp add`.
    assert!(
        !root()
            .join("services/clients/plugins/devagotchi/.mcp.json")
            .exists()
    );
    let codex = json("services/clients/plugins/devagotchi/.codex-plugin/plugin.json");
    assert_eq!(codex["skills"], "./skills/");
    assert!(codex.get("mcpServers").is_none(), "{codex}");
    let connect = text("services/clients/plugins/devagotchi/skills/connect/SKILL.md");
    // Each client connects to the MCP address the hub states (`.well-known/devagotchi.json`,
    // `mcp`): on a hub with hosts of its own it is its own host, and `<hub>/mcp` only redirects.
    for step in [
        "codex mcp add devagotchi --url <mcp>",
        "grok mcp add devagotchi --url <mcp>",
        "/plugin configure devagotchi@devagotchi",
        "`mcp`: its MCP address, the one every client connects to",
    ] {
        assert!(connect.contains(step), "the connect skill shows `{step}`");
    }
    assert!(
        !connect.contains("--url <hub>/mcp"),
        "no client is sent to the redirect"
    );
    assert!(!format!("{claude}{codex}{connect}").contains("example.com"));
    // One address is enough (POA&M 100): the skill sets Claude Code's address to the one the hub
    // states, tells the person which edition they reached in plain words, and gives Codex the
    // plugin's version header (tests/plugins_connect.py runs each of these with the real clients).
    for step in [
        "claude plugin configure devagotchi@devagotchi --values-stdin",
        "You reached the hosted Devagotchi service",
        "You reached a self-hosted hub",
        "claude mcp login plugin:devagotchi:devagotchi",
        "codex mcp login devagotchi",
    ] {
        assert!(connect.contains(step), "the connect skill shows `{step}`");
    }
    let header = format!(
        "http_headers = {{ \"X-Devagotchi-Plugin\" = \"{}\" }}",
        env!("CARGO_PKG_VERSION")
    );
    assert!(
        connect.contains(&header),
        "Codex is given the plugin's version: {header}"
    );
}

#[test]
fn codex_gets_this_release_and_both_marketplaces_list_real_plugins() {
    let codex = json("services/clients/plugins/devagotchi/.codex-plugin/plugin.json");
    assert_eq!(codex["name"], "devagotchi");
    assert_eq!(codex["version"], env!("CARGO_PKG_VERSION"));
    let claude_market = json(".claude-plugin/marketplace.json");
    let mut listed = Vec::new();
    for entry in claude_market["plugins"].as_array().unwrap() {
        let source = entry["source"].as_str().unwrap();
        let manifest = json(&format!(
            "{}/.claude-plugin/plugin.json",
            source.trim_start_matches("./")
        ));
        assert_eq!(manifest["name"], entry["name"], "{source}");
        assert_eq!(
            manifest["privacyPolicyUrl"],
            "https://devagotchi.com/privacy"
        );
        listed.push(entry["name"].as_str().unwrap().to_string());
    }
    assert_eq!(
        listed,
        ["devagotchi", "devagotchi-agenticff", "devagotchi-deploy"]
    );
    // Codex lists only what has a Codex manifest: the hooks plugin is Claude Code's for now.
    let codex_market = json(".agents/plugins/marketplace.json");
    for entry in codex_market["plugins"].as_array().unwrap() {
        assert_eq!(entry["source"]["source"], "local");
        let path = entry["source"]["path"].as_str().unwrap();
        let manifest = json(&format!(
            "{}/.codex-plugin/plugin.json",
            path.trim_start_matches("./")
        ));
        assert_eq!(manifest["name"], entry["name"]);
    }
}

#[test]
fn auto_names_the_client_whose_plugin_runs_the_hook() {
    use crate::agenticff::cli::plugin_host;
    let host = |set: &[&str]| {
        plugin_host(|name| {
            set.contains(&name)
                .then(|| std::ffi::OsString::from("/some/plugin"))
        })
    };
    assert_eq!(host(&["CLAUDE_PLUGIN_ROOT"]), Some("claude".into()));
    // Codex sets Claude's variable too, for compatibility.
    assert_eq!(
        host(&["PLUGIN_ROOT", "CLAUDE_PLUGIN_ROOT"]),
        Some("codex".into())
    );
    assert_eq!(
        host(&["GROK_PLUGIN_ROOT", "CLAUDE_PLUGIN_ROOT"]),
        Some("grok".into())
    );
    assert_eq!(host(&[]), None);
    assert_eq!(plugin_host(|_| Some(std::ffi::OsString::new())), None);
}
