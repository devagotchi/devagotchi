//! `devagotchi hub dns prove PROVIDER --domain DOMAIN`: one adapter run against its vendor's real
//! service with the operator's own credentials (`super::service::run`): a TXT record under a test
//! label made, read, changed and deleted, each step said as it went. The credentials are asked at
//! the terminal, a secret one without echo, or read from stdin one line each in the entry's order
//! (`--stdin`), as `providers connect` reads them; never from an argument or the environment,
//! and never kept: nothing is stored on the hub. It opens the adapter whatever
//! `dns.untried_adapters` says, since proving it is the point. `--json` prints the run with its
//! words, and the record of it `tests/dns_live.py` keeps (`record`, without them).

use std::ffi::OsString;
use std::io::Write;

use devagotchi_contracts::{BridgeError, BridgeResult};
use devagotchi_providers::{Kind, Provider};
use serde_json::json;

use super::model::{LABEL, Outcome, Run};
use super::service::{Asked, run};
use crate::deployment::dns::cli::DnsCommand;
use crate::engine::cli::Command;

const USAGE: &str = "dns prove is `devagotchi hub dns prove PROVIDER --domain DOMAIN [--label LABEL] [--stdin] [--json]`, PROVIDER a DNS catalog entry's id (cloudflare, porkbun, ...)";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ProveCommand {
    /// The DNS catalog entry's id.
    pub(crate) provider: String,
    /// The domain whose zone the record goes in.
    pub(crate) domain: String,
    /// The label under the zone; none: `_dns-proof`.
    pub(crate) label: Option<String>,
    /// The credentials one line each on stdin, not asked at the terminal.
    pub(crate) stdin: bool,
    /// The run printed as JSON.
    pub(crate) json: bool,
}

/// `prove PROVIDER …`, after the `prove`.
pub(crate) fn parse(args: Vec<OsString>) -> BridgeResult<Command> {
    let usage = || BridgeError::new("invalid_cli", USAGE);
    let mut args = args.into_iter();
    let provider = args
        .next()
        .and_then(|value| value.into_string().ok())
        .filter(|value| !value.starts_with('-'))
        .ok_or_else(usage)?;
    let (mut domain, mut label, mut stdin, mut json) = (None, None, false, false);
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--stdin") if !stdin => stdin = true,
            Some("--json") if !json => json = true,
            Some("--domain") if domain.is_none() => {
                domain = Some(
                    args.next()
                        .ok_or_else(usage)?
                        .to_string_lossy()
                        .into_owned(),
                )
            }
            Some("--label") if label.is_none() => {
                label = Some(
                    args.next()
                        .ok_or_else(usage)?
                        .to_string_lossy()
                        .into_owned(),
                )
            }
            _ => return Err(usage()),
        }
    }
    let domain = domain
        .filter(|domain| domain.contains('.'))
        .ok_or_else(usage)?;
    Ok(Command::Dns(DnsCommand::Prove(ProveCommand {
        provider,
        domain,
        label,
        stdin,
        json,
    })))
}

/// The DNS entry `id` that has an adapter.
fn entry(id: &str) -> BridgeResult<&'static Provider> {
    let provider = crate::ops::providers::cli::entry(id, Some(Kind::Dns))?;
    if crate::deployment::dns::zone::supports(provider) {
        Ok(provider)
    } else {
        Err(BridgeError::new(
            "dns_not_supported",
            format!("The hub has no adapter for {} to prove.", provider.name),
        ))
    }
}

/// Run it on this process's terminal or stdin, against the vendor itself.
pub(crate) fn run_command(command: ProveCommand) -> BridgeResult<()> {
    let provider = entry(&command.provider)?;
    let credentials = if command.stdin {
        crate::ops::providers::cli::read_lines(provider, &mut std::io::stdin().lock())?
    } else {
        crate::ops::providers::cli::ask(provider, &mut std::io::stderr())?
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("runtime", error.to_string()))?;
    let ran = runtime.block_on(async {
        let zone = crate::deployment::dns::zone::open(provider, &credentials, None)
            .map_err(|error| BridgeError::new("dns_failed", error.message()))?
            .ok_or_else(|| BridgeError::new("dns_not_supported", "no adapter"))?;
        let on =
            crate::commercial::tenancy::access::model::date_of(crate::engine::system::now_secs());
        Ok::<Run, BridgeError>(
            run(Asked {
                zone: &zone,
                domain: &command.domain,
                label: command.label.as_deref(),
                build: crate::ops::diagnostics::BUILD,
                on: &on,
            })
            .await,
        )
    })?;
    let mut out = std::io::stdout();
    report(&mut out, provider, &ran, command.json)
        .map_err(|error| BridgeError::new("output", error.to_string()))?;
    if ran.passed {
        Ok(())
    } else {
        Err(BridgeError::new(
            "dns_prove_failed",
            format!(
                "{} did not pass every step; its adapter stays behind dns.untried_adapters.",
                provider.name
            ),
        ))
    }
}

/// The run, step by step in words, or as JSON (`--json`).
pub(crate) fn report(
    out: &mut impl Write,
    provider: &Provider,
    ran: &Run,
    json: bool,
) -> std::io::Result<()> {
    if json {
        let body = json!({ "provider": provider.id, "run": ran, "record": ran.recorded() });
        return writeln!(out, "{body}");
    }
    writeln!(
        out,
        "{} ({}), a TXT record under {LABEL} unless --label named another:",
        provider.name, provider.id
    )?;
    for step in &ran.steps {
        let said = match step.outcome {
            Outcome::Done => "done",
            Outcome::Failed => "FAILED",
            Outcome::Skipped => "not reached",
        };
        writeln!(out, "  {:<7} {said:<11} {}", step.step.as_str(), step.words)?;
    }
    if ran.passed {
        writeln!(
            out,
            "Every step passed on {}. Record it in apps/hub/src/deployment/dns/zone/{}/proof.json (tests/dns_live.py --record does).",
            ran.build, provider.id
        )
    } else {
        writeln!(
            out,
            "Not every step passed: the adapter stays behind dns.untried_adapters."
        )
    }
}
