//! A domain understood: its nameservers through the hub's resolver (the nearest name at or above
//! it with NS records), matched to the DNS catalog's nameserver patterns (or a registrar's own
//! DNS); its registration from RDAP; and, judged for the person asking (the DNS provider in use,
//! whether an untried adapter opens for them), what to do next, in words, with the pages.

use devagotchi_providers::{
    Kind, NAMESERVERS_LINK, Provider, Registrar, dns_for_nameservers, of_kind, registered,
    registrar_by_iana, registrar_for_nameservers,
};

use super::model::{
    DomainAnswer, DomainDns, DomainHost, DomainLink, DomainMove, DomainNext, DomainReading,
    DomainRegistrar, DomainRegistration, NameserversFrom, day,
};
use super::rdap::service::{Lookup, Rdap};
use crate::commercial::tenancy::address::lookup::service::Resolver;
use crate::deployment::dns::model::DnsReading;
use crate::deployment::dns::service::{Dns, Reach, Refused};
use crate::deployment::dns::zone::{
    self,
    model::{plain, zone_candidates},
};
use crate::engine::config::HubConfig;

/// What a lookup found, before it is judged for anyone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub name: String,
    pub dns: DomainDns,
    pub registration: DomainRegistration,
}

/// Who asks: the DNS provider in use (its catalog id) and whether the adapters not yet proven
/// open for them (`dns.untried_adapters`), and today (`YYYY-MM-DD`), for an expiry near.
#[derive(Debug, Clone, Copy)]
pub struct Asker<'a> {
    pub in_use: Option<&'a str>,
    pub untried: bool,
    pub today: &'a str,
    /// Thirty days from today, `YYYY-MM-DD`.
    pub soon: &'a str,
}

/// The zone that holds `name` and its nameservers: `name`, then each parent down to two labels,
/// the first with NS records of its own.
async fn delegation(
    resolver: &Resolver,
    name: &str,
) -> Result<Option<(String, Vec<String>)>, String> {
    for candidate in zone_candidates(name) {
        let mut servers = resolver.ns(&candidate).await?;
        if !servers.is_empty() {
            servers.sort();
            servers.dedup();
            return Ok(Some((candidate, servers)));
        }
    }
    Ok(None)
}

/// What the resolver and RDAP say of `name`. Neither failing stops the other; the registry's
/// nameservers stand in when the resolver cannot be asked.
pub async fn facts(resolver: &Resolver, rdap: &Rdap, name: &str) -> Facts {
    let name = plain(name);
    let (delegated, lookup) = tokio::join!(delegation(resolver, &name), rdap.lookup(&name));
    let registration = registration_of(lookup);
    let mut dns = DomainDns {
        reading: DomainReading::Read,
        zone: None,
        nameservers: Vec::new(),
        from: None,
        host: None,
        message: String::new(),
    };
    match delegated {
        Ok(Some((zone, servers))) => {
            dns.zone = Some(zone);
            dns.nameservers = servers;
            dns.from = Some(NameserversFrom::Resolver);
        }
        Ok(None) => {
            dns.reading = DomainReading::NotFound;
            dns.message = format!("No nameserver answers for {name} or any domain above it.");
        }
        Err(why) if !registration.nameservers.is_empty() => {
            dns.zone = registration.domain.clone();
            dns.nameservers = registration.nameservers.clone();
            dns.from = Some(NameserversFrom::Registry);
            dns.message = format!(
                "The resolver could not be asked ({why}); these are the nameservers the registry delegates the domain to."
            );
        }
        Err(why) => {
            dns.reading = DomainReading::Failed;
            dns.message = format!("Its nameservers could not be read: {why}.");
        }
    }
    let sponsor = match registration.reading {
        DomainReading::Read => Some(
            registration
                .registrar
                .as_ref()
                .and_then(|registrar| registrar.entry.as_deref()),
        ),
        _ => None,
    };
    dns.host = (!dns.nameservers.is_empty()).then(|| host_of(&dns.nameservers, sponsor));
    Facts {
        name,
        dns,
        registration,
    }
}

