//! The service's DNS decisions, the one owner the endpoints and the command line call: which
//! hosts the service has and what each should hold, what the DNS provider in use holds
//! ([`answer`]), and setting them on the operator's say ([`fix`]): the act itself is
//! `super::act`'s, with the home tenant's audit chain as its ledger and every step said as it
//! happens.

use std::net::IpAddr;
use std::sync::{OnceLock, RwLock};

use devagotchi_contracts::BridgeError;
use devagotchi_providers::Kind;

use super::act::{self, Ledger, Steps, Stopped};
use super::model::{
    Address, DnsAddress, DnsAnswer, DnsFix, DnsFixed, DnsHost, DnsOutcome, DnsProviderInUse,
    DnsReading, DnsState, DnsStepKind, DnsZone, IPV4_ENV,
};
use super::plan::{self, Judged};
use super::zone::model::{Found, ZoneError, plain};
use super::zone::{self, Pending, Zone};
use crate::config::HubConfig;
use crate::identity::accounts::Accounts;
use crate::providers::service::Providers;

/// What the running hub keeps of its DNS: the server's address, read once at start, and one fix
/// at a time.
#[derive(Default)]
pub struct Dns {
    /// Unset: the hub does not know where its hosts point, and says so.
    address: OnceLock<Address>,
    /// Tests send every call to the provider to a stand-in here.
    base: RwLock<Option<String>>,
    /// A fix reads the records, then changes them: one at a time.
    fixing: tokio::sync::Mutex<()>,
    /// Where domains are registered, asked of RDAP (`super::domain`).
    rdap: super::domain::rdap::service::Rdap,
}

impl Dns {
    /// The running hub's: the address `env` names (`DEVAGOTCHI_HUB_PUBLIC_IPV4`, `_IPV6`).
    pub fn from_env(env: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        Ok(Self {
            address: OnceLock::from(Address::from_env(env)?),
            ..Self::default()
        })
    }

    /// Point the hosts at `address`, for the tests: once, on a hub that knows none yet.
    #[cfg(test)]
    pub(crate) fn point_at(&self, address: Address) {
        self.address.set(address).expect("no address yet");
    }

    /// Send every call to the provider to `base`, for the tests.
    #[cfg(test)]
    pub(crate) fn send_to(&self, base: &str) {
        *self.base.write().expect("dns base lock") = Some(base.to_string());
    }

    /// The hub's RDAP client (`super::domain::rdap`).
    pub(crate) fn rdap(&self) -> &super::domain::rdap::service::Rdap {
        &self.rdap
    }

    pub fn address(&self) -> Address {
        self.address.get().copied().unwrap_or_default()
    }

    fn base(&self) -> Option<String> {
        self.base.read().expect("dns base lock").clone()
    }

    /// Where a test sends every call to the DNS provider; none on a running hub. Another domain
    /// that sets records through the DNS provider in use (mail's) reaches the same stand-in.
    pub(crate) fn provider_base(&self) -> Option<String> {
        self.base()
    }
}

/// How the hub reaches the DNS provider in use, for one caller: the hub's provider accounts, and
/// whether the adapters not yet run against their vendor open for them (`dns.untried_adapters`;
/// off, such a provider reads as one the hub has no adapter for, its records listed to set by
/// hand).
#[derive(Clone, Copy)]
pub(crate) struct Reach<'a> {
    pub(crate) providers: &'a Providers,
    pub(crate) untried: bool,
}

/// Why something was refused.
#[derive(Debug)]
pub(crate) enum Refused {
    /// The hub's store did not answer (logged by the caller).
    Store(BridgeError),
    /// A host a fix names is not one of the service's, or is not among those it sets.
    UnknownHost(String),
    /// The provider was not read, as the answer says: why, and what to do.
    Unread(DnsReading, String),
    /// A change at the provider failed (`Refused` or `Failed`); those before it were made and
    /// recorded, and the words say which.
    Change(DnsReading, String),
    /// The audit chain did not take a change (logged); nothing after it was changed.
    Audit(String),
}

