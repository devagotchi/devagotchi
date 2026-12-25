//! `devagotchi hub providers connect ENTRY`: the hub's own account at a catalog provider,
//! connected from the server's command line as Cloud Admin › Settings › Providers connects it
//! (`super::service::Providers::connect`): checked by the provider before anything is kept, each
//! secret sealed and shown again only as a hint. Each credential is asked at the terminal, a
//! secret one without echo, or read from stdin, one line each in the entry's order; never from
//! an argument or the environment, so a token is typed by the operator on the server and never
//! passes through a conversation (deploy/SETUP.md). The connect is on the audit chain as
//! `providers.connect`, as the screen's is.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use devagotchi_contracts::{BridgeError, BridgeResult};
use devagotchi_providers::{Kind, Provider};

use super::model::ProviderConnect;
use super::service::Providers;
use crate::engine::cli::Command;
use crate::ops::audit::Audit;

/// Who the server's command line is, as the account's maker.
const BY: &str = "server";

const USAGE: &str = "providers is `devagotchi hub providers connect ENTRY --state-dir ABS_PATH --config ABS_JSON [--kind KIND] [--label LABEL]`, ENTRY a catalog entry's id (cloudflare, postmark, ...)";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ProvidersCommand {
    pub(crate) state: PathBuf,
    pub(crate) config: PathBuf,
    /// The catalog entry's id.
    pub(crate) entry: String,
    /// Its kind, when the id is in more than one.
    pub(crate) kind: Option<Kind>,
    pub(crate) label: Option<String>,
}

/// `providers connect ENTRY …`, after the `providers`.
pub(crate) fn parse(args: Vec<OsString>) -> BridgeResult<Command> {
    let usage = || BridgeError::new("invalid_cli", USAGE);
    let mut args = args.into_iter();
    if args.next().is_none_or(|verb| verb != "connect") {
        return Err(usage());
    }
    let entry = args
        .next()
        .and_then(|entry| entry.into_string().ok())
        .filter(|entry| !entry.starts_with('-'))
        .ok_or_else(usage)?;
    let (mut state, mut config, mut kind, mut label) = (None, None, None, None);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(usage)?;
        let text = value.to_string_lossy().into_owned();
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--kind") if kind.is_none() => {
                kind = Some(Kind::parse(&text).ok_or_else(|| {
                    BridgeError::new(
                        "invalid_cli",
                        format!(
                            "--kind is one of {}",
                            Kind::ALL.map(Kind::as_str).join(", ")
                        ),
                    )
                })?)
            }
            Some("--label") if label.is_none() => label = Some(text),
            _ => return Err(usage()),
        }
    }
    match (state, config) {
        (Some(state), Some(config)) if state.is_absolute() && config.is_absolute() => {
            Ok(Command::Providers(ProvidersCommand {
                state,
                config,
                entry,
                kind,
                label,
            }))
        }
        _ => Err(usage()),
    }
}

