//! The address page's decisions, the one owner its endpoints call: what the page shows, adding a
//! domain under the rules and the plan, checking its records in DNS and making it live when both
//! check out, setting them through the space's own DNS connection, removing it; and what the
//! running hub keeps for it ([`Domains`]): the resolver it asks, and every live domain, which
//! the edge's certificate check is answered from.

use std::collections::{BTreeMap, HashSet};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, RwLock};

use devagotchi_contracts::{BridgeError, BridgeResult};
use devagotchi_providers::{Kind, Provider};

use super::lookup::service::Resolver;
use super::model::{
    AddressAnswer, AddressKind, AddressRow, DnsConnection, DomainAdd, DomainRecord, DomainSet,
    DomainView, DomainsOffer, OfferState, RecordState, Switched, UsernameOffer, domain_of, refusal,
    wanted,
};
use super::store::{self, Adding, Claim};
use crate::{
    clients::mcp::Hub,
    commercial::tenancy::hosts::{HostKind, http::base_url, store::hosts_of},
    deployment::dns::zone,
    engine::store::Store,
    identity::Subject,
    site::Cap,
};

/// The edge's certificate checks answered in one second, at most; past it, "not now".
const ASKS_PER_SECOND: u32 = 50;

/// What the running hub keeps for the tenants' own domains.
#[derive(Default)]
pub struct Domains {
    resolver: RwLock<Resolver>,
    /// Every tenant's live domain: what the edge may get a certificate for.
    live: RwLock<HashSet<String>>,
    /// The certificate checks of the current second: `(second, count)`.
    asks: Mutex<(u64, u32)>,
    /// Tests send every call to a DNS provider to a stand-in here.
    zone_base: RwLock<Option<String>>,
}

/// The edge's question: may it get a certificate for this name now?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsAsk {
    Yes,
    No,
    /// Too many questions this second.
    Busy,
}

impl Domains {
    /// The running hub's: the resolvers `DEVAGOTCHI_HUB_RESOLVERS` names, else the system's.
    pub fn from_env(
        env: impl Fn(&str) -> Option<String>,
        resolv_conf: Option<&str>,
    ) -> Result<Self, String> {
        Ok(Self {
            resolver: RwLock::new(Resolver::from_env(env, resolv_conf)?),
            ..Self::default()
        })
    }

    /// Ask `resolver` in place of the system's, for the tests.
    #[cfg(test)]
    pub(crate) fn resolve_with(&self, resolver: Resolver) {
        *self.resolver.write().expect("resolver lock") = resolver;
    }

    /// Send every call to a DNS provider to `base`, for the tests.
    #[cfg(test)]
    pub(crate) fn send_zone_calls_to(&self, base: &str) {
        *self.zone_base.write().expect("zone base lock") = Some(base.to_string());
    }

    pub(crate) fn resolver(&self) -> Resolver {
        self.resolver.read().expect("resolver lock").clone()
    }

    fn zone_base(&self) -> Option<String> {
        self.zone_base.read().expect("zone base lock").clone()
    }

    /// Read every live domain from the store again: when the hub starts, and every minute.
    pub async fn reload(&self, store: &Store) -> BridgeResult<usize> {
        let hosts: HashSet<String> = store::custom_hosts(store).await?.into_iter().collect();
        let count = hosts.len();
        *self.live.write().expect("live lock") = hosts;
        Ok(count)
    }

    /// How many tenants' domains are live.
    pub(crate) fn live_count(&self) -> usize {
        self.live.read().expect("live lock").len()
    }

    pub(crate) fn mark(&self, host: &str, live: bool) {
        let mut hosts = self.live.write().expect("live lock");
        if live {
            hosts.insert(host.to_string());
        } else {
            hosts.remove(host);
        }
    }

    /// Whether the edge may get a certificate for `name` at `now` (seconds): only for a live
    /// domain, answered from memory.
    pub fn ask(&self, name: &str, now: u64) -> TlsAsk {
        {
            let mut asks = self.asks.lock().expect("asks lock");
            if asks.0 != now {
                *asks = (now, 0);
            }
            if asks.1 >= ASKS_PER_SECOND {
                return TlsAsk::Busy;
            }
            asks.1 += 1;
        }
        let Some(name) = crate::commercial::tenancy::hosts::model::normalize(name) else {
            return TlsAsk::No;
        };
        if self.live.read().expect("live lock").contains(&name) {
            TlsAsk::Yes
        } else {
            TlsAsk::No
        }
    }
}