impl Refused {
    /// The refusal's code, as the endpoint answers it and the command line says it.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Refused::Store(_) | Refused::Audit(_) => "issuer_unavailable",
            Refused::UnknownHost(_) => "unknown_host",
            Refused::Unread(reading, _) | Refused::Change(reading, _) => match reading {
                DnsReading::NoNames => "dns_no_names",
                DnsReading::NoAddress => "dns_no_address",
                DnsReading::NoProvider => "dns_no_provider",
                DnsReading::NotSupported => "dns_not_supported",
                DnsReading::NoZone => "dns_no_zone",
                DnsReading::Refused => "dns_refused",
                DnsReading::Read | DnsReading::Failed => "dns_failed",
            },
        }
    }

    /// What it says to the operator.
    pub(crate) fn message(&self) -> String {
        match self {
            Refused::Store(_) => {
                "The hub could not reach its store. Nothing was changed; try again in a minute."
                    .into()
            }
            Refused::UnknownHost(message)
            | Refused::Unread(_, message)
            | Refused::Change(_, message)
            | Refused::Audit(message) => message.clone(),
        }
    }
}

/// The hosts `input` sets and those it lets be replaced, each checked to be one of the service's
/// (`plain`), and each replaced one among those set; empty hosts: all of them.
pub(crate) fn selection(
    config: &HubConfig,
    input: &DnsFix,
) -> Result<(Vec<String>, Vec<String>), Refused> {
    let service: Vec<String> = hosts_of(config).into_iter().map(|(_, host)| host).collect();
    let named = |list: &[String]| -> Result<Vec<String>, Refused> {
        list.iter()
            .map(|host| {
                let host = plain(host);
                if service.contains(&host) {
                    Ok(host)
                } else {
                    Err(Refused::UnknownHost(format!(
                        "{host:?} is not one of the service's hosts ({}). Nothing was changed.",
                        service.join(", ")
                    )))
                }
            })
            .collect()
    };
    let hosts = named(&input.hosts)?;
    let replace = named(&input.replace)?;
    if let Some(stray) = replace
        .iter()
        .find(|host| !hosts.is_empty() && !hosts.contains(host))
    {
        return Err(Refused::UnknownHost(format!(
            "replace names {stray}, which this fix does not set: add it to the hosts too. Nothing was changed."
        )));
    }
    Ok((hosts, replace))
}

/// Whether `host` is among `hosts`, where none means all.
pub(crate) fn selected(hosts: &[String], host: &str) -> bool {
    hosts.is_empty() || hosts.iter().any(|named| named == host)
}

/// Each of the service's hosts with what it is for, from the hub's hosts (`config::hosts`): the
/// site and its `www.`, the app (`public_url`), sign-in, MCP, the API and the operations panel;
/// and on a hosted hub, the wildcard under each suffix the spaces' addresses are made on
/// (`*.hub.example.com`, role `spaces`), so every space's address reaches this server the moment
/// the space is made. An IP address is no name to keep; without hosts, the app's alone.
pub(crate) fn hosts_of(config: &HubConfig) -> Vec<(&'static str, String)> {
    let mut hosts = Vec::new();
    if let Some(split) = &config.hosts {
        hosts.push(("site", split.site.clone()));
        hosts.push(("www", format!("www.{}", split.site)));
    }
    if let Some(app) = crate::config::url_host(&config.public_url) {
        hosts.push(("app", app));
    }
    if let Some(split) = &config.hosts {
        hosts.push(("auth", split.auth.clone()));
        hosts.push(("mcp", split.mcp.clone()));
        hosts.push(("api", split.api.clone()));
        if let Some(ops) = &split.ops {
            hosts.push(("ops", ops.clone()));
        }
    }
    for suffix in config.tenant_suffixes() {
        hosts.push(("spaces", format!("*.{suffix}")));
    }
    hosts.retain(|(_, host)| host.contains('.') && host.parse::<IpAddr>().is_err());
    hosts
}

/// What a read came to, and with it read, what a fix changes.
struct Reading {
    answer: DnsAnswer,
    ready: Option<Ready>,
}

/// The provider read: its zone, and each host's records judged (in `answer.hosts`' order).
struct Ready {
    zone: Zone,
    found: Found,
    judged: Vec<Judged>,
    label: String,
}

fn reading_of(error: &ZoneError) -> DnsReading {
    match error {
        ZoneError::Refused(_) => DnsReading::Refused,
        ZoneError::Failed(_) => DnsReading::Failed,
    }
}

/// The service's hosts and their records at the DNS provider in use, for someone who may
/// (`can_change`) or may not set them.
pub(crate) async fn answer(
    dns: &Dns,
    config: &HubConfig,
    reach: Reach<'_>,
    can_change: bool,
) -> Result<DnsAnswer, Refused> {
    Ok(read(dns, config, reach, can_change, &Steps::kept())
        .await?
        .answer)
}

