//! The service's names as the running hub keeps them ([`Names`]): the list, read from the store at
//! start and after each change and check; the install's names written to it at start
//! ([`seed`]); what the edge may get a certificate for ([`certificate_allowed`]); and Cloud
//! Admin's changes to it (the `impl Hub` below), each held to the rules and audited.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::{Arc, RwLock};

use devagotchi_contracts::BridgeResult;

use super::model::{
    CertificateProof, DnsProof, Entry, HostAdd, HostView, HostsAnswer, NameKind, NameSource,
    PartView, name_of,
};
use super::paths::model::Part;
use super::proof::service::Found;
use super::store;
use crate::clients::mcp::Hub;
use crate::commercial::tenancy::address::lookup::service::Resolver;
use crate::deployment::dns::model::Address;
use crate::engine::config::{HubConfig, url_host};
use crate::engine::store::Store;
use crate::identity::Subject;

/// The list as one request sees it: read once when the request comes in.
#[derive(Debug, Default)]
pub struct Snapshot {
    entries: BTreeMap<String, Entry>,
}

impl Snapshot {
    pub fn new(entries: Vec<Entry>) -> Self {
        Self {
            entries: entries
                .into_iter()
                .map(|entry| (entry.name.clone(), entry))
                .collect(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.get(name)
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    /// The part `name` serves at its root, when it is given one.
    pub fn part_of(&self, name: &str) -> Option<Part> {
        self.entries.get(name).and_then(|entry| entry.part)
    }

    /// The name assigned to `part`, proven or not.
    pub fn assigned(&self, part: Part) -> Option<&Entry> {
        self.entries.values().find(|entry| entry.part == Some(part))
    }

    /// `part`'s own name, when it is assigned and proven: where its requests are sent.
    pub fn proven(&self, part: Part) -> Option<&str> {
        self.assigned(part)
            .filter(|entry| entry.proven())
            .map(|entry| entry.name.as_str())
    }
}

/// What the running hub keeps of its names: the list, read from the store at start and after
/// each change and check.
#[derive(Default)]
pub struct Names {
    snapshot: RwLock<Arc<Snapshot>>,
    /// The edge each name's HTTPS check dials (`DEVAGOTCHI_HUB_EDGE`), when one is set.
    edge: Option<String>,
    /// A test's answers in place of DNS and HTTPS, by name.
    #[cfg(test)]
    found: RwLock<BTreeMap<String, Found>>,
}

impl Names {
    /// The running hub's: the edge `DEVAGOTCHI_HUB_EDGE` names, if any.
    pub fn from_env(env: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            edge: env(super::proof::service::EDGE_ENV)
                .map(|edge| edge.trim().to_string())
                .filter(|edge| !edge.is_empty()),
            ..Self::default()
        }
    }

    /// The list as it is now.
    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.snapshot.read().expect("names lock").clone()
    }

    /// Read the list from the store again.
    pub async fn reload(&self, store: &Store) -> BridgeResult<usize> {
        let entries = store::all(store).await?;
        let count = entries.len();
        *self.snapshot.write().expect("names lock") = Arc::new(Snapshot::new(entries));
        Ok(count)
    }

    /// Answer every check of `name` with `found`, for the tests: no DNS, no HTTPS.
    #[cfg(test)]
    pub(crate) fn answer(&self, name: &str, found: Found) {
        (self.found.write().expect("found lock")).insert(name.to_string(), found);
    }

    /// What a check of `entry` finds: DNS and HTTPS, or a test's answer.
    async fn check(&self, resolver: &Resolver, address: Address, entry: &Entry) -> Found {
        #[cfg(test)]
        if let Some(found) = self.answered(entry) {
            return found;
        }
        super::proof::service::check(resolver, address, self.edge.as_deref(), entry).await
    }

    /// The test's answer for `entry`, or none found: a test never reaches DNS or HTTPS.
    #[cfg(test)]
    fn answered(&self, entry: &Entry) -> Option<Found> {
        let fixed = self
            .found
            .read()
            .expect("found lock")
            .get(&entry.name)
            .cloned();
        Some(fixed.unwrap_or(Found {
            dns: DnsProof::Missing,
            certificate: CertificateProof::Failed,
            message: Some("a test gave no answer for it".into()),
        }))
    }
}

/// The install's names, from its config: the public URL's host, the hosts `DEVAGOTCHI_HUB_HOSTS`
/// names (each with its part, the site's `www.` with none), and the server's public addresses.
pub fn install_names(
    config: &HubConfig,
    addresses: &[IpAddr],
) -> Vec<(String, NameKind, Option<Part>)> {
    let mut names: Vec<(String, NameKind, Option<Part>)> = Vec::new();
    let mut add = |raw: &str, part: Option<Part>| {
        if let Some((name, kind)) = name_of(raw)
            && !names.iter().any(|(held, _, _)| *held == name)
        {
            let part = part.filter(|_| kind == NameKind::Name && name != "localhost");
            names.push((name, kind, part));
        }
    };
    let app = url_host(&config.public_url);
    if let Some(hosts) = &config.hosts {
        add(&hosts.site, Some(Part::Site));
        add(&format!("www.{}", hosts.site), None);
        if let Some(app) = &app {
            add(app, Some(Part::App));
        }
        add(&hosts.auth, Some(Part::Auth));
        add(&hosts.mcp, Some(Part::Mcp));
        add(&hosts.api, Some(Part::Api));
        if let Some(ops) = &hosts.ops {
            add(ops, Some(Part::Ops));
        }
    } else if let Some(app) = &app {
        // One name for the whole hub: every part under its path, none sent anywhere else.
        add(app, None);
    }
    for address in addresses {
        add(&address.to_string(), None);
    }
    names
}

/// Write the install's names to the list where they are missing, and read it.
pub async fn seed(
    names: &Names,
    store: &Store,
    config: &HubConfig,
    addresses: &[IpAddr],
    now: u64,
) -> BridgeResult<usize> {
    let made = store::seed(store, &install_names(config, addresses), now).await?;
    names.reload(store).await?;
    Ok(made)
}

/// What the edge may get a certificate for, of the service's own names: a name on the list
/// whose DNS does not point elsewhere (a TLS handshake reaching this server for it is its first
/// visit; the check after it says where it points), and an address on the list that a public
/// certificate authority can certify (ADR 0011 point 7, POA&M 108: Let's Encrypt's short-lived
/// certificate for an IP address). A browser on the server's IP sends no name, so the edge asks
/// for the IP itself. A loopback, private or link-local address gets no: no authority certifies
/// one, and the edge would hold every handshake for it while it tried again.
pub fn certificate_allowed(snapshot: &Snapshot, name: &str) -> bool {
    snapshot.get(name).is_some_and(|entry| match entry.kind {
        NameKind::Name => entry.name != "localhost" && entry.dns != DnsProof::Elsewhere,
        NameKind::Address => entry.name.parse::<IpAddr>().is_ok_and(publicly_certifiable),
    })
}

/// Whether a certificate authority on the internet can certify `ip`: not loopback, private
/// (RFC 1918, unique local), link-local, shared (RFC 6598), unspecified, broadcast or multicast.
/// Documentation ranges pass: only tests name them.
pub fn publicly_certifiable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || a == 0
                || (a == 100 && (64..=127).contains(&b)))
        }
        IpAddr::V6(v6) => {
            let first = v6.segments()[0];
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
                || v6
                    .to_ipv4_mapped()
                    .is_some_and(|v4| !publicly_certifiable(IpAddr::V4(v4))))
        }
    }
}

