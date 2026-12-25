//! `devagotchi diag`: this machine's diagnostics, from a shell (dev build and diagnostics
//! spec, D5 and D5b).
//!
//! - `diag export` gathers the JSON-lines logs of every Devagotchi process here (the broker,
//!   `devagotchi mcp`, the link, a hub), the calls they logged and their settings, redacts
//!   them, and writes one `devagotchi-diag-<build>-<time>.zip` an AI agent can read cold
//!   (`devagotchi_diagnostics::bundle`).
//! - `diag check` prints, one line each, the build and channel, where the logs go and their
//!   size, whether the broker answers, whether a link is enrolled and logging, and whether the
//!   font pack loads: each problem on its own line.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use devagotchi_diagnostics::{bundle, logs};

use crate::paths;

pub const USAGE: &str = "Usage: devagotchi diag export [--hours N] [--out DIR] [--state-dir DIR]...
       devagotchi diag check [--state-dir DIR]...

export  one zip of this machine's logs (broker, mcp, link, hub), its calls and its settings,
        every secret replaced with <redacted> and counted in manifest.json, the last 24 hours
        unless --hours says (1 to 168), written to --out (default: this directory). Hand the
        zip to a person or an AI agent: README.md inside says what each file is.
check   the build and channel, where the logs go and their size, whether the broker answers,
        whether a link is enrolled here, and whether the font pack loads: one line each.

The state directories read are this user's broker's (DEVAGOTCHI_STATE_DIR or the default),
the link's and the hub's beside it (<state>-link, <state>-hub), and each --state-dir.";

/// The build's channel (`devagotchi_diagnostics::bundle::channel`).
pub fn channel(build: &str) -> &'static str {
    bundle::channel(build)
}

struct Options {
    hours: u64,
    out: PathBuf,
    states: Vec<PathBuf>,
}

fn parse(args: &[OsString]) -> Result<Options, String> {
    let mut options = Options {
        hours: bundle::DEFAULT_HOURS,
        out: PathBuf::from("."),
        states: Vec::new(),
    };
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{} takes a value", flag.to_string_lossy()))
        };
        match flag.to_str() {
            Some("--hours") => {
                let text = value()?;
                options.hours = text
                    .to_str()
                    .and_then(|hours| hours.parse().ok())
                    .filter(|hours| (1..=168).contains(hours))
                    .ok_or("--hours is a whole number from 1 to 168")?;
            }
            Some("--out") => options.out = value()?,
            Some("--state-dir") => {
                let dir = value()?;
                if !dir.is_absolute() {
                    return Err("--state-dir takes an absolute path".into());
                }
                options.states.push(dir);
            }
            _ => return Err(format!("unknown argument {}", flag.to_string_lossy())),
        }
    }
    Ok(options)
}

/// Each state directory to read, by the name its processes go by: this user's broker's, the
/// link's and the hub's beside it, then each named one.
fn states(extra: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    if let Some(state) = paths::state_dir() {
        let sibling = |suffix: &str| {
            let mut name = state.file_name().map(OsString::from).unwrap_or_default();
            name.push(suffix);
            state.with_file_name(name)
        };
        found.push(("broker".to_string(), state.clone()));
        found.push(("link".to_string(), sibling("-link")));
        found.push(("hub".to_string(), sibling("-hub")));
    }
    for dir in extra {
        found.push((dir.display().to_string(), dir.clone()));
    }
    found.retain(|(_, dir)| dir.is_dir());
    found
}

pub fn cli(args: Vec<OsString>, build: &str) -> ExitCode {
    let Some(verb) = args.first().and_then(|a| a.to_str()).map(str::to_string) else {
        eprintln!("{USAGE}");
        return ExitCode::from(64);
    };
    if matches!(verb.as_str(), "--help" | "-h" | "help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let options = match parse(&args[1..]) {
        Ok(options) => options,
        Err(why) => {
            eprintln!("devagotchi diag: {why}\n\n{USAGE}");
            return ExitCode::from(64);
        }
    };
    match verb.as_str() {
        "export" => export(&options, build),
        "check" => check(&options, build),
        other => {
            eprintln!("devagotchi diag: unknown command {other:?}\n\n{USAGE}");
            ExitCode::from(64)
        }
    }
}