async fn read(
    dns: &Dns,
    config: &HubConfig,
    reach: Reach<'_>,
    can_change: bool,
    steps: &Steps,
) -> Result<Reading, Refused> {
    let hosts = hosts_of(config);
    let address = dns.address();
    let want = address
        .ipv4
        .map(|ipv4| plan::wanted(ipv4, address.ipv6))
        .unwrap_or_default();
    let in_use = (reach.providers.in_use(Kind::Dns).await).map_err(Refused::Store)?;
    // An adapter not yet run against its vendor opens only while its flag is on for the caller.
    let opens = |provider: &devagotchi_providers::Provider| {
        zone::supports(provider) && (reach.untried || zone::tried(provider))
    };
    let mut answer = DnsAnswer {
        reading: DnsReading::Read,
        message: String::new(),
        provider: in_use.as_ref().map(|in_use| DnsProviderInUse {
            account: in_use.account.id.clone(),
            provider: in_use.provider.id.clone(),
            provider_name: in_use.provider.name.clone(),
            label: in_use.account.label.clone(),
            sets_records: opens(in_use.provider),
        }),
        address: DnsAddress {
            ipv4: address.ipv4.map(|ip| ip.to_string()),
            ipv6: address.ipv6.map(|ip| ip.to_string()),
        },
        zone: None,
        hosts: hosts
            .iter()
            .map(|(role, host)| DnsHost {
                host: host.clone(),
                role: (*role).to_string(),
                state: None,
                now: Vec::new(),
                want: want.clone(),
                plan: Vec::new(),
                needs_replace: false,
                why: None,
            })
            .collect(),
        can_change,
    };
    let stop = |mut answer: DnsAnswer, reading: DnsReading, message: String| {
        answer.reading = reading;
        answer.message = message;
        Ok(Reading {
            answer,
            ready: None,
        })
    };
    if hosts.is_empty() {
        let message = format!(
            "This hub is reached at {}, which is no name: there are no DNS records to keep. Give it a domain first (install.sh --domain).",
            config.public_url
        );
        return stop(answer, DnsReading::NoNames, message);
    }
    let Some(ipv4) = address.ipv4 else {
        let message = format!(
            "The server's public IPv4 address is not set, so the hub does not know where its hosts point. Set {IPV4_ENV} where the hub is deployed (install.sh --ip ADDRESS) and restart it."
        );
        return stop(answer, DnsReading::NoAddress, message);
    };
    let Some(in_use) = in_use else {
        let message = format!(
            "No DNS provider is in use. Connect one in Cloud Admin › Settings › Providers (on the server: devagotchi hub providers connect cloudflare), or set each host's records by hand where the domain's DNS is answered: an A record to {ipv4}, DNS only."
        );
        return stop(answer, DnsReading::NoProvider, message);
    };
    let opened = if opens(in_use.provider) {
        zone::open(in_use.provider, &in_use.credentials, dns.base().as_deref())
    } else {
        Ok(None)
    };
    let zone = match opened {
        Ok(Some(zone)) => zone,
        Ok(None) => {
            // An adapter there is, not yet run against its vendor (`dns.untried_adapters` off).
            let message = if zone::supports(in_use.provider) {
                format!(
                    "Setting {}'s records from here is not available on this hub yet. Set each host's records there by hand, DNS only (not proxied), as listed.",
                    in_use.provider.name
                )
            } else {
                format!(
                    "The hub cannot set {}'s records yet. Set each host's records there by hand, DNS only (not proxied), as listed.",
                    in_use.provider.name
                )
            };
            return stop(answer, DnsReading::NotSupported, message);
        }
        Err(error) => {
            let message = error.message().to_string();
            return stop(answer, reading_of(&error), message);
        }
    };
    let apex = match &config.hosts {
        Some(split) => split.site.clone(),
        None => hosts[0].1.clone(),
    };
    let found = match act::find(&zone, &apex, steps).await {
        Ok(Some(found)) => found,
        Ok(None) => {
            let message = format!(
                "{} holds no zone for {apex} that the {} account reaches. Add the domain to {} (its nameservers then point there), or connect credentials that reach it.",
                zone.provider_name(),
                in_use.account.label,
                zone.provider_name()
            );
            return stop(answer, DnsReading::NoZone, message);
        }
        Err(error) => {
            let message = error.message().to_string();
            return stop(answer, reading_of(&error), message);
        }
    };
    answer.zone = Some(DnsZone {
        name: found.name.clone(),
        status: found.status.clone(),
    });
    let names: Vec<String> = answer.hosts.iter().map(|host| host.host.clone()).collect();
    let judged = match act::judge(&zone, &found, &names, ipv4, address.ipv6, steps).await {
        Ok(judged) => judged,
        Err(error) => {
            let message = error.message().to_string();
            return stop(answer, reading_of(&error), message);
        }
    };
    for (host, one) in answer.hosts.iter_mut().zip(&judged) {
        host.state = Some(one.state);
        host.now = one.now.clone();
        host.plan = one.steps.iter().map(|step| step.change.clone()).collect();
        host.needs_replace = one.needs_replace();
        host.why = one.why.clone();
    }
    answer.message = summary(&answer, &found, zone.provider_name());
    Ok(Reading {
        answer,
        ready: Some(Ready {
            zone,
            found,
            judged,
            label: in_use.account.label,
        }),
    })
}