/// A certificate check's words for the list.
pub fn certificate_words(certificate: CertificateProof) -> &'static str {
    match certificate {
        CertificateProof::Unchecked => "not checked yet",
        CertificateProof::Valid => "a certificate browsers trust",
        CertificateProof::Untrusted => {
            "a certificate browsers do not trust (the server's own); they warn before the page"
        }
        CertificateProof::Failed => "no answer over HTTPS",
    }
}

fn refused(code: &str, message: impl Into<String>) -> devagotchi_contracts::BridgeError {
    devagotchi_contracts::BridgeError::new(code, message.into())
}

/// The order the list is shown in: the parts' own names in the parts' order, then the rest.
fn rank(entry: &Entry) -> (usize, u64) {
    let part = entry
        .part
        .and_then(|part| Part::ALL.iter().position(|each| *each == part))
        .unwrap_or(Part::ALL.len());
    (part, entry.added_at)
}

impl Hub {
    /// At start: the install's names written to the list where they are missing (so an install
    /// keeps the names it had), then every name checked half a minute after the start (the edge
    /// is up by then) and every ten minutes after.
    pub(crate) async fn start_names(&self, store: Store) -> BridgeResult<()> {
        let address = self.dns.address();
        let addresses: Vec<IpAddr> = (address.ipv4.map(IpAddr::V4))
            .into_iter()
            .chain(address.ipv6.map(IpAddr::V6))
            .collect();
        let now = crate::engine::system::now_secs();
        let made = seed(&self.names, &store, &self.config, &addresses, now).await?;
        if made > 0 {
            tracing::info!(target: "hub", "{made} of the install's names added to the service's list");
        }
        let hub = self.clone();
        tokio::spawn(async move {
            let start = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
            let every = std::time::Duration::from_secs(600);
            let mut ticks = tokio::time::interval_at(start, every);
            loop {
                ticks.tick().await;
                if let Err(error) = hub.check_names(&store).await {
                    tracing::error!(target: "hub",
                        "checking the service's names: {}",
                        error.message
                    );
                }
            }
        });
        Ok(())
    }

