//! What an email entry says beyond every entry's fields: how its mail server's connection is
//! secured and on which port (a preset's fixed, a custom server's from a credential), and the
//! DNS records the domain mail is sent from publishes for it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How an SMTP connection is secured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum Tls {
    /// Plain, then STARTTLS (port 587, RFC 6409; STARTTLS required, never skipped).
    Starttls,
    /// TLS from the first byte (port 465, RFC 8314).
    Implicit,
    /// No TLS at all: only to this machine's own loopback (a local relay or bridge, a test's
    /// server); the hub refuses it for any other host.
    None,
}

impl Tls {
    /// Its name in a template's value and on the wire.
    pub fn parse(text: &str) -> Option<Tls> {
        match text.trim() {
            "starttls" => Some(Tls::Starttls),
            "implicit" => Some(Tls::Implicit),
            "none" => Some(Tls::None),
            _ => None,
        }
    }
}

/// An SMTP entry's port: fixed (a preset's), or a template of the credential that gives it
/// (a custom server's, `{port}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Port {
    Fixed(u16),
    From(String),
}

/// An SMTP entry's security: fixed (a preset's), or a template of the credential that gives it
/// (a custom server's, `{security}`), whose value is one of [`Tls`]'s names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Security {
    Fixed(Tls),
    From(String),
}

/// What a DNS record a sending domain publishes is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum RecordPurpose {
    /// SPF (RFC 7208): which servers may send as the domain. The domain has one SPF record; an
    /// entry gives the mechanism it adds to it (`include:spf.mtasv.net`).
    Spf,
    /// DKIM (RFC 6376): the key receivers check each message's signature against.
    Dkim,
    /// DMARC (RFC 7489): what receivers do with mail that fails SPF and DKIM, and where they
    /// report it.
    Dmarc,
    /// The return path (bounce or MAIL FROM domain): where bounces go, aligned with the domain.
    ReturnPath,
    /// A record the vendor checks to prove the domain is the account's.
    Verification,
}

/// A DNS record's type, as a mail vendor asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub enum RecordType {
    #[serde(rename = "TXT")]
    Txt,
    #[serde(rename = "CNAME")]
    Cname,
    #[serde(rename = "MX")]
    Mx,
}

impl RecordType {
    pub fn as_str(self) -> &'static str {
        match self {
            RecordType::Txt => "TXT",
            RecordType::Cname => "CNAME",
            RecordType::Mx => "MX",
        }
    }
}

/// A DNS record the domain mail is sent from publishes for this provider's mail to be delivered
/// and pass SPF, DKIM and DMARC, as the vendor's own pages ask for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct DomainRecord {
    pub purpose: RecordPurpose,
    #[serde(rename = "type")]
    pub record_type: RecordType,
    /// Its name, `{domain}` standing for the sending domain (`pm-bounces.{domain}`,
    /// `_dmarc.{domain}`). A label the vendor makes for each account is `*`
    /// (`*._domainkey.{domain}`): the vendor's dashboard gives it.
    pub name: String,
    /// What it holds, `{domain}` and the entry's credentials as templates (`{region}`); for
    /// SPF, the mechanism the domain's one SPF record includes. None: the vendor's dashboard
    /// gives it for each account.
    #[serde(default)]
    pub value: Option<String>,
    /// An MX record's preference.
    #[serde(default)]
    pub priority: Option<u16>,
    /// What the operator does about it, in the vendor's words: where a value is found, when it
    /// is needed.
    #[serde(default)]
    pub note: Option<String>,
}

impl DomainRecord {
    /// Whether the vendor makes its name or its value for each account, so only its dashboard
    /// gives it.
    pub fn per_account(&self) -> bool {
        self.value.is_none() || self.name.split('.').any(|label| label == "*")
    }
}