/// What a read found, in a sentence or two.
fn summary(answer: &DnsAnswer, found: &Found, provider: &str) -> String {
    let wrong = answer
        .hosts
        .iter()
        .filter(|host| host.state != Some(DnsState::Right))
        .count();
    let mut message = if wrong == 0 {
        format!(
            "Every host points at this server, DNS only, in {provider}'s zone {}.",
            found.name
        )
    } else {
        format!(
            "{wrong} of {} hosts need a change in {provider}'s zone {}.",
            answer.hosts.len(),
            found.name
        )
    };
    if found.answering() == Some(false) {
        message.push_str(&format!(
            " {provider} says the zone is {}: its records are not answered until the domain's nameservers point at {provider}.",
            found.status
        ));
    }
    message
}

/// The home tenant's audit chain, as a fix's ledger: each change by `by`.
struct Chain<'a> {
    accounts: &'a Accounts,
    home: String,
    by: &'a str,
}

impl Ledger for Chain<'_> {
    fn record<'a>(&'a self, event: &'a str, detail: &'a str) -> Pending<'a, ()> {
        Box::pin(async move {
            self.accounts
                .record(&self.home, self.by, event, detail)
                .await
                .map_err(|error| {
                    tracing::error!(target: "hub", "dns: the audit chain refused {event}: {error}");
                    ZoneError::Failed(error.to_string())
                })
        })
    }
}

/// Set the service's records as `input` asks, as `by` (an account, or `server` for the host's
/// command line): only the service's hosts, only their address records, a replacement only at a
/// host `input.replace` names. Each change is on the home tenant's audit chain before it is
/// reported, and each step is said to `steps` as it happens; the answer ends with the hosts as
/// the provider holds them after.
pub(crate) async fn fix(
    dns: &Dns,
    config: &HubConfig,
    reach: Reach<'_>,
    accounts: &Accounts,
    by: &str,
    input: &DnsFix,
    steps: &Steps,
) -> Result<DnsFixed, Refused> {
    let (hosts, replace) = selection(config, input)?;
    let _one = dns.fixing.lock().await;
    let home = accounts.home_tenant().await.map_err(Refused::Store)?;
    let reading = read(dns, config, reach, true, steps).await?;
    let Some(ready) = reading.ready else {
        return Err(Refused::Unread(
            reading.answer.reading,
            reading.answer.message,
        ));
    };
    let planned: Vec<(String, Judged)> = reading
        .answer
        .hosts
        .iter()
        .map(|host| host.host.clone())
        .zip(ready.judged)
        .collect();
    let ledger = Chain { accounts, home, by };
    let fix = act::Fix {
        planned: &planned,
        hosts: &hosts,
        replace: &replace,
        account: &ready.label,
        ledger: &ledger,
    };
    let (changed, left) = act::apply(&ready.zone, &ready.found, fix, steps)
        .await
        .map_err(|stopped| match stopped {
            Stopped::Change(error, words) => Refused::Change(reading_of(&error), words),
            Stopped::Audit(words) => Refused::Audit(words),
        })?;
    let answer = read(dns, config, reach, true, &Steps::kept()).await?.answer;
    steps.say(
        DnsStepKind::Check,
        None,
        if answer.reading == DnsReading::Read {
            DnsOutcome::Done
        } else {
            DnsOutcome::Failed
        },
        format!("Read the records again: {}", answer.message),
    );
    Ok(DnsFixed {
        changed,
        left,
        steps: steps.taken(),
        answer,
    })
}