    /// The list as Cloud Admin › Settings › Domains shows it, from the name the page is open on.
    pub(crate) fn hosts_answer(&self, can_change: bool) -> HostsAnswer {
        let snapshot = self.names.snapshot();
        let here = super::paths::service::here();
        let mut entries: Vec<&Entry> = snapshot.entries().collect();
        entries.sort_by_key(|entry| rank(entry));
        let names = entries
            .into_iter()
            .map(|entry| HostView {
                name: entry.name.clone(),
                kind: entry.kind,
                part: entry.part.map(|part| part.as_str().to_string()),
                source: entry.source,
                dns: entry.dns,
                certificate: entry.certificate,
                proven: entry.part.is_some() && entry.proven(),
                message: entry.message.clone(),
                checked_at: entry.checked_at,
                here: here.as_ref().is_some_and(|here| here.name == entry.name),
            })
            .collect();
        let parts = Part::ALL
            .into_iter()
            .map(|part| {
                let assigned = snapshot.assigned(part);
                PartView {
                    part: part.as_str().to_string(),
                    path: part.path().to_string(),
                    name: assigned.map(|entry| entry.name.clone()),
                    proven: assigned.is_some_and(Entry::proven),
                    url: super::paths::service::url(&self.config, part),
                }
            })
            .collect();
        let address = self.dns.address();
        HostsAnswer {
            names,
            parts,
            ipv4: address.ipv4.map(|ip| ip.to_string()),
            ipv6: address.ipv6.map(|ip| ip.to_string()),
            space_domains: self.domains.live_count() as u64,
            can_change,
        }
    }

