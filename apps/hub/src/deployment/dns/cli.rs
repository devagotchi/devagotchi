//! `devagotchi hub dns status` and `devagotchi hub dns fix`: the service's DNS from the server's
//! own command line, as Cloud Admin › Settings › DNS shows and sets it (`super::service`). What an
//! installer runs on the server once the DNS provider is connected (`devagotchi hub providers
//! connect`), before the owner claims the hub. `fix` prints its plan first and changes nothing
//! without `--yes` or a typed `yes`; each change is on the home tenant's audit chain, by
//! `server`.

use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::path::PathBuf;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::act::Steps;
use super::model::{DnsAnswer, DnsFix, DnsReading, DnsRecord, DnsState};
use super::service::{self, Dns, Refused, selected};
use crate::engine::cli::Command;
use crate::engine::config::HubConfig;
use crate::identity::accounts::Accounts;
use crate::ops::providers::service::Providers;

/// Who the server's command line is on the audit chain.
const BY: &str = "server";

const USAGE: &str = "dns is `devagotchi hub dns status --state-dir ABS_PATH --config ABS_JSON`, `devagotchi hub dns fix --state-dir ABS_PATH --config ABS_JSON [--host HOST]... [--replace HOST]... [--yes]` , `devagotchi hub dns domain (--name DOMAIN | --config ABS_JSON) [--json]` or `devagotchi hub dns prove PROVIDER --domain DOMAIN [--label LABEL] [--stdin] [--json]`";

/// `dns …`: the service's records (`status`, `fix`), an adapter proven against its vendor
/// (`prove`, `super::zone::proof::cli`), or a domain understood (`domain`, `super::domain::cli`).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DnsCommand {
    Records(Records),
    Prove(super::zone::proof::cli::ProveCommand),
    Domain(super::domain::cli::DomainCommand),
}

/// `status` or `fix`, with the hub's state and config.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Records {
    pub(crate) state: PathBuf,
    pub(crate) config: PathBuf,
    pub(crate) act: Act,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// Each host, what it holds and what a fix would do.
    Status,
    /// Set the records: of `hosts` (none: all), replacing only at those `replace` names; asked
    /// for a typed `yes` unless `yes`.
    Fix {
        hosts: Vec<String>,
        replace: Vec<String>,
        yes: bool,
    },
}

/// `dns status …` or `dns fix …`, after the `dns`.
pub(crate) fn parse(args: Vec<OsString>) -> BridgeResult<Command> {
    let usage = || BridgeError::new("invalid_cli", USAGE);
    let mut args = args.into_iter();
    let fix = match args.next().as_ref().and_then(|verb| verb.to_str()) {
        Some("status") => false,
        Some("fix") => true,
        Some("prove") => return super::zone::proof::cli::parse(args.collect()),
        Some("domain") => return super::domain::cli::parse(args.collect()),
        _ => return Err(usage()),
    };
    let (mut state, mut config, mut hosts, mut replace, mut yes) =
        (None, None, Vec::new(), Vec::new(), false);
    while let Some(flag) = args.next() {
        if flag == "--yes" && fix && !yes {
            yes = true;
            continue;
        }
        let value = args.next().ok_or_else(usage)?;
        let text = value.to_string_lossy().into_owned();
        match flag.to_str() {
            Some("--state-dir") if state.is_none() => state = Some(PathBuf::from(value)),
            Some("--config") if config.is_none() => config = Some(PathBuf::from(value)),
            Some("--host") if fix => hosts.push(text),
            Some("--replace") if fix => replace.push(text),
            _ => return Err(usage()),
        }
    }
    match (state, config) {
        (Some(state), Some(config)) if state.is_absolute() && config.is_absolute() => {
            Ok(Command::Dns(DnsCommand::Records(Records {
                state,
                config,
                act: if fix {
                    Act::Fix {
                        hosts,
                        replace,
                        yes,
                    }
                } else {
                    Act::Status
                },
            })))
        }
        _ => Err(usage()),
    }
}

/// Run it with the hub's config, its store and its sealed provider accounts, on this
/// process's stdin and stdout.
pub(crate) fn run(command: DnsCommand) -> BridgeResult<()> {
    let command = match command {
        DnsCommand::Records(records) => records,
        DnsCommand::Prove(prove) => return super::zone::proof::cli::run_command(prove),
        DnsCommand::Domain(domain) => return super::domain::cli::run(domain),
    };
    let config = crate::engine::config::read(&command.config)?;
    if !config.has_accounts() {
        return Err(BridgeError::new(
            "invalid_cli",
            "dns is for a hub with its own accounts (auth.mode hub), whose DNS provider is one of its providers",
        ));
    }
    let dns = Dns::from_env(|name| std::env::var(name).ok())
        .map_err(|why| BridgeError::new("invalid_config", why))?;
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
        // Whether the adapters not yet run against their vendor open here: the hub's own
        // context, as `crate::ops::flags` evaluates it for the operator on the server.
        let flags = crate::ops::flags::service::Flags::open(accounts.store().clone()).await?;
        let untried = flags.on(
            crate::deployment::dns::model::UNTRIED_ADAPTERS.key,
            &crate::ops::flags::model::Context::hub(
                crate::ops::telemetry::service::edition(&config),
                crate::ops::diagnostics::BUILD,
                crate::ops::diagnostics::channel(),
            ),
        );
        let reach = service::Reach {
            providers: &providers,
            untried,
        };
        let stdin = std::io::stdin();
        let mut out = std::io::stdout();
        match command.act {
            Act::Status => status(&mut out, &dns, &config, reach).await,
            Act::Fix {
                hosts,
                replace,
                yes,
            } => {
                let deps = Deps {
                    dns: &dns,
                    config: &config,
                    reach,
                    accounts: &accounts,
                };
                fix(
                    &mut stdin.lock(),
                    &mut out,
                    &deps,
                    DnsFix { hosts, replace },
                    yes,
                )
                .await
            }
        }
    })
}

