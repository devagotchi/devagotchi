//! The root helper (root steps, C6; plan `.ai/machines/archive/root-steps.md`). It runs as root on a
//! Linux or macOS machine, beside the broker, and runs a command as root only when the hub this
//! machine was installed for signed it after a person approved it with a passkey; for this
//! machine; within ten minutes of the approval; once. It believes nothing the broker says: the
//! broker's account may be running anything an AI asked for.
//!
//! `devagotchi root-helper run` serves; `facts` prints what it pinned; `install` writes its
//! config from the hub's key page, for the installer's `--root-helper`.

pub mod config;
#[cfg(unix)]
pub mod serve;
pub mod steps;

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use devagotchi_contracts::{BridgeError, BridgeResult};

const USAGE: &str = "usage: devagotchi root-helper run|facts [--config PATH]
       devagotchi root-helper install --hub URL --machine NAME --key-page FILE --uid N --gid N [--config PATH]

  run      serve the broker's root steps (as root, from the installer's unit)
  facts    print the hub, machine and key this helper believes
  install  pin the hub whose key page FILE holds (fetched from URL), this machine's NAME on
           it, and the broker's account; written by install-devagotchi.sh --root-helper";

/// `devagotchi root-helper ...`.
pub fn cli(args: Vec<OsString>) -> ExitCode {
    let mut args = args.into_iter();
    let verb = args.next().and_then(|v| v.into_string().ok());
    if matches!(verb.as_deref(), None | Some("--help" | "-h" | "help")) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let mut flags = HashMap::new();
    while let Some(flag) = args.next() {
        let known = [
            "--config",
            "--hub",
            "--machine",
            "--key-page",
            "--uid",
            "--gid",
        ];
        match (
            flag.into_string(),
            args.next().and_then(|v| v.into_string().ok()),
        ) {
            (Ok(flag), Some(value)) if known.contains(&flag.as_str()) => {
                flags.insert(flag, value);
            }
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(64);
            }
        }
    }
    let path = PathBuf::from(
        flags
            .get("--config")
            .map(String::as_str)
            .unwrap_or(config::CONFIG_PATH),
    );
    let done = match verb.as_deref() {
        Some("install") => install(&flags, &path),
        Some(verb @ ("run" | "facts")) => start(verb, &path),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(64);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("devagotchi-root-helper: {}: {}", error.code, error.message);
            ExitCode::FAILURE
        }
    }
}

/// `install`: check the hub's key page and write the config.
fn install(flags: &HashMap<String, String>, path: &std::path::Path) -> BridgeResult<()> {
    let flag = |name: &str| {
        flags
            .get(name)
            .cloned()
            .ok_or_else(|| BridgeError::new("usage", format!("install needs {name}")))
    };
    let number = |name: &str| {
        flag(name)?
            .parse::<u32>()
            .map_err(|_| BridgeError::new("usage", format!("{name} is a number")))
    };
    let page = std::fs::read_to_string(flag("--key-page")?)
        .map_err(|e| BridgeError::new("usage", format!("--key-page: {e}")))?;
    let config = config::HelperConfig::from_key_page(
        &flag("--hub")?,
        &flag("--machine")?,
        &page,
        number("--uid")?,
        number("--gid")?,
    )?;
    config.write(path)?;
    println!(
        "    pinned {} (key sha256 {}), machine {}, for uid {}",
        config.hub_url,
        config.facts()?.key_sha256,
        config.machine,
        config.peer_uid
    );
    Ok(())
}

#[cfg(unix)]
fn start(verb: &str, path: &std::path::Path) -> BridgeResult<()> {
    let config = config::HelperConfig::load(path, devagotchi_ipc::current_uid())?;
    if verb == "facts" {
        let facts = config.facts()?;
        println!(
            "hub {} ({})\nmachine {}\nkey sha256 {}",
            config.hub_url, facts.hub, facts.machine, facts.key_sha256
        );
        return Ok(());
    }
    let runtime =
        tokio::runtime::Runtime::new().map_err(|e| BridgeError::new("runtime", e.to_string()))?;
    runtime.block_on(async {
        let steps = steps::Steps::open(&config)?;
        serve::serve(&config, steps).await
    })
}

#[cfg(not(unix))]
fn start(_: &str, _: &std::path::Path) -> BridgeResult<()> {
    Err(BridgeError::new(
        "unsupported",
        "root steps run on Linux and macOS machines",
    ))
}
