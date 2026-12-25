//! `devagotchi hub dns domain`: what the hub understands of a domain, on any server and before
//! any hub is installed (the setup guide's first look at the operator's domain): who answers its
//! DNS, where it is registered and until when, and what to do next, with the pages. The domain
//! is `--name`, else the service's own from `--config`. Nothing is kept and no account is used:
//! the resolver (`DEVAGOTCHI_HUB_RESOLVERS`, else `/etc/resolv.conf`) and RDAP are asked, and the
//! advice is for no DNS provider in use, the adapters opened as this build releases them.

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{DomainAnswer, DomainReading, day};
use super::rdap::service::Rdap;
use super::service::{Asker, facts, judge, own_domain};
use crate::commercial::tenancy::address::lookup::service::Resolver;
use crate::deployment::dns::cli::DnsCommand;
use crate::engine::cli::Command;

const USAGE: &str =
    "dns domain is `devagotchi hub dns domain (--name DOMAIN | --config ABS_JSON) [--json]`";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct DomainCommand {
    pub(crate) name: Option<String>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) json: bool,
}

/// `domain …`, after the `domain`.
pub(crate) fn parse(args: Vec<OsString>) -> BridgeResult<Command> {
    let usage = || BridgeError::new("invalid_cli", USAGE);
    let (mut name, mut config, mut json) = (None, None, false);
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--json") if !json => json = true,
            Some("--name") if name.is_none() => {
                name = Some(
                    args.next()
                        .ok_or_else(usage)?
                        .to_string_lossy()
                        .into_owned(),
                )
            }
            Some("--config") if config.is_none() => {
                config = Some(PathBuf::from(args.next().ok_or_else(usage)?))
            }
            _ => return Err(usage()),
        }
    }
    match (&name, &config) {
        (Some(name), _) if !name.contains('.') => Err(usage()),
        (None, None) => Err(usage()),
        (_, Some(config)) if !config.is_absolute() => Err(usage()),
        _ => Ok(Command::Dns(DnsCommand::Domain(DomainCommand {
            name,
            config,
            json,
        }))),
    }
}

/// Look it up and say it on stdout.
pub(crate) fn run(command: DomainCommand) -> BridgeResult<()> {
    let name = match (command.name, &command.config) {
        (Some(name), _) => name,
        (None, Some(config)) => own_domain(&crate::engine::config::read(config)?).ok_or_else(|| {
            BridgeError::new(
                "dns_no_names",
                "This hub is reached at an IP address only: there is no domain to look up. Give it a domain first (install.sh --domain), or name one with --name.",
            )
        })?,
        (None, None) => return Err(BridgeError::new("invalid_cli", USAGE)),
    };
    let resolver = Resolver::from_env(
        |key| std::env::var(key).ok(),
        std::fs::read_to_string("/etc/resolv.conf").ok().as_deref(),
    )
    .map_err(|why| BridgeError::new("invalid_config", why))?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
    let found = runtime.block_on(facts(&resolver, &Rdap::default(), &name));
    let now = crate::engine::system::now_secs();
    let today = crate::commercial::tenancy::access::model::date_of(now);
    let soon = crate::commercial::tenancy::access::model::date_of(now + 30 * 24 * 60 * 60);
    let answer = judge(
        found,
        Asker {
            in_use: None,
            untried: false,
            today: &today,
            soon: &soon,
        },
    );
    let mut out = std::io::stdout();
    show(&mut out, &answer, command.json)
        .map_err(|error| BridgeError::new("output", error.to_string()))
}

/// The answer in words, a line per fact, or as JSON.
pub(crate) fn show(out: &mut impl Write, answer: &DomainAnswer, json: bool) -> std::io::Result<()> {
    if json {
        return writeln!(out, "{}", serde_json::to_string(answer).unwrap_or_default());
    }
    writeln!(out, "{}", answer.message)?;
    let dns = &answer.dns;
    if let Some(host) = &dns.host {
        writeln!(
            out,
            "  DNS host:    {} ({})",
            host.name,
            dns.nameservers.join(", ")
        )?;
        if let Some(connect) = &host.connect {
            writeln!(out, "  connect it:  {} ({})", connect.url, connect.label)?;
        }
    } else if dns.reading != DomainReading::Read {
        writeln!(out, "  DNS host:    not known: {}", dns.message)?;
    }
    let registration = &answer.registration;
    match &registration.registrar {
        Some(registrar) => writeln!(
            out,
            "  registrar:   {}{}",
            registrar.name,
            registrar
                .iana_id
                .map(|id| format!(" (IANA {id})"))
                .unwrap_or_default()
        )?,
        None => writeln!(out, "  registrar:   not known: {}", registration.message)?,
    }
    if let Some(expires) = &registration.expires {
        writeln!(out, "  expires:     {}", day(expires))?;
    }
    if let Some(why) = &answer.why_dns_host {
        writeln!(out, "  which one:   {why}")?;
    }
    if let Some(moving) = &answer.moving {
        writeln!(out, "  move to:     {}", moving.to_name)?;
        for (what, link) in [
            ("add it", &moving.add),
            ("connect it", &moving.connect),
            ("change at", &moving.change_at),
        ] {
            if let Some(link) = link {
                writeln!(out, "  {what:<11}  {} ({})", link.url, link.label)?;
            }
        }
    }
    Ok(())
}