fn registration_of(lookup: Lookup) -> DomainRegistration {
    let mut out = DomainRegistration {
        reading: DomainReading::Read,
        domain: None,
        registrar: None,
        status: Vec::new(),
        registered: None,
        expires: None,
        nameservers: Vec::new(),
        source: None,
        message: String::new(),
    };
    match lookup {
        Lookup::Found {
            registration,
            source,
        } => {
            out.registrar = registration.registrar.map(|sponsor| {
                let entry = sponsor.iana_id.and_then(registrar_by_iana);
                DomainRegistrar {
                    name: sponsor.name,
                    iana_id: sponsor.iana_id,
                    entry: entry.map(|entry| entry.id.clone()),
                    dns: entry.and_then(|entry| entry.dns.clone()),
                    nameservers: entry
                        .and_then(|entry| registrar_link(entry, &registration.domain)),
                }
            });
            out.domain = Some(registration.domain);
            out.status = registration.status;
            out.registered = registration.registered;
            out.expires = registration.expires;
            out.nameservers = registration.nameservers;
            out.source = Some(source);
        }
        Lookup::NotRegistered { registry } => {
            out.reading = DomainReading::NotFound;
            out.message =
                format!("The registry's RDAP service ({registry}) holds no registration of it.");
        }
        Lookup::NoService { tld } => {
            out.reading = DomainReading::NoService;
            out.message = format!(
                "No RDAP service over HTTPS answers for .{tld} (IANA's registry names none), so its registrar is not known here."
            );
        }
        Lookup::Failed(why) => {
            out.reading = DomainReading::Failed;
            out.message = format!("Its registration could not be read: {why}.");
        }
    }
    out
}

/// A link of an entry's, `{domain}` filled in.
fn link(
    url: Option<&str>,
    label: Option<&str>,
    domain: &str,
    fallback: String,
) -> Option<DomainLink> {
    url.map(|url| DomainLink {
        url: url.replace("{domain}", domain),
        label: label.map(str::to_string).unwrap_or(fallback),
    })
}

fn connect_link(provider: &Provider, domain: &str) -> Option<DomainLink> {
    link(
        provider.link_url("create"),
        provider.links.get("create").map(|link| link.label.as_str()),
        domain,
        format!("Make {}'s credential here", provider.name),
    )
}

fn registrar_link(registrar: &Registrar, domain: &str) -> Option<DomainLink> {
    let found = registrar.links.get(NAMESERVERS_LINK)?;
    link(Some(&found.url), Some(&found.label), domain, String::new())
}

/// The DNS host of `nameservers`: a DNS catalog entry, a registrar's own DNS, or the
/// nameservers' own domain. A registrar's own nameservers may serve other providers' domains too
/// (Squarespace says so of its own), so they name the registrar only when RDAP does not name
/// another (`sponsor`: the registrar catalog id RDAP gave, `Some(None)` for one not in the
/// catalog, none when RDAP was not read). Judged later for who asks (`in_use`, `sets_records`).
fn host_of(nameservers: &[String], sponsor: Option<Option<&str>>) -> DomainHost {
    if let Some(provider) = dns_for_nameservers(nameservers) {
        return DomainHost {
            provider: Some(provider.id.clone()),
            name: provider.name.clone(),
            adapter: zone::supports(provider),
            sets_records: false,
            in_use: false,
            connect: None,
            registrar: None,
        };
    }
    if let Some(registrar) = registrar_for_nameservers(nameservers)
        .filter(|registrar| sponsor.is_none_or(|sponsor| sponsor == Some(registrar.id.as_str())))
    {
        return DomainHost {
            provider: None,
            name: registrar.name.clone(),
            adapter: false,
            sets_records: false,
            in_use: false,
            connect: None,
            registrar: Some(registrar.id.clone()),
        };
    }
    let own = nameservers
        .first()
        .and_then(|server| registered(&format!("https://{server}")))
        .unwrap_or_else(|| nameservers.join(", "));
    DomainHost {
        provider: None,
        name: own,
        adapter: false,
        sets_records: false,
        in_use: false,
        connect: None,
        registrar: None,
    }
}

/// Whether the hub sets `provider`'s records for the asker.
fn opens(provider: &Provider, asker: &Asker<'_>) -> bool {
    zone::supports(provider) && (asker.untried || zone::tried(provider))
}

fn dns_entry(id: &str) -> Option<&'static Provider> {
    devagotchi_providers::find(Kind::Dns, id)
}