/// What `fix` works with.
pub(crate) struct Deps<'a> {
    pub(crate) dns: &'a Dns,
    pub(crate) config: &'a HubConfig,
    pub(crate) reach: service::Reach<'a>,
    pub(crate) accounts: &'a Accounts,
}

fn refused(why: Refused) -> BridgeError {
    BridgeError::new(why.code(), why.message())
}

fn written(error: std::io::Error) -> BridgeError {
    BridgeError::new("output", error.to_string())
}

/// `dns status`: each host, what it holds, and what a fix would do.
pub(crate) async fn status(
    out: &mut impl Write,
    dns: &Dns,
    config: &HubConfig,
    reach: service::Reach<'_>,
) -> BridgeResult<()> {
    let answer = service::answer(dns, config, reach, true)
        .await
        .map_err(refused)?;
    show(out, &answer).map_err(written)
}

/// `dns fix`: the plan for the hosts it names, then, on `yes` (given, or typed on `input`),
/// the changes, each said as it is made, and the hosts as they are after.
pub(crate) async fn fix(
    input: &mut impl BufRead,
    out: &mut impl Write,
    deps: &Deps<'_>,
    asked: DnsFix,
    yes: bool,
) -> BridgeResult<()> {
    let (hosts, replace) = service::selection(deps.config, &asked).map_err(refused)?;
    let answer = service::answer(deps.dns, deps.config, deps.reach, true)
        .await
        .map_err(refused)?;
    if answer.reading != DnsReading::Read {
        show(out, &answer).map_err(written)?;
        return Err(refused(Refused::Unread(answer.reading, answer.message)));
    }
    let mut planned = 0;
    for host in answer
        .hosts
        .iter()
        .filter(|host| selected(&hosts, &host.host) && !host.plan.is_empty())
    {
        if host.needs_replace && !replace.contains(&host.host) {
            writeln!(
                out,
                "leave {}: {} (add --replace {} to replace it)",
                host.host,
                host.why.as_deref().unwrap_or_default(),
                host.host
            )
            .map_err(written)?;
            continue;
        }
        for change in &host.plan {
            planned += 1;
            writeln!(out, "{}: {}", host.host, change.describe()).map_err(written)?;
        }
    }
    if planned == 0 {
        writeln!(out, "Nothing to change.").map_err(written)?;
        return Ok(());
    }
    if !yes {
        write!(
            out,
            "Type yes to make {} change{} at {}: ",
            planned,
            if planned == 1 { "" } else { "s" },
            answer
                .provider
                .as_ref()
                .map_or("the provider", |provider| provider.provider_name.as_str())
        )
        .map_err(written)?;
        out.flush().map_err(written)?;
        let mut line = String::new();
        input
            .read_line(&mut line)
            .map_err(|error| BridgeError::new("input", error.to_string()))?;
        if line.trim() != "yes" {
            writeln!(out, "Nothing was changed.").map_err(written)?;
            return Ok(());
        }
    }
    let fixed = service::fix(
        deps.dns,
        deps.config,
        deps.reach,
        deps.accounts,
        BY,
        &asked,
        &Steps::kept(),
    )
    .await
    .map_err(refused)?;
    for done in &fixed.changed {
        writeln!(out, "done {}: {}", done.host, done.change.describe()).map_err(written)?;
    }
    for left in &fixed.left {
        writeln!(out, "left {}: {}", left.host, left.why).map_err(written)?;
    }
    show(out, &fixed.answer).map_err(written)
}

fn records(records: &[DnsRecord]) -> String {
    if records.is_empty() {
        return "nothing".into();
    }
    records
        .iter()
        .map(DnsRecord::describe)
        .collect::<Vec<_>>()
        .join(", ")
}

/// An answer as the operator reads it in a terminal.
fn show(out: &mut impl Write, answer: &DnsAnswer) -> std::io::Result<()> {
    writeln!(out, "{}", answer.message)?;
    if let Some(provider) = &answer.provider {
        writeln!(
            out,
            "provider: {} ({}){}",
            provider.label,
            provider.provider_name,
            answer
                .zone
                .as_ref()
                .map(|zone| format!(", zone {} ({})", zone.name, zone.status))
                .unwrap_or_default()
        )?;
    }
    for host in &answer.hosts {
        let state = match host.state {
            Some(DnsState::Right) => "right",
            Some(DnsState::Missing) => "missing",
            Some(DnsState::Elsewhere) => "elsewhere",
            None => "to set",
        };
        match host.state {
            Some(_) => writeln!(out, "  {state:<9} {} {}", host.host, records(&host.now))?,
            None => writeln!(
                out,
                "  {state:<9} {} {} (DNS only)",
                host.host,
                records(&host.want)
            )?,
        }
        if let Some(why) = &host.why {
            writeln!(out, "            {why}")?;
        }
        for change in &host.plan {
            writeln!(
                out,
                "            fix: {}{}",
                change.describe(),
                if change.replaces {
                    " (a replacement: --replace this host)"
                } else {
                    ""
                }
            )?;
        }
    }
    Ok(())
}
