//! What the hub understands of a domain, as the DNS screen, the setup guide and the deployment
//! view read it (`dns_domain_get`, `devagotchi hub dns domain`): who answers its DNS (from its NS
//! records, matched to the DNS catalog's nameserver patterns), where it is registered and until
//! when (RDAP), and what the operator does next, with the page where they do it. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `dns_domain_get`: one domain, understood.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainAnswer {
    /// The name asked about: the service's own domain (its site's name, else its app's) when
    /// none was named.
    pub name: String,
    /// Who answers its DNS.
    pub dns: DomainDns,
    /// Where it is registered.
    pub registration: DomainRegistration,
    /// What to do next.
    pub next: DomainNext,
    /// The whole answer in a sentence or three, for the operator: "Your domain's DNS is at X
    /// (connect X here), registered at Y, expires on Z", and what to do.
    pub message: String,
    /// When the DNS host and the registrar differ: that the hub needs the DNS host, and why.
    pub why_dns_host: Option<String>,
    /// When the nameservers are to move: to which DNS host, and where they are changed.
    pub moving: Option<DomainMove>,
}

/// How a part of the answer was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DomainReading {
    /// Read.
    Read,
    /// Nothing there: no zone delegated (DNS), or no registration (RDAP).
    NotFound,
    /// No RDAP service over HTTPS serves its top-level domain (some country codes).
    NoService,
    /// It could not be read: `message` says why.
    Failed,
}

/// Where a domain's nameservers were read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum NameserversFrom {
    /// The hub's resolver, as the world sees them now.
    Resolver,
    /// The registry's RDAP answer (the resolver could not be asked): what the registry delegates to.
    Registry,
}

/// Who answers a domain's DNS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainDns {
    pub reading: DomainReading,
    /// The zone that holds the name: the name itself or its nearest parent with NS records.
    pub zone: Option<String>,
    /// Its nameservers, lowercase, sorted.
    pub nameservers: Vec<String>,
    pub from: Option<NameserversFrom>,
    /// The DNS host they belong to, when they were read.
    pub host: Option<DomainHost>,
    /// Why it was not read, in words; empty when it was.
    pub message: String,
}

/// The DNS host a domain's nameservers belong to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainHost {
    /// Its id in the DNS catalog, when it is an entry there.
    pub provider: Option<String>,
    /// Its name: the catalog's, a registrar's, or the nameservers' own domain when it is neither.
    pub name: String,
    /// The hub has an adapter for it (it can set its records once connected).
    pub adapter: bool,
    /// The hub sets its records from here for this person: an adapter released on this build
    /// (its proof), or `dns.untried_adapters` on for them.
    pub sets_records: bool,
    /// It is the DNS provider connected in Cloud Admin › Settings › Providers.
    pub in_use: bool,
    /// Where its credential is made, the domain filled in (its catalog entry's `create` link).
    pub connect: Option<DomainLink>,
    /// A registrar's own DNS with no API (its registrar catalog id): the nameservers must move.
    pub registrar: Option<String>,
}

/// A vendor's page the operator opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainLink {
    pub url: String,
    /// What the operator does there, in one line.
    pub label: String,
}

/// Where a domain is registered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainRegistration {
    pub reading: DomainReading,
    /// The registered domain (`example.com` for `app.example.com`).
    pub domain: Option<String>,
    pub registrar: Option<DomainRegistrar>,
    /// Its status values as the registry gives them (`client transfer prohibited`).
    pub status: Vec<String>,
    /// When it was registered and when it expires (RFC 3339, as the registry gives them).
    pub registered: Option<String>,
    pub expires: Option<String>,
    /// The nameservers the registry delegates it to.
    pub nameservers: Vec<String>,
    /// The RDAP URL that answered.
    pub source: Option<String>,
    /// Why it was not read, in words; empty when it was.
    pub message: String,
}

/// The registrar, as RDAP names it and the registrar catalog knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainRegistrar {
    /// As the registry names it (`GoDaddy.com, LLC`).
    pub name: String,
    pub iana_id: Option<u32>,
    /// Its id in the registrar catalog, when it is there.
    pub entry: Option<String>,
    /// Its DNS catalog entry, when its DNS has an API the hub has an adapter for.
    pub dns: Option<String>,
    /// Where a domain's nameservers are changed there.
    pub nameservers: Option<DomainLink>,
}

/// What the operator does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DomainNext {
    /// Its DNS host is the provider in use, and the hub sets its records: nothing to do.
    Ready,
    /// Connect its DNS host (its `connect` link), and the hub sets its records.
    Connect,
    /// The hub has an adapter for its DNS host, not opened here yet: set its records there by
    /// hand, or move its nameservers to a host the hub sets records at.
    ByHand,
    /// Its DNS host has no API the hub reaches: point its nameservers at one that has (`moving`).
    MoveNameservers,
    /// The provider in use is not the one that answers its DNS: records set there are not seen.
    Elsewhere,
    /// It is not registered, or delegated to no nameserver.
    Register,
    /// Its nameservers could not be read: nothing is known yet.
    Unknown,
}

/// Moving a domain's nameservers to a DNS host the hub sets records at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainMove {
    /// The DNS host to move to: the provider in use when the hub sets its records, else the
    /// catalog's recommended one.
    pub to: String,
    pub to_name: String,
    /// Where the domain is added at that host (it then gives its nameservers).
    pub add: Option<DomainLink>,
    /// Where its credential is made, once the domain is there.
    pub connect: Option<DomainLink>,
    /// Where the nameservers are changed: at the registrar.
    pub change_at: Option<DomainLink>,
    /// The registrar's name, or none when it is not known.
    pub registrar: Option<String>,
}

/// The day of an RFC 3339 time (`2027-05-01T04:00:00Z` is `2027-05-01`), as the words say it.
pub fn day(time: &str) -> &str {
    time.get(..10)
        .filter(|day| day.as_bytes().get(4) == Some(&b'-'))
        .unwrap_or(time)
}