/// Where the nameservers move to: the provider in use when the hub sets its records, else the
/// catalog's recommended DNS host.
fn destination(facts: &Facts, asker: &Asker<'_>) -> DomainMove {
    let to = asker
        .in_use
        .and_then(dns_entry)
        .filter(|provider| opens(provider, asker))
        .or_else(|| of_kind(Kind::Dns).find(|provider| provider.recommended))
        .or_else(|| of_kind(Kind::Dns).next())
        .expect("the DNS catalog has entries");
    let domain = facts.dns.zone.as_deref().unwrap_or(&facts.name);
    let registrar = facts.registration.registrar.as_ref();
    DomainMove {
        to: to.id.clone(),
        to_name: to.name.clone(),
        add: link(
            to.links.get("zone").map(|link| link.url.as_str()),
            to.links.get("zone").map(|link| link.label.as_str()),
            domain,
            String::new(),
        ),
        connect: connect_link(to, domain),
        change_at: registrar.and_then(|registrar| registrar.nameservers.clone()),
        registrar: registrar.map(|registrar| registrar.name.clone()),
    }
}

/// The facts judged for `asker`: the host's state for them, what to do next, and the words.
pub fn judge(mut facts: Facts, asker: Asker<'_>) -> DomainAnswer {
    let domain = facts.dns.zone.clone().unwrap_or_else(|| facts.name.clone());
    if let Some(host) = facts.dns.host.as_mut()
        && let Some(provider) = host.provider.as_deref().and_then(dns_entry)
    {
        host.sets_records = opens(provider, &asker);
        host.in_use = asker.in_use == Some(provider.id.as_str());
        host.connect = connect_link(provider, &domain);
    }
    let host = facts.dns.host.clone();
    let in_use_elsewhere = asker
        .in_use
        .filter(|id| host.as_ref().and_then(|host| host.provider.as_deref()) != Some(*id));
    let next = match (&facts.dns.reading, &host) {
        (DomainReading::NotFound, _) => DomainNext::Register,
        (_, None) => DomainNext::Unknown,
        (_, Some(host)) if host.provider.is_none() || !host.adapter => DomainNext::MoveNameservers,
        (_, Some(_)) if in_use_elsewhere.is_some() => DomainNext::Elsewhere,
        (_, Some(host)) if !host.sets_records => DomainNext::ByHand,
        (_, Some(host)) if host.in_use => DomainNext::Ready,
        (_, Some(_)) => DomainNext::Connect,
    };
    // Moving to the host that answers already is no move.
    let moving = matches!(
        next,
        DomainNext::MoveNameservers | DomainNext::Elsewhere | DomainNext::ByHand
    )
    .then(|| destination(&facts, &asker))
    .filter(|moving| {
        host.as_ref().and_then(|host| host.provider.as_deref()) != Some(moving.to.as_str())
    });
    let why_dns_host = why_dns_host(&facts);
    let message = words(&facts, &asker, next, moving.as_ref());
    DomainAnswer {
        name: facts.name,
        dns: facts.dns,
        registration: facts.registration,
        next,
        message,
        why_dns_host,
        moving,
    }
}

/// When the registrar is not the DNS host: which one the hub needs, and why.
fn why_dns_host(facts: &Facts) -> Option<String> {
    let host = facts.dns.host.as_ref()?;
    let registrar = facts.registration.registrar.as_ref()?;
    let same = match (
        &registrar.dns,
        &host.provider,
        &registrar.entry,
        &host.registrar,
    ) {
        (Some(dns), Some(provider), _, _) => dns == provider,
        (_, _, Some(entry), Some(own)) => entry == own,
        _ => false,
    };
    (!same).then(|| {
        format!(
            "The hub needs {host}, not {registrar}: {host} answers the domain's DNS, so the records the service needs are set there. {registrar} holds the registration and says which nameservers answer; a change at {registrar} moves where DNS is answered, not the records themselves.",
            host = host.name,
            registrar = registrar.name
        )
    })
}

/// When the nameservers matched a DNS entry and are also the registrar's own DNS (Google's
/// `googledomains.com` servers answer Google Cloud DNS's zones and domains moved from Google
/// Domains to Squarespace alike): which of the two holds the zone is the account's to say.
fn shared_with_registrar(facts: &Facts) -> Option<String> {
    let host = facts.dns.host.as_ref()?;
    host.provider.as_ref()?;
    let entry = facts.registration.registrar.as_ref()?.entry.as_deref()?;
    let registrar =
        registrar_for_nameservers(&facts.dns.nameservers).filter(|own| own.id == entry)?;
    Some(format!(
        "{registrar} answers its own customers' DNS on these nameservers too: if no {host} account holds the zone, the domain's DNS is at {registrar}, which has no API the service reaches.",
        registrar = registrar.name,
        host = host.name
    ))
}

