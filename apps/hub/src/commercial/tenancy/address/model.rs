//! A space's address page as the typed API answers it (`tenancy_address_get` and the changes
//! beside it), and the rules a domain is held to before the hub asks DNS anything. No IO here.

use std::net::{Ipv4Addr, Ipv6Addr};

use devagotchi_contracts::BridgeError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ops::flags::model::{Flag, release};

/// A space's own domain (C15), off on the hosted service until it is run against a real domain,
/// its DNS and its certificate (POA&M 44, 97): the domain endpoints answer `not_available`, and
/// the address page's domains say `not_available`.
pub const OWN_DOMAINS: Flag = release(
    "tenancy.own_domains",
    "A space's own domain: adding one, checking its records, setting them through the space's DNS connection.",
    "A domain of your own is not available on this hub yet.",
);

/// The flags tenancy declares (`crate::ops::flags`).
pub const FLAGS: &[Flag] = &[OWN_DOMAINS];

/// What is on for the person on the address page (`crate::ops::flags`), as its handlers read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switched {
    /// `tenancy.own_domains`.
    pub own_domains: bool,
    /// `dns.untried_adapters`: their DNS connection sets the records through an adapter the hub
    /// has not yet been run against.
    pub untried_adapters: bool,
}

/// The address page, where every refusal leads.
pub const ADDRESS_PATH: &str = "/account/address";
/// The name, under a domain, of the TXT record that proves the domain is the space's.
pub const TXT_LABEL: &str = "_hub-verify";
/// Where the edge asks whether it may get a certificate for a name (`?domain=<name>`).
pub const TLS_ASK_PATH: &str = "/tls/ask";
/// Domains a space may have waiting at once beside its live ones, whatever its plan.
pub const MOST_WAITING: usize = 3;

/// `tenancy_address_get`: where the space's AI apps connect, its username, and its own domains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AddressAnswer {
    /// Each address the space holds, oldest first; the hub's own when it holds none.
    pub addresses: Vec<AddressRow>,
    pub username: UsernameOffer,
    pub domains: DomainsOffer,
}

/// A change on the address page: what it did, and the page as it is now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AddressChanged {
    /// What the change recorded, in words.
    pub recorded: String,
    pub address: AddressAnswer,
}

/// One address the space's AI apps connect to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AddressRow {
    pub host: String,
    pub kind: AddressKind,
    /// Its MCP address: `https://<host>/mcp`.
    pub mcp: String,
}

/// What made an address the space's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AddressKind {
    /// The hub's own address: this hub gives spaces no address of their own.
    Hub,
    /// The friendly random name every new space gets.
    Random,
    /// The username the space took.
    Username,
    /// The space's own domain, once it checked out.
    Custom,
}

/// Whether the space may take something on this page, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum OfferState {
    /// This hub does not give it.
    NotOffered,
    /// The hub gives it, and it is not finished for this hub yet (its release flag is off).
    NotAvailable,
    /// The space's plan does not include it: `plans` says where the plans are.
    Paid,
    /// The space may take it.
    Open,
    /// The space holds all its plan gives.
    Full,
}

/// A username for the space's address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UsernameOffer {
    pub state: OfferState,
    /// The username the space holds (its address), when it holds one.
    pub held: Option<String>,
    /// The suffixes a username may be taken on.
    pub suffixes: Vec<String>,
    /// Where the plans are, when the plan gives none.
    pub plans: Option<String>,
}

/// The space's own domains: each one added, its records and whether it is live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainsOffer {
    pub state: OfferState,
    /// Where the plans are, when the plan gives none or no more.
    pub plans: Option<String>,
    /// How many domains the plan gives; none: no limit.
    pub limit: Option<u32>,
    pub domains: Vec<DomainView>,
    /// The space's own connections that can set the records for it (its DNS provider).
    pub connections: Vec<DnsConnection>,
}

/// One of the space's own domains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainView {
    pub domain: String,
    /// Both records checked out: the domain opens the space.
    pub live: bool,
    /// The live domain this one takes the place of once it checks out.
    pub replaces: Option<String>,
    /// The records to set at the domain's DNS provider, in order: the TXT that proves it, then
    /// where it points.
    pub records: Vec<DomainRecord>,
    /// When it was last checked (RFC 3339); none before the first check.
    pub checked_at: Option<String>,
    /// What the last check said, in plain words.
    pub message: Option<String>,
}

/// One record to set at the domain's DNS provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DomainRecord {
    pub purpose: RecordPurpose,
    /// `TXT`, `A` or `AAAA`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Its full name (`_hub-verify.example.com`, `example.com`).
    pub name: String,
    /// What it holds.
    pub value: String,
    pub state: RecordState,
    /// What DNS answered at the last check.
    pub found: Vec<String>,
}

/// What a record is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum RecordPurpose {
    /// Proves the domain is the space's.
    Ownership,
    /// Points the domain at the service.
    Address,
}

/// A record at the last check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum RecordState {
    /// Not checked yet.
    Unchecked,
    /// DNS answers it as it should be.
    Right,
    /// DNS has no such record yet.
    Missing,
    /// DNS answers something else there.
    Wrong,
    /// DNS could not be asked.
    Unknown,
}

/// A connection of the space's that can set a domain's records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DnsConnection {
    /// Its name, as the connections screen shows it.
    pub name: String,
    /// Its provider's name.
    pub provider: String,
}

