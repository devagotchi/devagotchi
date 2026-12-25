//! The service's DNS as Cloud Admin › Settings › DNS shows and sets it, and as `devagotchi hub
//! dns` prints it: each of the service's hosts, the records it should have, what the DNS
//! provider in use has now, and the plan that sets it right; and where they point, the server's
//! public address as it is deployed ([`Address`]). No IO here.

use std::net::{Ipv4Addr, Ipv6Addr};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ops::flags::model::{Flag, release};

/// The DNS adapters not yet run against their vendor (each without a passing run in its
/// `zone/<vendor>/proof.json`; Cloudflare's released without one), off on the hosted service
/// until each is: such a provider is read and set as one the hub has no adapter for, its
/// records listed to set by hand (`not_supported`).
pub const UNTRIED_ADAPTERS: Flag = release(
    "dns.untried_adapters",
    "Reading and setting DNS records at a provider the hub has not yet been run against (every DNS provider but Cloudflare).",
    "Setting this provider's records from here is not available yet: set them by hand, as listed.",
);

/// The flags DNS declares (`crate::ops::flags`).
pub const FLAGS: &[Flag] = &[UNTRIED_ADAPTERS];

/// Where Cloud Admin shows the service's DNS, where every refusal leads.
pub const DNS_PATH: &str = "/cloud/settings/dns";

/// The server's public IPv4 address (deploy-time): every host's A record points there.
pub const IPV4_ENV: &str = "DEVAGOTCHI_HUB_PUBLIC_IPV4";
/// Its IPv6 address (deploy-time, optional): every host's AAAA record, when it is set.
pub const IPV6_ENV: &str = "DEVAGOTCHI_HUB_PUBLIC_IPV6";

/// Where the service's hosts point.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Address {
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
}

impl Address {
    /// `DEVAGOTCHI_HUB_PUBLIC_IPV4` and `_IPV6` from `env`: each empty or unset, or an address a
    /// record can point at (not unspecified, loopback, multicast, broadcast or link-local).
    pub fn from_env(env: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let given = |name: &str| {
            env(name)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let ipv4 = match given(IPV4_ENV) {
            None => None,
            Some(text) => match text.parse::<Ipv4Addr>() {
                Ok(ip)
                    if !(ip.is_unspecified()
                        || ip.is_loopback()
                        || ip.is_multicast()
                        || ip.is_broadcast()
                        || ip.is_link_local()) =>
                {
                    Some(ip)
                }
                _ => {
                    return Err(format!(
                        "{IPV4_ENV} {text:?} is not an IPv4 address this server is reached at (like 203.0.113.7)"
                    ));
                }
            },
        };
        let ipv6 = match given(IPV6_ENV) {
            None => None,
            Some(text) => match text.parse::<Ipv6Addr>() {
                Ok(ip)
                    if !(ip.is_unspecified()
                        || ip.is_loopback()
                        || ip.is_multicast()
                        || ip.segments()[0] & 0xffc0 == 0xfe80) =>
                {
                    Some(ip)
                }
                _ => {
                    return Err(format!(
                        "{IPV6_ENV} {text:?} is not an IPv6 address this server is reached at (like 2001:db8::7)"
                    ));
                }
            },
        };
        Ok(Self { ipv4, ipv6 })
    }
}

/// `dns_get`: the service's hosts and their records at the DNS provider in use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsAnswer {
    /// Whether the provider was read, or why not.
    pub reading: DnsReading,
    /// What `reading` means here and what to do next, in words for the operator.
    pub message: String,
    /// The DNS provider account in use (Cloud Admin › Settings › Providers), when one is.
    pub provider: Option<DnsProviderInUse>,
    /// The server's public address every host points at.
    pub address: DnsAddress,
    /// The zone at the provider that holds the hosts, once found.
    pub zone: Option<DnsZone>,
    /// Each of the service's hosts: the site, its www., the app, sign-in, MCP, the API and the
    /// operations panel, as the hub's hosts name them.
    pub hosts: Vec<DnsHost>,
    /// Whether this person may set the records (`service:manage`).
    pub can_change: bool,
}

/// Whether the provider was read, or what stood in the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DnsReading {
    /// The provider answered: each host's `state` is what it holds.
    Read,
    /// The hub is reached at an IP address only: no name to keep.
    NoNames,
    /// The server's public IPv4 address is not set (deploy-time).
    NoAddress,
    /// No DNS provider is in use: connect one in Cloud Admin › Settings › Providers.
    NoProvider,
    /// The hub cannot set this provider's records yet: each host's `want` is to be set by hand.
    NotSupported,
    /// The provider holds no zone for the service's domain that its credentials reach.
    NoZone,
    /// The provider refused the credentials.
    Refused,
    /// The provider could not be reached, or answered something unexpected.
    Failed,
}

/// The DNS provider account in use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsProviderInUse {
    /// The account's id (`prv-…`), as `providers_list` names it.
    pub account: String,
    /// Its provider's id in the DNS catalog (`cloudflare`).
    pub provider: String,
    /// Its provider's name.
    pub provider_name: String,
    /// The account's label.
    pub label: String,
    /// Whether the hub sets this provider's records itself; false: by hand.
    pub sets_records: bool,
}

