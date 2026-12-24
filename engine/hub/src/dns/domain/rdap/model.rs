//! RDAP as it is read: IANA's bootstrap registry for DNS (RFC 9224 §3, §4) and a registry's
//! domain object (RFC 9083 §5.3). No IO here.

use serde_json::Value;

/// IANA's bootstrap registry for DNS (https://www.iana.org/assignments/rdap-dns/).
pub const BOOTSTRAP: &str = "https://data.iana.org/rdap/dns.json";

/// The bootstrap registry: each entry's labels and the RDAP base URLs that serve them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bootstrap {
    pub publication: String,
    services: Vec<(Vec<String>, Vec<String>)>,
}

impl Bootstrap {
    /// `text` as the registry, version "1.0" (RFC 9224 §3): `services` is an array of two arrays,
    /// the entries (top-level domains) and the service URLs.
    pub fn parse(text: &str) -> Result<Self, String> {
        let json: Value = serde_json::from_str(text)
            .map_err(|error| format!("IANA's RDAP bootstrap file is not JSON: {error}"))?;
        if json["version"] != "1.0" {
            return Err(format!(
                "IANA's RDAP bootstrap file is version {}, not 1.0",
                json["version"]
            ));
        }
        let strings = |value: &Value| -> Option<Vec<String>> {
            value
                .as_array()?
                .iter()
                .map(|item| item.as_str().map(str::to_string))
                .collect()
        };
        let services = json["services"]
            .as_array()
            .ok_or("IANA's RDAP bootstrap file has no services")?
            .iter()
            .map(|service| {
                let entries = strings(&service[0])?;
                let urls = strings(&service[1])?;
                Some((
                    entries
                        .into_iter()
                        .map(|entry| entry.to_ascii_lowercase())
                        .collect(),
                    urls,
                ))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or("IANA's RDAP bootstrap file has a service that is not two lists")?;
        Ok(Self {
            publication: json["publication"].as_str().unwrap_or_default().to_string(),
            services,
        })
    }

    /// The base URLs that serve `name`: those of its longest matching entry, label by label from
    /// the right (RFC 9224 §4), HTTPS ones first (§3: "the secure versions of the transport
    /// protocol SHOULD be preferred").
    pub fn bases(&self, name: &str) -> Vec<String> {
        let labels: Vec<&str> = name.trim_end_matches('.').split('.').collect();
        let suffix = |count: usize| {
            labels[labels.len() - count..]
                .join(".")
                .to_ascii_lowercase()
        };
        for count in (1..=labels.len()).rev() {
            let wanted = suffix(count);
            let mut found: Vec<String> = self
                .services
                .iter()
                .filter(|(entries, _)| entries.contains(&wanted))
                .flat_map(|(_, urls)| urls.iter().cloned())
                .collect();
            if !found.is_empty() {
                found.sort_by_key(|url| !url.starts_with("https://"));
                found.dedup();
                return found;
            }
        }
        Vec::new()
    }
}

/// The registrar of a domain, as its registry names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sponsor {
    /// The jCard's `fn` (RFC 9083 §3), else the entity's handle.
    pub name: String,
    /// Its `IANA Registrar ID` among the entity's `publicIds` (§4.8).
    pub iana_id: Option<u32>,
}

/// A domain object (RFC 9083 §5.3), the parts the hub shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Registration {
    /// Its `ldhName`, lowercase.
    pub domain: String,
    pub registrar: Option<Sponsor>,
    /// Its `status` values, as the registry gives them (`active`, `client transfer prohibited`).
    pub status: Vec<String>,
    /// The `eventDate` of its `registration` event, as given (RFC 3339).
    pub registered: Option<String>,
    /// The `eventDate` of its `expiration` event.
    pub expires: Option<String>,
    /// Its nameservers' `ldhName`s, lowercase, without the trailing dot.
    pub nameservers: Vec<String>,
}

/// `text`, a registry's answer to `domain/<name>`, as a registration.
pub fn domain(text: &str) -> Result<Registration, String> {
    let json: Value = serde_json::from_str(text)
        .map_err(|error| format!("the registry's RDAP answer is not JSON: {error}"))?;
    if json["objectClassName"] != "domain" {
        return Err("the registry's RDAP answer is not a domain object".into());
    }
    let event = |action: &str| {
        json["events"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|event| event["eventAction"] == action)
            .and_then(|event| event["eventDate"].as_str())
            .map(str::to_string)
    };
    let names = |value: &Value| -> Vec<String> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item["ldhName"].as_str())
            .map(|name| name.trim_end_matches('.').to_ascii_lowercase())
            .collect()
    };
    Ok(Registration {
        domain: json["ldhName"]
            .as_str()
            .unwrap_or_default()
            .trim_end_matches('.')
            .to_ascii_lowercase(),
        registrar: registrar(&json["entities"]),
        status: json["status"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        registered: event("registration"),
        expires: event("expiration"),
        nameservers: names(&json["nameservers"]),
    })
}

/// The entity among `entities` whose roles include `registrar` (RFC 9083 §10.2.4).
fn registrar(entities: &Value) -> Option<Sponsor> {
    let entity = entities.as_array()?.iter().find(|entity| {
        entity["roles"]
            .as_array()
            .is_some_and(|roles| roles.iter().any(|role| role == "registrar"))
    })?;
    let iana_id = entity["publicIds"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|id| id["type"] == "IANA Registrar ID")
        .and_then(|id| id["identifier"].as_str())
        .and_then(|id| id.trim().parse().ok());
    let name = vcard_name(&entity["vcardArray"])
        .or_else(|| entity["handle"].as_str().map(str::to_string))
        .unwrap_or_default();
    Some(Sponsor { name, iana_id })
}

/// The `fn` of a jCard, `["vcard", [["fn", {}, "text", "Name"], …]]`; none when it is empty
/// (redacted, RFC 9083 §3).
fn vcard_name(card: &Value) -> Option<String> {
    card[1]
        .as_array()?
        .iter()
        .find(|property| property[0] == "fn")
        .and_then(|property| property[3].as_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}

/// The words of an RDAP error answer (RFC 9083 §6: `errorCode`, `title`, `description`).
pub fn error_words(text: &str) -> String {
    let json: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let mut words: Vec<String> = json["title"]
        .as_str()
        .map(str::to_string)
        .into_iter()
        .collect();
    words.extend(
        json["description"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string),
    );
    words.join(" ")
}
