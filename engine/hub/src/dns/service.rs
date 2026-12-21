//! The service's DNS decisions, the one owner the endpoints and the command line call: which
//! hosts the service has and what each should hold, what the DNS provider in use holds
//! ([`answer`]), and setting them on the operator's say, each change on the home tenant's audit
//! chain before it is reported ([`fix`]).

use std::net::IpAddr;
use std::sync::{OnceLock, RwLock};

use devagotchi_contracts::BridgeError;
use devagotchi_providers::Kind;

use super::model::{
    Address, DnsAction, DnsAddress, DnsAnswer, DnsDone, DnsFix, DnsFixed, DnsHost, DnsLeft,
    DnsProviderInUse, DnsReading, DnsState, DnsZone, IPV4_ENV,
};
use super::plan::{self, Judged, Step};
use super::zone::model::{Found, NewRecord, ZoneError, plain};
use super::zone::{self, Zone};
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

    pub fn address(&self) -> Address {
        self.address.get().copied().unwrap_or_default()
    }

    fn base(&self) -> Option<String> {
        self.base.read().expect("dns base lock").clone()
    }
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
/// site and its `www.`, the app (`public_url`), sign-in, MCP, the API and the operations panel.
/// An IP address is no name to keep; without hosts, the app's alone.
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
    providers: &Providers,
    can_change: bool,
) -> Result<DnsAnswer, Refused> {
    Ok(read(dns, config, providers, can_change).await?.answer)
}