/// The server's public address (deploy-time: `DEVAGOTCHI_HUB_PUBLIC_IPV4`, `_IPV6`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsAddress {
    /// Every host's A record points here.
    pub ipv4: Option<String>,
    /// Every host's AAAA record points here, when it is set; none without it.
    pub ipv6: Option<String>,
}

/// The zone that holds the hosts, at the provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsZone {
    /// The domain it answers for (`example.com`).
    pub name: String,
    /// The provider's word for its state: `active`, or `pending` until the domain's
    /// nameservers point at the provider (its records are not answered until then).
    pub status: String,
}

/// One of the service's hosts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsHost {
    /// Its full name (`app.example.com`).
    pub host: String,
    /// What it is for: `site`, `www`, `app`, `auth`, `mcp`, `api` or `ops`.
    pub role: String,
    /// `right`, `missing` or `elsewhere`; none when the provider was not read.
    pub state: Option<DnsState>,
    /// Its address records now (A, AAAA, CNAME); empty when it has none or it was not read.
    pub now: Vec<DnsRecord>,
    /// The records it should have: an A to the IPv4, an AAAA to the IPv6 when one is set, each
    /// DNS only.
    pub want: Vec<DnsRecord>,
    /// What a fix does here, in order; empty when it is right or was not read.
    pub plan: Vec<DnsChange>,
    /// The plan replaces a CNAME, a proxied record or an address record this hub does not
    /// have: a fix makes it only when it names this host in `replace`.
    pub needs_replace: bool,
    /// What is wrong, in words; none when it is right or was not read.
    pub why: Option<String>,
}

/// What a host's records are against what it should have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DnsState {
    /// Exactly the records it should have, DNS only.
    Right,
    /// Some or all of them are not there, and nothing else is in their place.
    Missing,
    /// It points somewhere else: another address, a CNAME, or a proxied record.
    Elsewhere,
}

/// One address record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsRecord {
    /// `A`, `AAAA` or `CNAME`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The address, or a CNAME's target.
    pub content: String,
    /// The provider's edge answers in its place.
    pub proxied: bool,
}

/// One change to one record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsChange {
    pub action: DnsAction,
    /// The record after a create or an update (DNS only), or the one a delete removes.
    pub record: DnsRecord,
    /// What an update changes from.
    pub was: Option<DnsRecord>,
    /// It replaces a CNAME, a proxied record or an address this hub does not have.
    pub replaces: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DnsAction {
    Create,
    Update,
    Delete,
}

/// `dns_fix`: set the service's records, on the operator's say. Only the service's hosts are
/// touched, and only their address records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DnsFix {
    /// The hosts to set (`app.example.com`), each one of the service's; empty: all of them.
    pub hosts: Vec<String>,
    /// The hosts whose CNAME, proxied record or stray address may be replaced: each one of the
    /// hosts being set. A host whose plan replaces something and is not named is left as it is.
    pub replace: Vec<String>,
}

/// `dns_fix`'s answer: each change made, in order (each on the audit chain), each host left as
/// it was and why, every step the fix took, and the hosts as the provider holds them now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsFixed {
    pub changed: Vec<DnsDone>,
    pub left: Vec<DnsLeft>,
    /// Each step the fix took, in order, as the DNS screen showed them while it ran.
    pub steps: Vec<DnsStep>,
    pub answer: DnsAnswer,
}

/// One step a fix took, said in plain words as it happened: finding the zone at the provider,
/// reading each host, each change made, each entry in the audit log, each host left as it was,
/// and reading the records again. Sent one by one while the fix runs (`dns_fix` asked for
/// `text/event-stream`), and kept in its answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsStep {
    pub kind: DnsStepKind,
    /// The host it was about; none for the zone and the read again.
    pub host: Option<String>,
    pub outcome: DnsOutcome,
    /// What happened, for a person watching.
    pub words: String,
}

/// What a step of a fix was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DnsStepKind {
    /// Finding the zone that holds the domain at the provider.
    Zone,
    /// Reading one host's records.
    Read,
    /// One change at the provider.
    Change,
    /// The change's entry in the audit log.
    Audit,
    /// A host left as it was.
    Left,
    /// Reading every host again after the changes.
    Check,
}

/// How a step went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DnsOutcome {
    Done,
    Failed,
    /// Not done, on purpose: a host left as it was.
    Skipped,
}

/// A change made at the provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsDone {
    pub host: String,
    pub change: DnsChange,
}

/// A host a fix left as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsLeft {
    pub host: String,
    /// Why, and how to have it set.
    pub why: String,
}

impl DnsRecord {
    /// `A 203.0.113.7`, `CNAME other.example.net (proxied)`.
    pub fn describe(&self) -> String {
        format!(
            "{} {}{}",
            self.kind,
            self.content,
            if self.proxied { " (proxied)" } else { "" }
        )
    }
}

impl DnsChange {
    /// `create A 203.0.113.7`, `update A 198.51.100.4 (proxied) to A 203.0.113.7`, `delete
    /// CNAME preview.example.net`.
    pub fn describe(&self) -> String {
        match (self.action, &self.was) {
            (DnsAction::Create, _) => format!("create {}", self.record.describe()),
            (DnsAction::Update, Some(was)) => {
                format!("update {} to {}", was.describe(), self.record.describe())
            }
            (DnsAction::Update, None) => format!("update to {}", self.record.describe()),
            (DnsAction::Delete, _) => format!("delete {}", self.record.describe()),
        }
    }
}