    /// Put `input.name` on the list with its part (a part another name held moves to it), and
    /// check it at once in the background. Refused: not a name or an address, a part that is not
    /// one, a part on an address, a space's own domain or address.
    pub(crate) async fn hosts_add(
        &self,
        store: &Store,
        subject: &Subject,
        input: &HostAdd,
    ) -> BridgeResult<String> {
        let (name, kind) = name_of(&input.name).ok_or_else(|| {
            refused(
                "invalid_name",
                format!(
                    "{:?} is not a name (like example.sh or hub.example.com) or an IP address",
                    input.name
                ),
            )
        })?;
        let part = match input.part.as_deref().filter(|part| !part.is_empty()) {
            None => None,
            Some(text) => Some(Part::parse(text).ok_or_else(|| {
                refused(
                    "invalid_part",
                    format!("{text:?} is not a part: site, app, auth, mcp, api or ops"),
                )
            })?),
        };
        if part.is_some() && (kind == NameKind::Address || name == "localhost") {
            return Err(refused(
                "address_takes_no_part",
                format!(
                    "{name} serves every part under its path; only a name may be given a part of its own"
                ),
            ));
        }
        let suffixes = &self.config.tenancy.domains;
        if suffixes
            .iter()
            .any(|suffix| crate::commercial::tenancy::address::model::within(&name, suffix))
        {
            return Err(refused(
                "name_is_a_space_address",
                format!("{name} is under one of the spaces' suffixes: it is a space's address"),
            ));
        }
        if crate::commercial::tenancy::hosts::store::tenant_of(store, &name)
            .await?
            .is_some()
        {
            return Err(refused(
                "name_is_a_space_domain",
                format!("{name} is a space's own domain"),
            ));
        }
        let now = crate::engine::system::now_secs();
        let moved = store::put(store, &name, kind, part, &subject.id, now).await?;
        self.names.reload(store).await?;
        let hub = self.clone();
        let (checking, store_now) = (name.clone(), store.clone());
        tokio::spawn(async move {
            if let Err(error) = hub.hosts_check(&store_now, &checking).await {
                tracing::error!(target: "hub",
                    "hosts: checking {checking}: {}",
                    error.message
                );
            }
        });
        let given = part.map_or("every part under its path".to_string(), |part| {
            format!("{} at its root", part.as_str())
        });
        Ok(match moved {
            Some(from) => format!("{name}: {given} (moved from {from})"),
            None => format!("{name}: {given}"),
        })
    }

    /// Take `name` off the list. Refused: a name the install's config gives (it comes back at the
    /// next start), the name this page is open on, a name not on the list.
    pub(crate) async fn hosts_remove(&self, store: &Store, name: &str) -> BridgeResult<String> {
        let name = name_of(name).map(|(name, _)| name).unwrap_or_default();
        let snapshot = self.names.snapshot();
        let Some(entry) = snapshot.get(&name) else {
            return Err(refused(
                "name_not_found",
                format!("{name:?} is not on the list"),
            ));
        };
        if entry.source == NameSource::Install {
            return Err(refused(
                "name_from_install",
                format!(
                    "{name} comes from the install's config, which gives it back at every start: change it there (install.sh --hosts, --domain, --ip)"
                ),
            ));
        }
        if super::paths::service::here().is_some_and(|here| here.name == name) {
            return Err(refused(
                "name_in_use",
                format!(
                    "this page is open on {name}: open it on another name to take this one off"
                ),
            ));
        }
        store::remove(store, &name).await?;
        self.names.reload(store).await?;
        Ok(format!("{name}: off the list"))
    }

    /// Check `name` now (DNS, then HTTPS) and keep what was found.
    pub(crate) async fn hosts_check(&self, store: &Store, name: &str) -> BridgeResult<String> {
        let name = name_of(name).map(|(name, _)| name).unwrap_or_default();
        let snapshot = self.names.snapshot();
        let Some(entry) = snapshot.get(&name).cloned() else {
            return Err(refused(
                "name_not_found",
                format!("{name:?} is not on the list"),
            ));
        };
        let found = self
            .names
            .check(&self.domains.resolver(), self.dns.address(), &entry)
            .await;
        let now = crate::engine::system::now_secs();
        store::checked(
            store,
            &name,
            found.dns,
            found.certificate,
            found.message.as_deref(),
            now,
        )
        .await?;
        self.names.reload(store).await?;
        Ok(format!("{name}: {}", certificate_words(found.certificate)))
    }

    /// Check every name on the list: the timer's work.
    pub(crate) async fn check_names(&self, store: &Store) -> BridgeResult<usize> {
        let snapshot = self.names.snapshot();
        let names: Vec<String> = snapshot.entries().map(|entry| entry.name.clone()).collect();
        for name in &names {
            self.hosts_check(store, name).await?;
        }
        Ok(names.len())
    }
}