/// The catalog entry `id`, in `kind` or the one kind that has it.
pub(crate) fn entry(id: &str, kind: Option<Kind>) -> BridgeResult<&'static Provider> {
    let found: Vec<&'static Provider> = devagotchi_providers::all()
        .iter()
        .filter(|provider| provider.id == id && kind.is_none_or(|kind| provider.kind == kind))
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(BridgeError::new(
            "unknown_provider",
            format!(
                "No catalog entry is called {id:?}. The DNS ones: {}.",
                devagotchi_providers::of_kind(Kind::Dns)
                    .map(|provider| provider.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
        _ => Err(BridgeError::new(
            "invalid_cli",
            format!("{id} is in more than one catalog: name its --kind"),
        )),
    }
}

/// Connect it with the hub's config and store, asking on this process's terminal or reading
/// stdin.
pub(crate) fn run(command: ProvidersCommand) -> BridgeResult<()> {
    let config = crate::engine::config::read(&command.config)?;
    if !config.has_accounts() {
        return Err(BridgeError::new(
            "invalid_cli",
            "providers is for a hub with its own accounts (auth.mode hub)",
        ));
    }
    let provider = entry(&command.entry, command.kind)?;
    let stdin = std::io::stdin();
    let credentials = if stdin.is_terminal() {
        ask(provider, &mut std::io::stderr())?
    } else {
        read_lines(provider, &mut stdin.lock())?
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
    runtime.block_on(async {
        let accounts = crate::identity::accounts_at(&command.state, &config).await?;
        let sealer = crate::identity::Sealer::open(&command.state)
            .map_err(|why| BridgeError::new("invalid_config", why))?;
        let providers = Providers::new(accounts.store().clone(), sealer)
            .map_err(|why| BridgeError::new("invalid_config", why))?;
        let audit = Audit::new(accounts.store().clone());
        connect(
            &providers,
            &audit,
            provider,
            command.label,
            credentials,
            &mut std::io::stdout(),
        )
        .await
    })
}

/// One line per credential from `input`, in the entry's order; an empty line leaves an optional
/// one out.
pub(crate) fn read_lines(
    provider: &Provider,
    input: &mut impl BufRead,
) -> BridgeResult<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    for credential in &provider.credentials {
        let mut line = String::new();
        input.read_line(&mut line).map_err(|_| {
            BridgeError::new(
                "credential_input",
                format!("could not read the {} from stdin", credential.label),
            )
        })?;
        let value = line.trim_end_matches(['\r', '\n']);
        if !value.is_empty() {
            values.insert(credential.id.clone(), value.to_string());
        }
    }
    Ok(values)
}

/// Each credential asked at the terminal, on `prompt`: where to make them, then each by its
/// label, a secret one read without echo.
pub(crate) fn ask(
    provider: &Provider,
    prompt: &mut impl Write,
) -> BridgeResult<BTreeMap<String, String>> {
    let said = |error: std::io::Error| BridgeError::new("credential_input", error.to_string());
    writeln!(
        prompt,
        "Connect {} ({}). Make its credentials at {}:",
        provider.name,
        provider.kind.label(),
        provider.get_credentials.url
    )
    .map_err(said)?;
    for step in &provider.get_credentials.steps {
        writeln!(prompt, "  - {step}").map_err(said)?;
    }
    let mut values = BTreeMap::new();
    for credential in &provider.credentials {
        let choices = if credential.choices.is_empty() {
            String::new()
        } else {
            format!(" [{}]", credential.choices.join("|"))
        };
        let default = credential
            .default
            .as_deref()
            .map(|default| format!(" (empty: {default})"))
            .unwrap_or_default();
        write!(
            prompt,
            "{}{choices}{}{}{default}: ",
            credential.label,
            if credential.secret {
                " (not shown)"
            } else {
                ""
            },
            if credential.optional {
                " (optional)"
            } else {
                ""
            }
        )
        .map_err(said)?;
        prompt.flush().map_err(said)?;
        let line = if credential.secret {
            hidden_line().map_err(said)?
        } else {
            let mut line = String::new();
            std::io::stdin().lock().read_line(&mut line).map_err(said)?;
            line
        };
        let value = line.trim_end_matches(['\r', '\n']);
        if !value.is_empty() {
            values.insert(credential.id.clone(), value.to_string());
        }
    }
    Ok(values)
}

/// One line from the terminal with its echo off (and the newline still shown), the echo put back
/// whatever the read did.
#[cfg(unix)]
fn hidden_line() -> std::io::Result<String> {
    use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
    let stdin = std::io::stdin();
    let original = tcgetattr(&stdin)?;
    let mut quiet = original.clone();
    quiet.local_modes.remove(LocalModes::ECHO);
    quiet.local_modes.insert(LocalModes::ECHONL);
    tcsetattr(&stdin, OptionalActions::Now, &quiet)?;
    let mut line = String::new();
    let read = stdin.lock().read_line(&mut line);
    let restored = tcsetattr(&stdin, OptionalActions::Now, &original);
    read?;
    restored?;
    Ok(line)
}

/// Without a way to hide what is typed here, a secret is piped instead.
#[cfg(not(unix))]
fn hidden_line() -> std::io::Result<String> {
    Err(std::io::Error::other(
        "this terminal cannot hide what is typed: pipe the secret on stdin instead",
    ))
}

/// Connect `provider` with `credentials` as `server`, record it, and say what was kept: the
/// account, the provider's check and each secret's hint, never a secret.
pub(crate) async fn connect(
    providers: &Providers,
    audit: &Audit,
    provider: &Provider,
    label: Option<String>,
    credentials: BTreeMap<String, String>,
    out: &mut impl Write,
) -> BridgeResult<()> {
    let input = ProviderConnect {
        kind: provider.kind,
        provider: provider.id.clone(),
        label,
        credentials,
    };
    let (account, check) = providers.connect(BY, &input).await?;
    crate::ops::audit::operator_event(audit, "providers.connect", "", &account.id, "ok").await?;
    let said = |error: std::io::Error| BridgeError::new("output", error.to_string());
    writeln!(
        out,
        "Connected {} ({}, {}){}: {}",
        account.label,
        account.provider_name,
        account.id,
        if account.in_use { ", in use" } else { "" },
        check.message
    )
    .map_err(said)?;
    for secret in &account.secrets {
        writeln!(out, "  {} kept sealed: {}", secret.credential, secret.hint).map_err(said)?;
    }
    if !account.in_use {
        writeln!(
            out,
            "Another {} account is in use: choose this one in Cloud Admin › Settings › Providers.",
            provider.kind.label()
        )
        .map_err(said)?;
    }
    Ok(())
}