/// `tenancy_username_take`: a username for the space's address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct UsernameTake {
    pub label: String,
    /// One of the offer's suffixes.
    pub suffix: String,
}

/// `tenancy_domain_add`: a domain of the space's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DomainAdd {
    /// `example.com` or `hub.example.com`.
    pub domain: String,
    /// The live domain it takes the place of once it checks out.
    #[serde(default)]
    pub replaces: Option<String>,
}

/// `tenancy_domain_check` and `tenancy_domain_remove`: one of the space's domains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DomainNamed {
    pub domain: String,
}

/// `tenancy_domain_set`: set a domain's records through one of the space's connections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DomainSet {
    pub domain: String,
    /// The connection's name (`DnsConnection::name`).
    pub connection: String,
    /// Replace the address records the domain has now. Without it, a domain that points
    /// somewhere already is left as it is, and the answer says what is there.
    #[serde(default)]
    pub replace: bool,
}

/// How a record was found at a check, as kept with the domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checked {
    /// `TXT`, `A` or `AAAA`.
    pub kind: String,
    pub state: RecordState,
    pub found: Vec<String>,
}

/// The TXT record's name for `domain`.
pub fn txt_name(domain: &str) -> String {
    format!("{TXT_LABEL}.{domain}")
}

/// The records `domain` should have: the TXT holding `token`, an A to `ipv4` and an AAAA to
/// `ipv6` when the server has one. Each `(purpose, kind, name, value)`.
pub fn wanted(
    domain: &str,
    token: &str,
    ipv4: Ipv4Addr,
    ipv6: Option<Ipv6Addr>,
) -> Vec<(RecordPurpose, &'static str, String, String)> {
    let mut records = vec![
        (
            RecordPurpose::Ownership,
            "TXT",
            txt_name(domain),
            token.to_string(),
        ),
        (
            RecordPurpose::Address,
            "A",
            domain.to_string(),
            ipv4.to_string(),
        ),
    ];
    if let Some(ipv6) = ipv6 {
        records.push((
            RecordPurpose::Address,
            "AAAA",
            domain.to_string(),
            ipv6.to_string(),
        ));
    }
    records
}

/// Top-level names no public certificate is issued for (RFC 6761, RFC 6762, RFC 7686, and the
/// private-use `internal`).
const SPECIAL: [&str; 9] = [
    "localhost",
    "local",
    "internal",
    "invalid",
    "test",
    "example",
    "onion",
    "arpa",
    "home",
];

fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_domain", message)
}

/// `input` as a domain: lowercase, without a scheme, a path, a port or a trailing dot; at least
/// two labels of letters, digits and hyphens, the last not a number; not a special-use name.
pub fn domain_of(input: &str) -> Result<String, BridgeError> {
    let text = input.trim().to_ascii_lowercase();
    let text = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .unwrap_or(&text);
    let text = text.split('/').next().unwrap_or_default();
    let text = text.trim_end_matches('.');
    if !text.is_ascii() {
        return Err(invalid(
            "Type the domain in its ASCII form (a name with accents starts with xn-- there).",
        ));
    }
    let labels: Vec<&str> = text.split('.').collect();
    let label_ok = |label: &&str| {
        (1..=63).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let top = labels.last().copied().unwrap_or_default();
    if text.len() > 253
        || labels.len() < 2
        || !labels.iter().all(label_ok)
        || top.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid(format!(
            "{:?} is not a domain: write it like example.com or hub.example.com.",
            input.trim()
        )));
    }
    if SPECIAL.contains(&top) {
        return Err(invalid(format!(
            "{text} cannot be reached from the internet, so it cannot be your space's address."
        )));
    }
    Ok(text.to_string())
}

/// `domain` is `parent` or a name under it.
pub fn within(domain: &str, parent: &str) -> bool {
    !parent.is_empty() && (domain == parent || domain.ends_with(&format!(".{parent}")))
}

/// Whether `domain` is the service's own: one of its hosts or a name under its site's domain
/// (`ours`), or an address it gives on one of its suffixes (`suffixes`).
pub fn refusal(domain: &str, ours: &[String], suffixes: &[String]) -> Option<BridgeError> {
    if let Some(suffix) = suffixes.iter().find(|suffix| within(domain, suffix)) {
        return Some(BridgeError::new(
            "domain_is_an_address",
            format!(
                "{domain} is under {suffix}, where this service gives its own addresses: take a username there instead."
            ),
        ));
    }
    if ours.iter().any(|own| within(domain, own)) {
        return Some(BridgeError::new(
            "domain_is_the_service",
            format!("{domain} is this service's own domain, so it cannot be a space's."),
        ));
    }
    None
}

/// The TXT strings found against `token`.
pub fn ownership_state(found: &[String], token: &str) -> RecordState {
    if found.iter().any(|text| text.trim() == token) {
        RecordState::Right
    } else if found.is_empty() {
        RecordState::Missing
    } else {
        RecordState::Wrong
    }
}

/// The addresses of one kind found against the one wanted (`None`: the server has none of that
/// kind, so the domain must have none either).
pub fn address_state<T: PartialEq>(found: &[T], want: Option<&T>) -> RecordState {
    match (want, found.is_empty()) {
        (Some(_), true) => RecordState::Missing,
        (Some(want), false) if found.iter().all(|ip| ip == want) => RecordState::Right,
        (None, true) => RecordState::Right,
        _ => RecordState::Wrong,
    }
}
