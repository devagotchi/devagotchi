//! The records a sending domain needs, as the hub plans, reads and sets them: no IO. A provider's
//! records come from its catalog entry (`domain_records`), filled with the sending domain and the
//! account's credentials; a domain has one SPF record, so every SPF mechanism the provider needs is
//! merged into the one it has, never a second one beside it.

use devagotchi_providers::{DomainRecord, RecordPurpose, RecordType};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where a record stands in DNS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum RecordState {
    /// DNS answers what it should.
    Right,
    /// DNS answers nothing at its name.
    Missing,
    /// DNS answers something else.
    Wrong,
    /// Something is at its name, and its value is one the vendor makes for the account, so only
    /// the vendor can say it is the right one.
    Present,
    /// Its name is one the vendor makes for the account: the vendor's dashboard shows it.
    AtVendor,
    /// DNS could not be read, or the hub does not read this type.
    Unread,
}

/// One record, as Settings › Email shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailRecord {
    /// `<type> <name>`: what a person asks to set.
    pub key: String,
    pub purpose: RecordPurpose,
    #[serde(rename = "type")]
    pub record_type: RecordType,
    /// Its full name, the sending domain in it (`*` for a label the vendor makes).
    pub name: String,
    /// What it should hold; for SPF, the whole record with the provider's mechanism merged in.
    /// None: the vendor's dashboard gives it.
    pub want: Option<String>,
    pub priority: Option<u16>,
    /// What DNS answers at its name now, of its type.
    pub found: Vec<String>,
    pub state: RecordState,
    /// Whether the hub can set it through the DNS provider in use.
    pub settable: bool,
    /// The vendor's words about it.
    pub note: Option<String>,
}

/// `notify_mail_records_get`: the records the sending domain needs for the provider in use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailRecordsAnswer {
    /// The domain mail is sent from (the sender's); none until the sender is set.
    pub domain: Option<String>,
    /// The email provider in use; none when mail goes through the install's server.
    pub provider: Option<String>,
    /// The DNS provider in use, when one is connected.
    pub dns_provider: Option<String>,
    /// Whether this person may have the hub set them (`service:manage`) and a DNS provider that
    /// sets records is in use.
    pub can_set: bool,
    pub records: Vec<MailRecord>,
    /// What the records come to, in one line.
    pub message: String,
}

/// `notify_mail_records_set`: set these records (by `key`) through the DNS provider in use.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct MailRecordsSet {
    pub keys: Vec<String>,
}

/// What a set did, and the records read again after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailRecordsSetAnswer {
    /// Each change made, in words.
    pub changed: Vec<String>,
    pub answer: MailRecordsAnswer,
}

/// A record planned for a domain: its name and value filled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub purpose: RecordPurpose,
    pub record_type: RecordType,
    pub name: String,
    /// For SPF, the mechanisms to include; otherwise the value, when it is known.
    pub value: Option<String>,
    pub mechanisms: Vec<String>,
    pub priority: Option<u16>,
    pub note: Option<String>,
}

impl Planned {
    pub fn key(&self) -> String {
        format!("{} {}", self.record_type.as_str(), self.name)
    }

    /// Whether the vendor makes its name or value for each account.
    pub fn per_account(&self) -> bool {
        self.name.split('.').any(|label| label == "*")
            || (self.purpose != RecordPurpose::Spf && self.value.is_none())
    }
}

/// `template` with `{domain}` and the credentials in it; `None` when it names something else.
fn filled(
    template: &str,
    domain: &str,
    credentials: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    let mut values = credentials.clone();
    values.insert("domain".into(), domain.to_string());
    devagotchi_providers::fill(template, &values).ok()
}

/// The records `entries` ask `domain` to publish, their SPF mechanisms merged into one record per
/// name.
pub fn plan(
    entries: &[DomainRecord],
    domain: &str,
    credentials: &std::collections::BTreeMap<String, String>,
) -> Vec<Planned> {
    let mut planned: Vec<Planned> = Vec::new();
    for entry in entries {
        let Some(name) = filled(&entry.name, domain, credentials) else {
            continue;
        };
        let name = name.to_ascii_lowercase();
        let value = entry
            .value
            .as_deref()
            .and_then(|value| filled(value, domain, credentials));
        if entry.purpose == RecordPurpose::Spf {
            if let Some(spf) = planned
                .iter_mut()
                .find(|each| each.purpose == RecordPurpose::Spf && each.name == name)
            {
                spf.mechanisms.extend(value);
                continue;
            }
            planned.push(Planned {
                purpose: entry.purpose,
                record_type: RecordType::Txt,
                name,
                value: None,
                mechanisms: value.into_iter().collect(),
                priority: None,
                note: entry.note.clone(),
            });
            continue;
        }
        planned.push(Planned {
            purpose: entry.purpose,
            record_type: entry.record_type,
            name,
            value,
            mechanisms: Vec::new(),
            priority: entry.priority,
            note: entry.note.clone(),
        });
    }
    planned
}

/// The SPF records among `texts` (TXT strings at one name).
pub fn spf_of(texts: &[String]) -> Vec<&String> {
    texts
        .iter()
        .filter(|text| text.trim().to_ascii_lowercase().starts_with("v=spf1"))
        .collect()
}

/// `record` (an SPF record) with each of `mechanisms` it lacks added before its `all` term; and
/// whether it lacked any.
pub fn spf_with(record: &str, mechanisms: &[String]) -> (String, bool) {
    let terms: Vec<&str> = record.split_whitespace().collect();
    let has = |mechanism: &str| {
        terms.iter().any(|term| {
            term.trim_start_matches(['+', '~', '?'])
                .eq_ignore_ascii_case(mechanism)
        })
    };
    let missing: Vec<&String> = mechanisms.iter().filter(|m| !has(m)).collect();
    if missing.is_empty() {
        return (record.trim().to_string(), false);
    }
    let all = terms.iter().position(|term| {
        term.trim_start_matches(['+', '-', '~', '?'])
            .eq_ignore_ascii_case("all")
    });
    let mut out: Vec<String> = terms.iter().map(|term| term.to_string()).collect();
    let at = all.unwrap_or(out.len());
    for (offset, mechanism) in missing.iter().enumerate() {
        out.insert(at + offset, (*mechanism).clone());
    }
    (out.join(" "), true)
}

/// A new SPF record holding `mechanisms`, soft-failing everything else (`~all`, as the vendors'
/// own examples do).
pub fn spf_new(mechanisms: &[String]) -> String {
    let mut out = vec!["v=spf1".to_string()];
    out.extend(mechanisms.iter().cloned());
    out.push("~all".into());
    out.join(" ")
}
