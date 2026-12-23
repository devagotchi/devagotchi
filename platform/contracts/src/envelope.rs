//! The envelope: the metadata every record the hub emits carries, whatever it is
//! (`.ai/ops/patterns/measurement.md`, "The envelope"). A signal to an operator's sink
//! (`devagotchi.signal/v1`), the daily telemetry report (`devagotchi.telemetry/2`) and whatever
//! comes next each put their own fields beside these, so one reader can tell any record's
//! contract, origin and meaning before it reads the rest. Its JSON Schema is
//! `docs/envelope/v1.schema.json`, generated from [`Envelope`].
//!
//! Every value here is bounded: a hub's id is random and made for that install alone, the
//! edition, build and channel come from the hub's own build, and `attributes` take names and
//! values from fixed vocabularies, never an account, a name, an address or anything typed.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The envelope's own version.
pub const ENVELOPE_SCHEMA: &str = "devagotchi.envelope/v1";
/// The most attributes one record carries.
pub const MOST_ATTRIBUTES: usize = 16;

/// The edition of the hub that emitted a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// A hub its owner runs.
    SelfHosted,
    /// The hosted service.
    Hosted,
}

impl Edition {
    pub fn as_str(self) -> &'static str {
        match self {
            Edition::SelfHosted => "self_hosted",
            Edition::Hosted => "hosted",
        }
    }
}

/// An attribute's value: a word from a fixed set, a number or a flag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Attribute {
    Word(String),
    Number(f64),
    Flag(bool),
}

/// Where a record comes from: the hub that emitted it. Stamped on each record by its emitter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// The install's id: 32 hex, random, made when the hub first started and tied to nothing
    /// else; `None` until the hub has read it.
    pub hub: Option<String>,
    pub edition: Option<Edition>,
    /// The build (`main-9e38f47`, `0.2.0`, `dev`).
    pub build: String,
    /// `release`, `main`, `ci` or `dev`, from the build.
    pub channel: String,
}

/// What every emitted record carries. The fields after `kind` are optional on the wire for the
/// contracts that had none before them (a signal of version 1 gained them as optional keys);
/// a hub always sends them, and a contract that requires them says so (the telemetry report).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Envelope {
    /// The record's contract and its version: `devagotchi.signal/v1`, `devagotchi.telemetry/2`.
    pub schema: String,
    /// Unique for this record; a receiver deduplicates by it.
    pub id: String,
    /// Where it comes from, the domain: `board`, `tenancy`, `audit`, `telemetry`, `ui`.
    pub source: String,
    /// What happened, in that domain's words: `ticket.claimed`, `tool.read_file`,
    /// `report.daily`.
    pub kind: String,
    /// When, in milliseconds since the Unix epoch.
    pub at_ms: i64,
    /// The emitting hub's install id: 32 hex, random, made when it first started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<Edition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    /// Bounded attributes: names and values from fixed vocabularies, at most
    /// [`MOST_ATTRIBUTES`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, Attribute>,
}

impl Envelope {
    /// A record of `schema` from `origin`: `id`, from `source`, of `kind`, at `at_ms`.
    pub fn new(
        origin: &Origin,
        schema: &str,
        id: String,
        source: &str,
        kind: String,
        at_ms: i64,
    ) -> Self {
        Self {
            schema: schema.into(),
            id,
            source: source.into(),
            kind,
            at_ms,
            hub: origin.hub.clone(),
            edition: origin.edition,
            build: Some(origin.build.clone()),
            channel: Some(origin.channel.clone()),
            attributes: BTreeMap::new(),
        }
    }

    /// The envelope's field names, in order: what a receiver that takes no other field allows
    /// beside a record's own.
    pub const FIELDS: [&'static str; 10] = [
        "schema",
        "id",
        "source",
        "kind",
        "at_ms",
        "hub",
        "edition",
        "build",
        "channel",
        "attributes",
    ];

    /// Whether every field is inside its rule; else which is not.
    pub fn check(&self) -> Result<(), &'static str> {
        let plain = |text: &str, most: usize| {
            !text.is_empty()
                && text.len() <= most
                && text.bytes().all(|b| {
                    b.is_ascii_lowercase()
                        || b.is_ascii_digit()
                        || matches!(b, b'_' | b'.' | b'-' | b'/')
                })
        };
        let hex32 = |text: &str| {
            text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        };
        if !(self.schema.starts_with("devagotchi.") && plain(&self.schema, 64)) {
            return Err("schema");
        }
        if self.id.is_empty() || self.id.len() > 160 {
            return Err("id");
        }
        if !plain(&self.source, 32) {
            return Err("source");
        }
        if self.kind.is_empty() || self.kind.len() > 96 {
            return Err("kind");
        }
        if self.hub.as_deref().is_some_and(|hub| !hex32(hub)) {
            return Err("hub");
        }
        if self
            .build
            .as_deref()
            .is_some_and(|build| !crate::valid_build_name(build))
        {
            return Err("build");
        }
        if self
            .channel
            .as_deref()
            .is_some_and(|channel| !["release", "main", "ci", "dev"].contains(&channel))
        {
            return Err("channel");
        }
        if self.attributes.len() > MOST_ATTRIBUTES
            || self.attributes.iter().any(|(name, value)| {
                !plain(name, 48) || matches!(value, Attribute::Word(word) if !plain(word, 64))
            })
        {
            return Err("attributes");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin() -> Origin {
        Origin {
            hub: Some("0123456789abcdef0123456789abcdef".into()),
            edition: Some(Edition::SelfHosted),
            build: "main-9e38f47".into(),
            channel: "main".into(),
        }
    }

    #[test]
    fn an_envelope_carries_its_origin_and_checks_every_field() {
        let mut envelope = Envelope::new(
            &origin(),
            "devagotchi.telemetry/2",
            "aa".repeat(16),
            "telemetry",
            "report.daily".into(),
            1_766_400_000_000,
        );
        assert_eq!(envelope.check(), Ok(()));
        let wire = serde_json::to_value(&envelope).unwrap();
        assert_eq!(wire["edition"], "self_hosted");
        assert_eq!(wire["channel"], "main");
        assert!(wire.get("attributes").is_none(), "no attributes, no key");
        let keys: Vec<&str> = wire
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert!(
            keys.iter().all(|key| Envelope::FIELDS.contains(key)),
            "{keys:?}"
        );
        envelope
            .attributes
            .insert("outcome".into(), Attribute::Word("ok".into()));
        assert_eq!(envelope.check(), Ok(()));
        envelope
            .attributes
            .insert("who".into(), Attribute::Word("Jesse Smith".into()));
        assert_eq!(
            envelope.check(),
            Err("attributes"),
            "a person's words are no attribute"
        );
        envelope.attributes.clear();
        envelope.hub = Some("not-an-id".into());
        assert_eq!(envelope.check(), Err("hub"));
        envelope.hub = None;
        envelope.channel = Some("beta".into());
        assert_eq!(envelope.check(), Err("channel"));
    }
}
