//! Cloud DNS's record sets as its API holds them: a set, and a value in master-file form (a TXT
//! value as quoted strings of at most 255 bytes, a CNAME target absolute) and back. No IO here.
use serde_json::{Value, json};

use crate::deployment::dns::zone::model::ZoneError;

pub(super) fn failed(message: impl Into<String>) -> ZoneError {
    ZoneError::Failed(message.into())
}

/// One record set as Cloud DNS holds it.
#[derive(Clone)]
pub(super) struct Set {
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) ttl: u64,
    /// As Cloud DNS answers them (a TXT quoted, a CNAME's target with its dot).
    pub(super) values: Vec<String>,
    /// A set with a routing policy: not the hub's to change.
    pub(super) plain: bool,
}

impl Set {
    pub(super) fn json(&self) -> Value {
        json!({ "name": format!("{}.", self.name), "type": self.kind, "ttl": self.ttl,
            "rrdatas": self.values })
    }
}

/// A value as Cloud DNS takes it: a TXT as quoted strings of at most 255 bytes, a CNAME's
/// target absolute (its trailing dot), anything else as it is.
pub(super) fn wire(kind: &str, content: &str) -> String {
    match kind {
        "TXT" => txt(content),
        "CNAME" if !content.ends_with('.') => format!("{content}."),
        _ => content.to_string(),
    }
}

/// `text` as RFC 1035 character-strings: quoted, `"` and `\` escaped, at most 255 bytes each.
pub(super) fn txt(text: &str) -> String {
    let mut parts = vec![String::new()];
    let mut size = 0;
    for c in text.chars() {
        if size + c.len_utf8() > 255 {
            parts.push(String::new());
            size = 0;
        }
        let part = parts.last_mut().expect("one part");
        if c == '"' || c == '\\' {
            part.push('\\');
        }
        part.push(c);
        size += c.len_utf8();
    }
    parts
        .iter()
        .map(|part| format!("\"{part}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A value as a record shows it: a CNAME's target without its trailing dot.
pub(super) fn shown(kind: &str, value: &str) -> String {
    match kind {
        "CNAME" => value.trim_end_matches('.').to_string(),
        _ => value.to_string(),
    }
}