async fn read(
    dns: &Dns,
    config: &HubConfig,
    providers: &Providers,
    can_change: bool,
) -> Result<Reading, Refused> {
    let hosts = hosts_of(config);
    let address = dns.address();
    let want = address
        .ipv4
        .map(|ipv4| plan::wanted(ipv4, address.ipv6))
        .unwrap_or_default();
    let in_use = providers.in_use(Kind::Dns).await.map_err(Refused::Store)?;
    let mut answer = DnsAnswer {
        reading: DnsReading::Read,
        message: String::new(),
        provider: in_use.as_ref().map(|in_use| DnsProviderInUse {
            account: in_use.account.id.clone(),
            provider: in_use.provider.id.clone(),
            provider_name: in_use.provider.name.clone(),
            label: in_use.account.label.clone(),
            sets_records: zone::supports(in_use.provider),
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
    let zone = match zone::open(in_use.provider, &in_use.credentials, dns.base().as_deref()) {
        Ok(Some(zone)) => zone,
        Ok(None) => {
            let message = format!(
                "The hub cannot set {}'s records yet. Set each host's records there by hand, DNS only (not proxied), as listed.",
                in_use.provider.name
            );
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
    let found = match zone.find(&apex).await {
        Ok(Some(found)) => found,
        Ok(None) => {
            let message = format!(
                "{} holds no zone for {apex} that the {} account reaches. Add the domain to {} (its nameservers then point there), or connect a token limited to it.",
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
    let mut judged = Vec::new();
    for index in 0..answer.hosts.len() {
        let records = match zone.records(&found, &answer.hosts[index].host).await {
            Ok(records) => records,
            Err(error) => {
                let message = error.message().to_string();
                return stop(answer, reading_of(&error), message);
            }
        };
        let host = &mut answer.hosts[index];
        let one = plan::judge(&records, ipv4, address.ipv6);
        host.state = Some(one.state);
        host.now = one.now.clone();
        host.plan = one.steps.iter().map(|step| step.change.clone()).collect();
        host.needs_replace = one.needs_replace();
        host.why = one.why.clone();
        judged.push(one);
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
    if !found.active() {
        message.push_str(&format!(
            " {provider} says the zone is {}: its records are not answered until the domain's nameservers point at {provider}.",
            found.status
        ));
    }
    message
}

/// Set the service's records as `input` asks, as `by` (an account, or `server` for the host's
/// command line): only the service's hosts, only their address records, a replacement only at a
/// host `input.replace` names. Each change is on the home tenant's audit chain before it is
/// reported; the answer ends with the hosts as the provider holds them after.
pub(crate) async fn fix(
    dns: &Dns,
    config: &HubConfig,
    providers: &Providers,
    accounts: &Accounts,
    by: &str,
    input: &DnsFix,
) -> Result<DnsFixed, Refused> {
    let (hosts, replace) = selection(config, input)?;
    let _one = dns.fixing.lock().await;
    let home = accounts.home_tenant().await.map_err(Refused::Store)?;
    let reading = read(dns, config, providers, true).await?;
    let Some(ready) = reading.ready else {
        return Err(Refused::Unread(
            reading.answer.reading,
            reading.answer.message,
        ));
    };
    let (mut changed, mut left) = (Vec::new(), Vec::new());
    for (host, judged) in reading.answer.hosts.iter().zip(&ready.judged) {
        if judged.steps.is_empty() || !selected(&hosts, &host.host) {
            continue;
        }
        if judged.needs_replace() && !replace.contains(&host.host) {
            left.push(DnsLeft {
                host: host.host.clone(),
                why: format!(
                    "{} It was left as it is: replacing it moves {} to this server, and was not chosen.",
                    judged.why.as_deref().unwrap_or_default(),
                    host.host
                ),
            });
            continue;
        }
        for step in &judged.steps {
            if let Err(error) = apply(&ready, &host.host, step).await {
                return Err(Refused::Change(
                    reading_of(&error),
                    format!(
                        "{}At {}, {} was not done: {} Nothing after it was changed.",
                        done_so_far(&changed),
                        host.host,
                        step.change.describe(),
                        error.message()
                    ),
                ));
            }
            let event = match step.change.action {
                DnsAction::Create => "dns.create",
                DnsAction::Update => "dns.update",
                DnsAction::Delete => "dns.delete",
            };
            let detail = format!(
                "{}: {} at {}",
                host.host,
                step.change.describe(),
                ready.label
            );
            if let Err(error) = accounts.record(&home, by, event, &detail).await {
                eprintln!("devagotchi hub: dns: the audit chain refused {event}: {error}");
                return Err(Refused::Audit(format!(
                    "{}At {}, {} was made at the provider but the audit chain did not take it. Nothing after it was changed; try again in a minute.",
                    done_so_far(&changed),
                    host.host,
                    step.change.describe()
                )));
            }
            changed.push(DnsDone {
                host: host.host.clone(),
                change: step.change.clone(),
            });
        }
    }
    let answer = read(dns, config, providers, true).await?.answer;
    Ok(DnsFixed {
        changed,
        left,
        answer,
    })
}

/// `Made 2 changes (app.example.com: create A …; …). `, or nothing.
fn done_so_far(changed: &[DnsDone]) -> String {
    if changed.is_empty() {
        return String::new();
    }
    let each: Vec<String> = changed
        .iter()
        .map(|done| format!("{}: {}", done.host, done.change.describe()))
        .collect();
    format!(
        "Made {} change{} ({}). ",
        changed.len(),
        if changed.len() == 1 { "" } else { "s" },
        each.join("; ")
    )
}

/// One step at the provider.
async fn apply(ready: &Ready, host: &str, step: &Step) -> Result<(), ZoneError> {
    let record = NewRecord {
        kind: &step.change.record.kind,
        name: host,
        content: &step.change.record.content,
    };
    match (step.change.action, step.id.as_deref()) {
        (DnsAction::Create, _) => ready.zone.create(&ready.found, &record).await.map(drop),
        (DnsAction::Update, Some(id)) => ready
            .zone
            .overwrite(&ready.found, id, &record)
            .await
            .map(drop),
        (DnsAction::Delete, Some(id)) => ready.zone.delete(&ready.found, id).await,
        (_, None) => Err(ZoneError::Failed(
            "the plan named no record to change.".into(),
        )),
    }
}