/// The DNS provider a connection to `service` reaches, when the hub can set its records with
/// that connection's one key: through an adapter run against its vendor, or any adapter while
/// `dns.untried_adapters` is on (`untried`).
fn dns_provider(service: &str, untried: bool) -> Option<&'static Provider> {
    devagotchi_providers::find(Kind::Dns, service).filter(|provider| {
        zone::supports(provider)
            && (untried || zone::tried(provider))
            && provider.credentials.len() == 1
    })
}

fn not_offered() -> BridgeError {
    BridgeError::new(
        "domain_not_offered",
        "This service does not take a space's own domain yet.",
    )
}

impl Hub {
    /// `subject`'s tenant, on a hub that gives addresses.
    fn address_tenant<'s>(&self, subject: &'s Subject) -> BridgeResult<&'s str> {
        subject
            .tenant
            .as_deref()
            .filter(|_| self.config.multi_tenant() && !self.config.tenancy.domains.is_empty())
            .ok_or_else(|| BridgeError::new("no_addresses", "this hub gives no addresses"))
    }

    /// Where the service's domains point: its public IPv4 address, and its IPv6 one when set.
    fn edge(&self) -> BridgeResult<(Ipv4Addr, Option<Ipv6Addr>)> {
        let address = self.dns.address();
        address
            .ipv4
            .map(|ipv4| (ipv4, address.ipv6))
            .ok_or_else(not_offered)
    }

    /// How many domains `subject`'s plan gives (`None`: no limit), or the refusal when none.
    fn domain_cap(&self, subject: &Subject, held: usize) -> Result<Option<u32>, BridgeError> {
        match self.plan_cap(subject, "domains") {
            Some((plan, Cap::AtMost(0))) => Err(self.plan_limit(&plan, "domains", 0, held)),
            Some((_, Cap::AtMost(most))) => Ok(Some(most)),
            _ => Ok(None),
        }
    }

    /// The names that are the service's own: its address, its site's domain, its product's, and
    /// every name on its list (ADR 0011).
    fn ours(&self) -> Vec<String> {
        let config = &self.config;
        let mut ours: Vec<String> = crate::engine::config::urls::url_host(&config.public_url)
            .into_iter()
            .collect();
        ours.extend(config.hosts.as_ref().map(|hosts| hosts.site.clone()));
        let listed = self.names.snapshot();
        ours.extend(
            listed
                .entries()
                .filter(|entry| entry.kind == crate::deployment::hosts::model::NameKind::Name)
                .map(|entry| entry.name.clone()),
        );
        let product = config
            .site()
            .info
            .product
            .domain
            .trim()
            .to_ascii_lowercase();
        if !product.is_empty() {
            ours.push(product);
        }
        ours
    }

    /// The address page, for `subject`.
    pub(crate) async fn address(
        &self,
        store: &Store,
        subject: &Subject,
        on: Switched,
    ) -> BridgeResult<AddressAnswer> {
        let tenant = self.address_tenant(subject)?;
        let config = &self.config;
        let hosts = hosts_of(store, tenant).await?;
        let mut addresses: Vec<AddressRow> = hosts
            .iter()
            .map(|(host, kind)| {
                let base = base_url(host, &config.public_url);
                AddressRow {
                    host: host.clone(),
                    kind: match kind {
                        HostKind::Random => AddressKind::Random,
                        HostKind::Username => AddressKind::Username,
                        HostKind::Custom => AddressKind::Custom,
                    },
                    mcp: format!("{base}/mcp"),
                }
            })
            .collect();
        if addresses.is_empty() {
            let hub = config.public_url.trim_end_matches('/');
            addresses.push(AddressRow {
                host: crate::engine::config::urls::url_host(hub).unwrap_or_default(),
                kind: AddressKind::Hub,
                mcp: format!("{hub}/mcp"),
            });
        }
        let held = hosts.iter().find(|(_, kind)| *kind == HostKind::Username);
        let username = UsernameOffer {
            state: match (held, self.username_plans(subject)) {
                (Some(_), _) => OfferState::Full,
                (None, Some(_)) => OfferState::Paid,
                (None, None) => OfferState::Open,
            },
            held: held.map(|(host, _)| host.clone()),
            suffixes: config.tenancy.domains.clone(),
            plans: self.username_plans(subject),
        };
        let live: HashSet<&str> = (hosts.iter())
            .filter(|(_, kind)| *kind == HostKind::Custom)
            .map(|(host, _)| host.as_str())
            .collect();
        let claims = store::claims_of(store, tenant).await?;
        let plans = config.site().plans_url(&config.public_url);
        let (state, limit) = match (self.edge(), self.domain_cap(subject, claims.len())) {
            (Err(_), _) => (OfferState::NotOffered, None),
            _ if !on.own_domains => (OfferState::NotAvailable, None),
            (Ok(_), Err(_)) => (OfferState::Paid, Some(0)),
            (Ok(_), Ok(Some(most))) if claims.len() >= most as usize => {
                (OfferState::Full, Some(most))
            }
            (Ok(_), Ok(most)) => (OfferState::Open, most),
        };
        let edge = self.edge().ok();
        let domains = claims
            .iter()
            .map(|claim| view(claim, live.contains(claim.host.as_str()), edge))
            .collect();
        let connections = match &self.connections {
            Some(connections) => connections
                .accounts()
                .connections(tenant)
                .await?
                .into_iter()
                .filter_map(|c| {
                    dns_provider(&c.service, on.untried_adapters).map(|provider| DnsConnection {
                        name: c.name,
                        provider: provider.name.clone(),
                    })
                })
                .collect(),
            None => Vec::new(),
        };
        Ok(AddressAnswer {
            addresses,
            username,
            domains: DomainsOffer {
                plans: matches!(state, OfferState::Paid | OfferState::Full).then_some(plans),
                state,
                limit,
                domains,
                connections,
            },
        })
    }

    /// `subject` adds a domain of its own: held to the rules and its plan, then waiting for its
    /// records. What the chain recorded.
    pub(crate) async fn domain_add(
        &self,
        store: &Store,
        subject: &Subject,
        input: &DomainAdd,
    ) -> BridgeResult<String> {
        let tenant = self.address_tenant(subject)?;
        self.edge()?;
        let domain = domain_of(&input.domain)?;
        if let Some(refused) = refusal(&domain, &self.ours(), &self.config.tenancy.domains) {
            return Err(refused);
        }
        let held = store::claims_of(store, tenant).await?.len();
        let most = self.domain_cap(subject, held)?;
        let replaces = input.replaces.as_deref().map(domain_of).transpose()?;
        let token = hex::encode(crate::engine::system::random::<16>());
        let adding = Adding {
            host: &domain,
            token: &token,
            replaces: replaces.as_deref(),
            most,
        };
        match store::add(
            store,
            tenant,
            &subject.id,
            adding,
            crate::engine::system::now_secs(),
        )
        .await
        {
            Ok(()) => Ok(format!("{domain}: added")),
            Err(Some(refused)) => Err(refused),
            Err(None) => {
                let plan = self.held_plan(subject);
                Err(match (plan, most) {
                    (Some(plan), Some(most)) => self.plan_limit(&plan, "domains", most, held),
                    _ => BridgeError::new(
                        devagotchi_contracts::GateRefusal::PlanLimit.code(),
                        "Your plan holds no more domains.",
                    ),
                })
            }
        }
    }

    /// Check `domain`'s records in DNS now; when both check out it opens the space. What the
    /// chain recorded.
    pub(crate) async fn domain_check(
        &self,
        store: &Store,
        subject: &Subject,
        domain: &str,
    ) -> BridgeResult<String> {
        let tenant = self.address_tenant(subject)?;
        let (ipv4, ipv6) = self.edge()?;
        let domain = domain_of(domain)?;
        let claim = store::claim_of(store, tenant, &domain)
            .await?
            .ok_or_else(|| missing(&domain))?;
        let (checked, both, mut message) =
            super::records::service::check(&self.domains.resolver(), &claim, ipv4, ipv6).await;
        let now = crate::engine::system::now_secs();
        let mut recorded = format!("{domain}: checked");
        if both {
            let made = store::make_live(store, tenant, &subject.id, &domain, now).await?;
            self.domains.mark(&domain, true);
            if let Some(old) = &made.replaced {
                self.domains.mark(old, false);
                message.push_str(&format!(" It takes the place of {old}."));
            }
            if made.moved_from.is_some() {
                message.push_str(
                    " It was another space's here; your TXT record proved it is yours, so it moved to yours.",
                );
            }
            recorded = format!("{domain}: live");
        }
        store::save_check(store, tenant, &domain, &checked, &message, now).await?;
        Ok(recorded)
    }

    /// Set `input.domain`'s records through the space's own connection to its DNS provider,
    /// then check them. Records already there in the way are replaced only on `replace`.
    pub(crate) async fn domain_set(
        &self,
        store: &Store,
        subject: &Subject,
        input: &DomainSet,
        untried: bool,
    ) -> BridgeResult<String> {
        let tenant = self.address_tenant(subject)?;
        let (ipv4, ipv6) = self.edge()?;
        let domain = domain_of(&input.domain)?;
        let claim = store::claim_of(store, tenant, &domain)
            .await?
            .ok_or_else(|| missing(&domain))?;
        let connections = self.connections.as_ref().ok_or_else(not_offered)?;
        let (service, key) = connections.secret_for(tenant, &input.connection).await?;
        let provider = dns_provider(&service, untried).ok_or_else(|| {
            BridgeError::new(
                "dns_not_supported",
                format!("The hub cannot set records through {service} yet: set the two records there by hand."),
            )
        })?;
        let credentials = BTreeMap::from([(provider.credentials[0].id.clone(), key)]);
        let changes = super::records::service::set(
            provider,
            &credentials,
            self.domains.zone_base().as_deref(),
            &claim,
            (ipv4, ipv6),
            input.replace,
        )
        .await?;
        let checked = self.domain_check(store, subject, &domain).await?;
        let made = if changes.is_empty() {
            "nothing to change".to_string()
        } else {
            changes.join(", ")
        };
        Ok(format!("{domain}: {made} at {}; {checked}", provider.name))
    }

    /// `subject` removes `domain`: it no longer opens the space. Its records at the DNS
    /// provider stay; they point nowhere of the space's now.
    pub(crate) async fn domain_remove(
        &self,
        store: &Store,
        subject: &Subject,
        domain: &str,
    ) -> BridgeResult<String> {
        let tenant = self.address_tenant(subject)?;
        let domain = domain_of(domain)?;
        store::remove(
            store,
            tenant,
            &subject.id,
            &domain,
            crate::engine::system::now_secs(),
        )
        .await?;
        self.domains.mark(&domain, false);
        Ok(format!("{domain}: removed"))
    }
}

