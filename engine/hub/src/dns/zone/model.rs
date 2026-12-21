//! A zone's records as every adapter reads and writes them, whoever's domain it is. No IO here.

/// A record a DNS provider holds, as its API answered it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The provider's id for it, which an overwrite or a delete names.
    pub id: String,
    /// `A`, `AAAA`, `CNAME`, `MX`, `TXT`, … as the provider names it.
    pub kind: String,
    /// The full name, lowercase, without a trailing dot.
    pub name: String,
    /// What it holds: an address, a target name, a text.
    pub content: String,
    /// The provider's edge answers in its place (Cloudflare's orange cloud).
    pub proxied: bool,
}

/// A record to create, or to overwrite one with: always DNS only (not proxied), with the
/// provider's automatic time to live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewRecord<'a> {
    /// `A` or `AAAA`.
    pub kind: &'a str,
    pub name: &'a str,
    pub content: &'a str,
}

/// The zone that holds a name, at its provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The provider's id for it.
    pub id: String,
    /// Its name: the domain it answers for (`example.com`).
    pub name: String,
    /// The provider's word for its state (`active`; `pending` until the domain's nameservers
    /// point at the provider).
    pub status: String,
}

impl Found {
    /// Whether the provider says it answers for the domain now.
    pub fn active(&self) -> bool {
        self.status == "active"
    }
}

/// Why a call to the provider did not do what was asked. The words are for the operator and
/// never hold a credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneError {
    /// The provider refused the credentials, or they may not do this.
    Refused(String),
    /// The provider could not be reached, or answered with an error or something unexpected.
    Failed(String),
}

impl ZoneError {
    pub fn message(&self) -> &str {
        match self {
            ZoneError::Refused(message) | ZoneError::Failed(message) => message,
        }
    }
}

/// The names that may hold the zone of `name`: `name` itself, then each parent down to two
/// labels (`app.example.co.uk`, `example.co.uk`, `co.uk`).
pub fn zone_candidates(name: &str) -> Vec<String> {
    let labels: Vec<&str> = name.split('.').filter(|label| !label.is_empty()).collect();
    (0..labels.len().saturating_sub(1))
        .map(|start| labels[start..].join("."))
        .collect()
}

/// A name as providers compare them: lowercase, without a trailing dot.
pub fn plain(name: &str) -> String {
    name.trim().trim_end_matches('.').to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_s_zone_is_looked_for_from_the_name_up_to_two_labels() {
        assert_eq!(
            zone_candidates("app.example.co.uk"),
            ["app.example.co.uk", "example.co.uk", "co.uk"]
        );
        assert_eq!(zone_candidates("example.com"), ["example.com"]);
        assert!(zone_candidates("localhost").is_empty());
    }

    #[test]
    fn names_compare_lowercase_without_their_trailing_dot() {
        assert_eq!(plain(" App.Example.COM. "), "app.example.com");
    }
}