fn words(
    facts: &Facts,
    asker: &Asker<'_>,
    next: DomainNext,
    moving: Option<&DomainMove>,
) -> String {
    let name = &facts.name;
    let mut said = Vec::new();
    match &facts.dns.host {
        Some(host) => said.push(format!(
            "{name}'s DNS is answered by {} ({}).",
            host.name,
            facts.dns.nameservers.join(", ")
        )),
        None => said.push(facts.dns.message.clone()),
    }
    if let Some(shared) = shared_with_registrar(facts) {
        said.push(shared);
    }
    let registration = &facts.registration;
    match (&registration.registrar, &registration.expires) {
        (Some(registrar), Some(expires)) => {
            said.push(format!(
                "It is registered at {}, until {}.",
                registrar.name,
                day(expires)
            ));
            if day(expires) < asker.today {
                said.push(format!("It has expired: renew it at {}.", registrar.name));
            } else if day(expires) <= asker.soon {
                said.push(format!(
                    "It expires within thirty days: renew it at {}.",
                    registrar.name
                ));
            }
        }
        (Some(registrar), None) => said.push(format!("It is registered at {}.", registrar.name)),
        (None, _) if registration.reading == DomainReading::Read => {
            said.push("Its registry does not name its registrar.".into())
        }
        (None, _) => said.push(registration.message.clone()),
    }
    let host = facts
        .dns
        .host
        .as_ref()
        .map(|host| host.name.as_str())
        .unwrap_or_default();
    said.push(match next {
        DomainNext::Ready => format!("{host} is the DNS provider in use, and the hub sets its records."),
        DomainNext::Connect => format!("Connect {host} in Providers, and the hub sets its records."),
        DomainNext::ByHand => match moving {
            Some(moving) => format!("The hub cannot set {host}'s records on this server yet: set them there by hand, or point the nameservers at {}.", moving.to_name),
            None => format!("The hub cannot set {host}'s records on this server yet: set them there by hand."),
        },
        DomainNext::MoveNameservers => {
            let to = moving.map(|moving| moving.to_name.as_str()).unwrap_or("a DNS host the hub knows");
            let at = moving.and_then(|moving| moving.registrar.as_deref()).map(|at| format!(" at {at}")).unwrap_or_default();
            format!("The hub cannot set records at {host}: add {name} to {to}, then change its nameservers{at} to the ones {to} gives.")
        }
        DomainNext::Elsewhere => {
            let in_use = asker.in_use.and_then(dns_entry).map(|provider| provider.name.as_str()).unwrap_or("the provider in use");
            format!("The DNS provider in use is {in_use}, but {host} answers the domain: records set at {in_use} are not seen. Connect {host} instead, or point the nameservers at {in_use}.")
        }
        DomainNext::Register => format!("Register {name}, or check its spelling: nothing answers for it yet."),
        DomainNext::Unknown => "Nothing is known yet: try again in a minute.".into(),
    });
    said.retain(|line| !line.is_empty());
    said.join(" ")
}

/// The service's own domain: its site's name, else its app's; none when it is reached by an IP.
pub(crate) fn own_domain(config: &HubConfig) -> Option<String> {
    let hosts = crate::deployment::dns::service::hosts_of(config);
    match &config.hosts {
        Some(split) => Some(split.site.clone()),
        None => hosts
            .into_iter()
            .find(|(role, _)| *role == "app")
            .map(|(_, host)| host),
    }
    .filter(|name| name.contains('.') && name.parse::<std::net::IpAddr>().is_err())
}

/// The answer for the service's own domain (or `name`), judged for the person `reach` is for.
pub(crate) async fn answer(
    dns: &Dns,
    resolver: &Resolver,
    config: &HubConfig,
    reach: Reach<'_>,
    name: Option<&str>,
) -> Result<DomainAnswer, Refused> {
    let Some(name) = name.map(str::to_string).or_else(|| own_domain(config)) else {
        return Err(Refused::Unread(
            DnsReading::NoNames,
            format!(
                "This hub is reached at {}, which is no name: there is no domain to look up. Give it a domain first (install.sh --domain).",
                config.public_url
            ),
        ));
    };
    let in_use = reach
        .providers
        .in_use(Kind::Dns)
        .await
        .map_err(Refused::Store)?;
    let facts = facts(resolver, dns.rdap(), &name).await;
    let now = crate::engine::system::now_secs();
    let today = crate::commercial::tenancy::access::model::date_of(now);
    let soon = crate::commercial::tenancy::access::model::date_of(now + 30 * 24 * 60 * 60);
    Ok(judge(
        facts,
        Asker {
            in_use: in_use.as_ref().map(|in_use| in_use.provider.id.as_str()),
            untried: reach.untried,
            today: &today,
            soon: &soon,
        },
    ))
}
