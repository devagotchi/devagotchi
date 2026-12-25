//! A zone's records as every adapter reads and writes them, whoever's domain it is, and the few
//! rules every adapter shares: names compared lowercase without their trailing dot, a name
//! relative to its zone and back, an id made safe for a path, and the id an adapter gives a value
//! of a record set when its vendor keeps sets, not records. No IO here.

/// A record a DNS provider holds, as its API answered it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The provider's id for it, which an overwrite or a delete names (for a vendor that keeps
    /// record sets, [`value_id`]).
    pub id: String,
    /// `A`, `AAAA`, `CNAME`, `MX`, `TXT`, … as the provider names it.
    pub kind: String,
    /// The full name, lowercase, without a trailing dot.
    pub name: String,
    /// What it holds: an address, a target name, a text.
    pub content: String,
    /// The provider's edge answers in its place (Cloudflare's orange cloud); false wherever the
    /// vendor has no such thing.
    pub proxied: bool,
}

/// A record to create, or to overwrite one with: always DNS only (not proxied), with the
/// adapter's time to live (the vendor's automatic one, or its documented default).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewRecord<'a> {
    /// `A`, `AAAA` or `CNAME` for the service's own hosts; `TXT` too for a space's own domain's
    /// ownership check (tenancy/address). The conformance suite holds the address kinds.
    pub kind: &'a str,
    pub name: &'a str,
    pub content: &'a str,
}

/// The zone's state when the vendor says it answers for the domain now.
pub const ACTIVE: &str = "active";
/// The zone's state when the vendor says it keeps the records but does not answer for them yet
/// (the domain's nameservers point elsewhere).
pub const PENDING: &str = "pending";
/// The zone's state when the vendor lists it in the account and says nothing more.
pub const LISTED: &str = "listed";

/// The zone that holds a name, at its provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The provider's id for it (its name, for a vendor that names zones by their domain).
    pub id: String,
    /// Its name: the domain it answers for (`example.com`).
    pub name: String,
    /// [`ACTIVE`], [`PENDING`], [`LISTED`], or the provider's own word for another state.
    pub status: String,
}

impl Found {
    /// Whether the provider says it answers for the domain now; none when it does not say.
    pub fn answering(&self) -> Option<bool> {
        match self.status.as_str() {
            ACTIVE => Some(true),
            LISTED => None,
            _ => Some(false),
        }
    }
}

/// Why a call to the provider did not do what was asked. The words are for the operator, in
/// the vendor's own terms with what to do next, and never hold a credential.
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

/// `name` relative to `zone`: empty for the zone itself, `app` for `app.example.com`; none when
/// it is not in the zone.
pub fn relative(name: &str, zone: &str) -> Option<String> {
    let (name, zone) = (plain(name), plain(zone));
    if name == zone {
        return Some(String::new());
    }
    name.strip_suffix(&format!(".{zone}")).map(str::to_string)
}

/// A name a vendor answered, relative (`@`, empty, `app`) or full (`app.example.com.`), as
/// the full name.
pub fn absolute(name: &str, zone: &str) -> String {
    let (name, zone) = (plain(name), plain(zone));
    if name.is_empty() || name == "@" {
        zone
    } else if name == zone || name.ends_with(&format!(".{zone}")) {
        name
    } else {
        format!("{name}.{zone}")
    }
}

/// An id or name a vendor gave, made safe to put in a path: letters, digits, `.`, `_`, `-` as
/// they are, `@` as `%40` and a wildcard's `*` as `%2A` (`*.hub`, every space's address);
/// anything else refused.
pub fn segment(provider: &str, id: &str) -> Result<String, ZoneError> {
    let fine = !id.is_empty()
        && id.len() <= 255
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-@*".contains(&byte));
    if fine && id != "." && id != ".." {
        Ok(id.replace('@', "%40").replace('*', "%2A"))
    } else {
        Err(ZoneError::Failed(format!(
            "{provider} gave an id that is not one: {id:?}."
        )))
    }
}

/// The id an adapter gives one value of a record set, for a vendor that keeps sets (a name and
/// a type) rather than records: `app.example.com A 203.0.113.7`.
pub fn value_id(name: &str, kind: &str, content: &str) -> String {
    format!("{name} {kind} {content}")
}

/// A [`value_id`]'s name, type and value.
pub fn of_value_id(id: &str) -> Option<(&str, &str, &str)> {
    let mut parts = id.splitn(3, ' ');
    Some((parts.next()?, parts.next()?, parts.next()?))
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

    #[test]
    fn a_name_is_relative_to_its_zone_and_back() {
        assert_eq!(
            relative("App.example.com.", "example.com"),
            Some("app".into())
        );
        assert_eq!(relative("example.com", "example.com."), Some(String::new()));
        assert_eq!(relative("example.net", "example.com"), None);
        assert_eq!(relative("badexample.com", "example.com"), None);
        for (said, full) in [
            ("@", "example.com"),
            ("", "example.com"),
            ("www", "www.example.com"),
            ("WWW.example.com.", "www.example.com"),
            ("example.com", "example.com"),
        ] {
            assert_eq!(absolute(said, "example.com"), full, "{said}");
        }
    }

    #[test]
    fn an_id_goes_into_a_path_only_when_it_is_plain() {
        assert_eq!(segment("X", "Z1PA6795UKMFR9").unwrap(), "Z1PA6795UKMFR9");
        assert_eq!(segment("X", "@").unwrap(), "%40");
        assert_eq!(
            segment("X", "11af3414-ebba-11e9-8df5-66fbe8a334b4").unwrap(),
            "11af3414-ebba-11e9-8df5-66fbe8a334b4"
        );
        for bad in ["", "..", "a/b", "a?b", "a b", "a%2Fb"] {
            assert!(segment("X", bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_value_id_holds_its_name_its_type_and_its_value() {
        let id = value_id("app.example.com", "AAAA", "2001:db8::7");
        assert_eq!(
            of_value_id(&id),
            Some(("app.example.com", "AAAA", "2001:db8::7"))
        );
        let text = value_id("example.com", "TXT", "\"v=spf1 -all\"");
        assert_eq!(of_value_id(&text).unwrap().2, "\"v=spf1 -all\"");
    }
}