fn export(options: &Options, build: &str) -> ExitCode {
    let now = std::time::SystemTime::now();
    let since = devagotchi_contracts::utc_rfc3339(
        now - std::time::Duration::from_secs(options.hours * 3600),
    );
    let until = devagotchi_contracts::utc_rfc3339(now);
    let (parts, mut notes) = gather(&states(&options.states), &since);
    notes.push(
        "AgenticFF's workflow and run logs are not in this bundle: AgenticFF has no diagnostics source yet (spec section 5)."
            .into(),
    );
    notes.push(
        "usage.json and client.jsonl come from a hub: export from the app's Ops > Calls page for them."
            .into(),
    );
    let made = bundle::build(bundle::Input {
        build: build.into(),
        channel: channel(build).into(),
        made_by: "machine".into(),
        since,
        until,
        user_agent: None,
        parts,
        notes,
    });
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            eprintln!("devagotchi diag export: the bundle could not be made: {why}");
            return ExitCode::from(1);
        }
    };
    let path = options.out.join(&made.name);
    if let Err(error) = std::fs::write(&path, &made.bytes) {
        eprintln!("devagotchi diag export: {}: {error}", path.display());
        return ExitCode::from(74);
    }
    println!(
        "{} ({} bytes; {} secrets redacted)",
        path.display(),
        made.bytes.len(),
        made.manifest["redacted_total"]
    );
    ExitCode::SUCCESS
}

/// Every process's lines since `since`, the calls among them, and each directory's settings.
fn gather(
    states: &[(String, PathBuf)],
    since: &str,
) -> (Vec<(String, bundle::Content)>, Vec<String>) {
    let mut parts = Vec::new();
    let mut notes = Vec::new();
    let mut calls = Vec::new();
    for (name, state) in states {
        let dir = logs::dir(state);
        for process in logs::processes(&dir) {
            match logs::read(&dir, &process, since) {
                Ok(lines) => {
                    calls.extend(
                        lines
                            .iter()
                            .filter(|line| line.contains("\"message\":\"call\""))
                            .cloned(),
                    );
                    parts.push((
                        format!("{name}/{process}.jsonl"),
                        bundle::Content::Lines(lines),
                    ));
                }
                Err(error) => notes.push(format!("{}: {error}", dir.display())),
            }
        }
        // The broker's readable log of a background broker, its last lines.
        let plain = state.join(devagotchi_machine_engine::service::background::LOG_FILE);
        if let Ok(text) = std::fs::read_to_string(&plain) {
            let lines: Vec<String> = text.lines().map(str::to_string).collect();
            let tail = lines[lines.len().saturating_sub(2000)..].to_vec();
            parts.push((format!("{name}/broker.log"), bundle::Content::Lines(tail)));
        }
        if let Some(settings) = settings(name, state) {
            parts.push((
                format!("{name}/config.json"),
                bundle::Content::Json(settings),
            ));
        }
    }
    if parts.is_empty() {
        notes.push("No Devagotchi log was found on this machine.".into());
    }
    calls.sort_by_key(|line| logs::ts(line));
    parts.insert(0, ("calls.jsonl".into(), bundle::Content::Lines(calls)));
    (parts, notes)
}

/// The settings a directory's process reads: the broker's config, a link's enrollment (its
/// hub, its name, never its key).
fn settings(name: &str, state: &Path) -> Option<serde_json::Value> {
    let file = match name {
        "broker" => paths::broker_config()?,
        _ => state.join("link.json"),
    };
    let text = std::fs::read_to_string(file).ok()?;
    serde_json::from_str(&text).ok()
}

