//! Azure DNS's record sets as its API holds them and takes them: a set's values read by type,
//! a TXT value cut into strings of at most 255 characters, the body that makes a set hold
//! exactly its values, and the page token of a `nextLink`. No IO here.
use serde_json::{Map, Value, json};

use super::TXT_STRING;
use crate::dns::zone::model::ZoneError;

pub(super) fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One record set as Azure DNS holds it.
pub(super) struct Set {
    /// The full name.
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) ttl: u64,
    pub(super) values: Vec<String>,
    /// Its metadata, kept when the set is rewritten.
    pub(super) metadata: Value,
    /// Neither an alias record set nor of a type the hub cannot read.
    pub(super) plain: bool,
}

/// The text of `item`'s field `key`.
pub(super) fn text(item: &Value, key: &str) -> String {
    item[key].as_str().unwrap_or_default().to_string()
}

/// The values of a set of `kind`, one string a record; none for a type the hub does not read.
pub(super) fn values_of(kind: &str, properties: &Value) -> Option<Vec<String>> {
    let each = |field: &str, read: &dyn Fn(&Value) -> String| -> Vec<String> {
        properties[field]
            .as_array()
            .map(|items| items.iter().map(read).collect())
            .unwrap_or_default()
    };
    Some(match kind {
        "A" => each("ARecords", &|item: &Value| text(item, "ipv4Address")),
        "AAAA" => each("AAAARecords", &|item: &Value| text(item, "ipv6Address")),
        "CNAME" => properties["CNAMERecord"]["cname"]
            .as_str()
            .map(|target| vec![target.to_string()])
            .unwrap_or_default(),
        "TXT" => each("TXTRecords", &|item: &Value| {
            item["value"]
                .as_array()
                .map(|parts| parts.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default()
        }),
        "MX" => each("MXRecords", &|item: &Value| text(item, "exchange")),
        "NS" => each("NSRecords", &|item: &Value| text(item, "nsdname")),
        "PTR" => each("PTRRecords", &|item: &Value| text(item, "ptrdname")),
        "SRV" => each("SRVRecords", &|item: &Value| {
            format!(
                "{} {} {} {}",
                item["priority"],
                item["weight"],
                item["port"],
                item["target"].as_str().unwrap_or_default()
            )
        }),
        "CAA" => each("caaRecords", &|item: &Value| {
            format!(
                "{} {} \"{}\"",
                item["flags"],
                item["tag"].as_str().unwrap_or_default(),
                item["value"].as_str().unwrap_or_default()
            )
        }),
        "SOA" => properties["SOARecord"]["host"]
            .as_str()
            .map(|host| vec![host.to_string()])
            .unwrap_or_default(),
        _ => return None,
    })
}

/// A TXT value as the API takes it: strings of at most 255 characters.
pub(super) fn strings(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    if chars.is_empty() {
        return vec![String::new()];
    }
    chars
        .chunks(TXT_STRING)
        .map(|part| part.iter().collect())
        .collect()
}

/// The body that makes a set hold exactly its values.
pub(super) fn body_of(set: &Set) -> Result<Value, ZoneError> {
    let mut properties = Map::new();
    properties.insert("TTL".into(), set.ttl.into());
    if set.metadata.is_object() {
        properties.insert("metadata".into(), set.metadata.clone());
    }
    let values = &set.values;
    let (field, records) = match set.kind.as_str() {
        "A" => (
            "ARecords",
            values.iter().map(|v| json!({ "ipv4Address": v })).collect(),
        ),
        "AAAA" => (
            "AAAARecords",
            values.iter().map(|v| json!({ "ipv6Address": v })).collect(),
        ),
        "TXT" => (
            "TXTRecords",
            values
                .iter()
                .map(|v| json!({ "value": strings(v) }))
                .collect(),
        ),
        "CNAME" => match values.as_slice() {
            [target] => ("CNAMERecord", json!({ "cname": target })),
            _ => {
                return Err(failed(format!(
                    "Azure DNS holds one CNAME record at a name, and {} would hold {}.",
                    set.name,
                    values.len()
                )));
            }
        },
        other => {
            return Err(failed(format!(
                "The hub writes A, AAAA, CNAME and TXT record sets at Azure DNS, not {other}."
            )));
        }
    };
    properties.insert(field.into(), records);
    Ok(json!({ "properties": properties }))
}

/// The `$skipToken` of a `nextLink`, as its name and value.
pub(super) fn skip_token(link: &str) -> Option<(String, String)> {
    let url = reqwest::Url::parse(link).ok()?;
    url.query_pairs()
        .find(|(key, _)| key.eq_ignore_ascii_case("$skiptoken"))
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
}