fn missing(domain: &str) -> BridgeError {
    BridgeError::new(
        "domain_not_found",
        format!("{domain} is not on this page: add it first."),
    )
}

/// A domain as the page shows it: its records, each with what the last check found.
fn view(claim: &Claim, live: bool, edge: Option<(Ipv4Addr, Option<Ipv6Addr>)>) -> DomainView {
    let wanted = match edge {
        Some((ipv4, ipv6)) => wanted(&claim.host, &claim.token, ipv4, ipv6),
        None => Vec::new(),
    };
    let records = wanted
        .into_iter()
        .map(|(purpose, kind, name, value)| {
            let seen = claim.checked.iter().find(|checked| checked.kind == kind);
            DomainRecord {
                purpose,
                kind: kind.to_string(),
                name,
                value,
                state: seen.map_or(RecordState::Unchecked, |seen| seen.state),
                found: seen.map(|seen| seen.found.clone()).unwrap_or_default(),
            }
        })
        .collect::<Vec<_>>();
    DomainView {
        domain: claim.host.clone(),
        live,
        replaces: claim.replaces.clone(),
        records,
        checked_at: claim.checked_at.map(|secs| {
            devagotchi_contracts::utc_rfc3339(
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs),
            )
        }),
        message: claim.message.clone(),
    }
}