fn check(options: &Options, build: &str) -> ExitCode {
    let mut problems = 0;
    println!("build: {build} ({} channel)", channel(build));
    let states = states(&options.states);
    if states.is_empty() {
        println!(
            "logs: no Devagotchi state directory here yet (start a broker with `devagotchi start`)"
        );
        problems += 1;
    }
    for (name, state) in &states {
        let dir = logs::dir(state);
        match std::fs::read_dir(&dir) {
            Ok(_) => println!(
                "logs ({name}): {} ({} bytes; {})",
                dir.display(),
                logs::size(&dir),
                logs::processes(&dir).join(", ")
            ),
            Err(error) => {
                println!("logs ({name}): {} is unreadable: {error}", dir.display());
                problems += 1;
            }
        }
    }
    match paths::state_dir() {
        Some(state) => match devagotchi_machine_engine::service::background::answering(&state) {
            Some(endpoint) => println!("broker: answering at {}", endpoint.display()),
            None => {
                println!("broker: not answering (start it with `devagotchi start`)");
                problems += 1;
            }
        },
        None => {
            println!("broker: no home directory, so no broker state (set DEVAGOTCHI_STATE_DIR)");
            problems += 1;
        }
    }
    match states.iter().find(|(name, _)| name == "link") {
        Some((_, state)) if state.join("link.json").is_file() => {
            let today = logs::files(&logs::dir(state), "link").last().cloned();
            match today {
                Some(file) => println!("link: enrolled; its last log is {}", file.display()),
                None => {
                    println!(
                        "link: enrolled but it has not logged: is `devagotchi link run` stopped?"
                    );
                    problems += 1;
                }
            }
        }
        _ => println!("link: not enrolled here (only a machine added to a hub has one)"),
    }
    match devagotchi_documents::fonts::embedded() {
        Ok(_) => println!("font pack: loads"),
        Err(error) => {
            println!("font pack: missing or broken: {}", error.message);
            problems += 1;
        }
    }
    if problems == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_names_its_channel() {
        assert_eq!(channel("main-abc1234"), "main");
        assert_eq!(channel("ci-abc1234"), "ci");
        assert_eq!(channel("dev"), "dev");
        assert_eq!(channel("0.1.0"), "release");
    }

    #[test]
    fn export_gathers_each_process_and_the_calls_with_a_planted_secret_redacted() {
        let state = tempfile::tempdir().unwrap();
        let dir = logs::dir(state.path());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("mcp.2026-12-02.jsonl"),
            "{\"ts\":\"2026-12-02T10:00:00.000Z\",\"request_id\":\"r-1\",\"message\":\"call\",\"tool\":\"run\"}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("broker.2026-12-02.jsonl"),
            "{\"ts\":\"2026-12-02T10:00:00.001Z\",\"request_id\":\"r-1\",\"message\":\"settled with ghp_FAKEfakeFAKEfakeFAKEfake0123\"}\n",
        )
        .unwrap();
        let (parts, _) = gather(
            &[("machine".into(), state.path().to_path_buf())],
            "2026-12-01T00:00:00.000Z",
        );
        let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            ["calls.jsonl", "machine/broker.jsonl", "machine/mcp.jsonl"]
        );
        let made = bundle::build(bundle::Input {
            build: "dev".into(),
            channel: "dev".into(),
            made_by: "machine".into(),
            since: "2026-12-01T00:00:00.000Z".into(),
            until: "2026-12-02T11:00:00.000Z".into(),
            user_agent: None,
            parts,
            notes: Vec::new(),
        })
        .unwrap();
        assert_eq!(made.manifest["redacted"]["token_prefix"], 1);
        let (calls, _) = bundle::read(&made.bytes, "calls.jsonl", 1 << 20).unwrap();
        assert!(calls.contains("\"request_id\":\"r-1\""), "{calls}");
        let (broker, _) = bundle::read(&made.bytes, "machine/broker.jsonl", 1 << 20).unwrap();
        assert!(!broker.contains("FAKEfake"), "{broker}");
    }
}
