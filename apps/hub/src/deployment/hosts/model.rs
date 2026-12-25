//! The service's names as the list keeps them (ADR 0011), the rules a name is held to, and the
//! wire types of Cloud Admin › Settings › Domains (`.ai/engine/patterns/api.md`). No IO here.

use std::net::IpAddr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::paths::model::Part;

/// Where Cloud Admin shows the service's names, where every refusal leads.
pub const DOMAINS_PATH: &str = "/cloud/settings/domains";

/// A name, or an address the server is reached at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum NameKind {
    Name,
    Address,
}

impl NameKind {
    pub fn as_str(self) -> &'static str {
        match self {
            NameKind::Name => "name",
            NameKind::Address => "address",
        }
    }
}

/// Where a name on the list came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum NameSource {
    /// The install's config: written again at every start if it is missing.
    Install,
    /// Added in Cloud Admin.
    Admin,
}

/// What DNS answered for a name at its last check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum DnsProof {
    /// Not checked yet.
    Unchecked,
    /// It points at this server's address.
    Here,
    /// It points somewhere else.
    Elsewhere,
    /// It has no address record.
    Missing,
    /// The server's own address is not set, so where it points says nothing.
    Unknown,
}

/// What the last HTTPS check of a name found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum CertificateProof {
    /// Not checked yet.
    Unchecked,
    /// The hub answered over HTTPS with a certificate a browser trusts.
    Valid,
    /// It answered, with a certificate no browser trusts (such as the edge's own CA).
    Untrusted,
    /// It did not answer over HTTPS.
    Failed,
}

/// One name on the list, as the store holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: NameKind,
    pub part: Option<Part>,
    pub source: NameSource,
    pub dns: DnsProof,
    pub certificate: CertificateProof,
    pub message: Option<String>,
    pub checked_at: Option<u64>,
    pub added_by: String,
    pub added_at: u64,
}

impl Entry {
    /// Whether the hub may send requests to this name: its certificate is valid, and it points
    /// here (or the server's own address is not known, so that cannot be asked).
    pub fn proven(&self) -> bool {
        self.certificate == CertificateProof::Valid
            && matches!(self.dns, DnsProof::Here | DnsProof::Unknown)
    }
}

/// A name the list may hold, lowercase without a trailing dot: a host name of labels (any
/// ending), or an IP address. `None` when it is neither.
pub fn name_of(raw: &str) -> Option<(String, NameKind)> {
    let raw = raw.trim().trim_end_matches('.').to_ascii_lowercase();
    let bare = raw
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(&raw);
    if let Ok(ip) = bare.parse::<IpAddr>() {
        return Some((ip.to_string(), NameKind::Address));
    }
    let labels_fine = raw.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    let fine = raw.len() <= 253 && labels_fine && raw.contains('.');
    // `localhost` names this machine alone; the rest have a dot, any ending.
    (fine || raw == "localhost").then_some((raw, NameKind::Name))
}

/// `hosts_list`'s answer: every name the server answers to, and the parts' addresses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct HostsAnswer {
    /// Every name and address on the list, the parts' own names first.
    pub names: Vec<HostView>,
    /// Where each part is reached from the name this page is open on.
    pub parts: Vec<PartView>,
    /// The server's public address (deploy-time): a name points here to be proven.
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    /// How many of the spaces' own domains are live (each space's own, on its address page).
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub space_domains: u64,
    /// Whether this person may change the list (`service:manage`).
    pub can_change: bool,
}

/// One name on the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct HostView {
    pub name: String,
    pub kind: NameKind,
    /// The part it serves at its root (`site`, `app`, `auth`, `mcp`, `api`, `ops`); none: every
    /// part under its path.
    pub part: Option<String>,
    pub source: NameSource,
    pub dns: DnsProof,
    pub certificate: CertificateProof,
    /// Whether the hub sends its part's requests here.
    pub proven: bool,
    /// What the last check found, in words.
    pub message: Option<String>,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub checked_at: Option<u64>,
    /// Whether it is the name this page is open on.
    pub here: bool,
}

/// One part, and where it is reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PartView {
    /// `site`, `app`, `auth`, `mcp`, `api` or `ops`.
    pub part: String,
    /// Its path on every name.
    pub path: String,
    /// Its own name, when one is assigned.
    pub name: Option<String>,
    /// Whether that name is proven, so requests are sent there.
    pub proven: bool,
    /// Where it is reached from the name this page is open on.
    pub url: String,
}

/// `hosts_add`: a name the server answers to, and the part it serves at its root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct HostAdd {
    /// A name with any ending (`example.sh`, `hub.example.com`) or an IP address.
    pub name: String,
    /// `site`, `app`, `auth`, `mcp`, `api` or `ops`; none: every part under its path, none at
    /// its root. A part another name holds moves to this one.
    #[serde(default)]
    pub part: Option<String>,
}

/// `hosts_check`, `hosts_remove`: one name on the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct HostNamed {
    pub name: String,
}

/// What a change recorded, and the list as it is now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct HostsChanged {
    /// The audit line's words.
    pub recorded: String,
    pub hosts: HostsAnswer,
}
