//! A telemetry report: what one hub did on one UTC day, and nothing else, in the envelope every
//! emitted record carries (`devagotchi_contracts::Envelope`, `.ai/ops/patterns/measurement.md`).
//! The fields are fixed ([`parse`] refuses any other), every name in it comes from a fixed
//! vocabulary or a rule ([`Report::check`]), and a receiving hub refuses a report that does not
//! check out. A test fails if a field is added without being listed in `docs/telemetry.md`, and
//! the report is held to its JSON Schema (`docs/telemetry/v2.schema.json`).
//!
//! Version 2 put the report in the envelope: the install's random id (`hub`) so installs can be
//! counted, the build's channel, the boards held and the errors by code. No hub on a release
//! sent version 1 (it came after v0.1.0), so a receiver takes version 2 alone.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{
    Edition, Envelope, Origin, PLATFORM_ARCHES, PLATFORM_OSES, valid_build_name, valid_platform,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ops::analytics::funnel::FAMILIES;

/// The report's contract and version; a receiver takes only this one.
pub const SCHEMA: &str = "devagotchi.telemetry/2";
/// The envelope's `source` and `kind` for a report.
pub const SOURCE: &str = "telemetry";
pub const KIND: &str = "report.daily";
/// The report's own fields, beside the envelope's.
pub const FIELDS: [&str; 9] = [
    "day", "host", "accounts", "machines", "boards", "clients", "plugins", "calls", "errors",
];
/// The most (tool, outcome) rows a report carries; the rest are counted as `other`.
pub const MOST_CALLS: usize = 400;
/// The most plugin versions a report carries.
pub const MOST_PLUGINS: usize = 16;
/// What a name outside its vocabulary is counted as.
pub const OTHER: &str = "other";
/// A hub's age in days, in buckets: how long hubs keep running, without a date that could
/// single one out.
pub const AGES: [&str; 6] = ["0-1", "2-7", "8-30", "31-90", "91-365", "366+"];

/// What the install's id is and is not tied to, in the words every surface uses (`/admin/telemetry`,
/// `docs/telemetry.md`).
pub const INSTALL_ID_SAYS: &str = "This hub's install id is random, made when it first started; it is tied to no name, address, hardware or account, and every report carries it so installs can be counted. Make a new one at any time: the reports already made keep the one they carry.";

/// `ops_telemetry_install_reset`'s answer: the install's new id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InstallId {
    /// 32 hex, random.
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    /// What every record carries: `schema` ([`SCHEMA`]), `id` (random, for this report alone),
    /// `source` and `kind`, `at_ms` (when it was made), and the hub's `hub` (its install id),
    /// `edition`, `build` and `channel`.
    #[serde(flatten)]
    pub envelope: Envelope,
    /// The UTC day it counts, `YYYY-MM-DD`.
    pub day: String,
    pub host: Host,
    /// Accounts that made at least one call that day.
    pub accounts: u64,
    /// Machines enrolled and not revoked, by platform (`linux-x86_64`, or `unknown`).
    pub machines: BTreeMap<String, u64>,
    /// Boards the hub holds, every tenant's: how many, never whose.
    pub boards: u64,
    /// Calls by the family of AI client that made them (`claude`, `chatgpt`, `grok`, `cursor`,
    /// `other`, or `none` for a caller that registered no name).
    pub clients: BTreeMap<String, u64>,
    /// Calls by the Devagotchi plugin's version, for calls that came through it.
    pub plugins: BTreeMap<String, u64>,
    /// The audit chain's lines that day, by tool and outcome.
    pub calls: Vec<Calls>,
    /// The lines that were refusals or failures, by their code.
    pub errors: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Host {
    /// The hub's own operating system and processor, or `other`.
    pub os: String,
    pub arch: String,
    /// One of [`AGES`].
    pub age_days: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Calls {
    pub tool: String,
    /// `ok`, an error code, or [`OTHER`].
    pub outcome: String,
    pub count: u64,
}

/// A tool or outcome name a report may carry: lowercase, digits, `_` and `.`, at most 48.
pub fn plain_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= 48
        && bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.')
}

/// Every tool the hub serves, by name: the only tool names a report carries.
pub fn declared_tools() -> BTreeSet<String> {
    crate::clients::mcp::Hub::router()
        .list_all()
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect()
}

/// The bucket of [`AGES`] a hub that first started at `started` is in at `now`.
pub fn age_days(started: u64, now: u64) -> &'static str {
    match now.saturating_sub(started) / super::DAY {
        0..=1 => AGES[0],
        2..=7 => AGES[1],
        8..=30 => AGES[2],
        31..=90 => AGES[3],
        91..=365 => AGES[4],
        _ => AGES[5],
    }
}

/// The machine this hub runs on, as a report says it.
pub fn this_host(started: u64, now: u64) -> Host {
    let known = |value: &str, known: &[&str]| {
        if known.contains(&value) {
            value.to_string()
        } else {
            OTHER.to_string()
        }
    };
    Host {
        os: known(std::env::consts::OS, &PLATFORM_OSES),
        arch: known(std::env::consts::ARCH, &PLATFORM_ARCHES),
        age_days: age_days(started, now).to_string(),
    }
}

/// What a day's report is made from: its counts by kind and key (`telemetry_counts`), and
/// the machines by platform now.
#[derive(Debug, Default, Clone)]
pub struct Made {
    pub counts: Vec<(String, String, u64)>,
    pub machines: BTreeMap<String, u64>,
    pub boards: u64,
}

/// What a report needs besides its counts: its id, its day, when it is made, and where from.
pub struct Making<'a> {
    pub id: String,
    pub day: &'a str,
    pub now: u64,
    pub origin: &'a Origin,
    pub host: Host,
}

/// The day's report. A tool the hub does not declare (`tools`) and an outcome that is not a
/// plain name are counted as [`OTHER`], so nothing a caller typed can reach a report.
pub fn make(making: Making<'_>, made: &Made, tools: &BTreeSet<String>) -> Report {
    let mut accounts = 0u64;
    let mut clients = BTreeMap::new();
    let mut plugins: BTreeMap<String, u64> = BTreeMap::new();
    let mut calls: BTreeMap<(String, String), u64> = BTreeMap::new();
    for (kind, key, count) in &made.counts {
        match kind.as_str() {
            "account" => accounts += 1,
            "client" => {
                let family = if FAMILIES.contains(&key.as_str()) || key == super::service::NO_CLIENT
                {
                    key.clone()
                } else {
                    OTHER.into()
                };
                *clients.entry(family).or_default() += count;
            }
            "plugin" if valid_build_name(key) => {
                *plugins.entry(key.clone()).or_default() += count;
            }
            "call" => {
                let (tool, outcome) = key.split_once(' ').unwrap_or((key, ""));
                let tool =
                    if tools.contains(tool) || (tool.starts_with("link.") && plain_name(tool)) {
                        tool
                    } else {
                        OTHER
                    };
                let outcome = if plain_name(outcome) { outcome } else { OTHER };
                *calls
                    .entry((tool.to_string(), outcome.to_string()))
                    .or_default() += count;
            }
            _ => {}
        }
    }
    let mut plugins: Vec<_> = plugins.into_iter().collect();
    plugins.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    plugins.truncate(MOST_PLUGINS);
    let mut calls: Vec<Calls> = calls
        .into_iter()
        .map(|((tool, outcome), count)| Calls {
            tool,
            outcome,
            count,
        })
        .collect();
    calls.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| (&a.tool, &a.outcome).cmp(&(&b.tool, &b.outcome)))
    });
    if calls.len() > MOST_CALLS {
        let rest: u64 = calls.drain(MOST_CALLS - 1..).map(|calls| calls.count).sum();
        calls.push(Calls {
            tool: OTHER.into(),
            outcome: OTHER.into(),
            count: rest,
        });
    }
    let machines = made
        .machines
        .iter()
        .map(|(platform, count)| {
            let platform = if valid_platform(platform) {
                platform.clone()
            } else {
                crate::machines::devices::UNKNOWN_PLATFORM.to_string()
            };
            (platform, *count)
        })
        .fold(BTreeMap::new(), |mut machines, (platform, count)| {
            *machines.entry(platform).or_default() += count;
            machines
        });
    let mut errors: BTreeMap<String, u64> = BTreeMap::new();
    for calls in calls
        .iter()
        .filter(|calls| crate::ops::observe::model::is_error(&calls.outcome))
    {
        *errors.entry(calls.outcome.clone()).or_default() += calls.count;
    }
    let at_ms = i64::try_from(making.now.saturating_mul(1000)).unwrap_or(i64::MAX);
    Report {
        envelope: Envelope::new(making.origin, SCHEMA, making.id, SOURCE, KIND.into(), at_ms),
        day: making.day.to_string(),
        host: making.host,
        accounts,
        machines,
        boards: made.boards,
        clients,
        plugins: plugins.into_iter().collect(),
        calls,
        errors,
    }
}

/// A report as a receiver reads it: JSON with no field but the envelope's and the report's
/// own, that checks out ([`Report::check`]).
pub fn parse(body: &[u8]) -> Result<Report, String> {
    let value: Value =
        serde_json::from_slice(body).map_err(|_| "not a telemetry report".to_string())?;
    let Some(fields) = value.as_object() else {
        return Err("not a telemetry report".into());
    };
    if let Some(other) = fields
        .keys()
        .find(|key| !Envelope::FIELDS.contains(&key.as_str()) && !FIELDS.contains(&key.as_str()))
    {
        return Err(format!("{other} is not a field of a report"));
    }
    let report: Report =
        serde_json::from_value(value).map_err(|_| "not a telemetry report".to_string())?;
    report.check()?;
    Ok(report)
}

/// The report's JSON Schema (`docs/telemetry/v2.schema.json` holds the same; a test keeps them
/// equal): the type's, with every envelope field a report always carries required and no other
/// field allowed.
#[cfg(test)]
pub fn json_schema() -> Value {
    let mut schema =
        serde_json::to_value(schemars::schema_for!(Report)).expect("telemetry report schema");
    if let Some(required) = schema["required"].as_array_mut() {
        for always in ["hub", "edition", "build", "channel"] {
            required.push(always.into());
        }
    }
    schema["additionalProperties"] = false.into();
    schema
}

fn hex32(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn iso_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        })
}

impl Report {
    /// Whether every field is inside its vocabulary or rule; else what is not.
    pub fn check(&self) -> Result<(), String> {
        let known = |value: &str, list: &[&str]| list.contains(&value) || value == OTHER;
        let envelope = &self.envelope;
        let checks: [(bool, &str); 17] = [
            (envelope.schema == SCHEMA, "schema"),
            (hex32(&envelope.id), "id"),
            (envelope.source == SOURCE && envelope.kind == KIND, "kind"),
            (envelope.hub.as_deref().is_some_and(hex32), "hub"),
            (envelope.edition.is_some(), "edition"),
            (
                envelope.build.as_deref().is_some_and(valid_build_name),
                "build",
            ),
            (envelope.channel.is_some(), "channel"),
            (
                envelope.attributes.is_empty() && envelope.check().is_ok(),
                "envelope",
            ),
            (iso_day(&self.day), "day"),
            (known(&self.host.os, &PLATFORM_OSES), "host.os"),
            (known(&self.host.arch, &PLATFORM_ARCHES), "host.arch"),
            (AGES.contains(&self.host.age_days.as_str()), "host.age_days"),
            (
                self.machines.len() <= PLATFORM_OSES.len() * PLATFORM_ARCHES.len() + 1
                    && self.machines.keys().all(|platform| {
                        valid_platform(platform)
                            || platform == crate::machines::devices::UNKNOWN_PLATFORM
                    }),
                "machines",
            ),
            (
                self.clients.keys().all(|family| {
                    FAMILIES.contains(&family.as_str()) || family == super::service::NO_CLIENT
                }),
                "clients",
            ),
            (
                self.plugins.len() <= MOST_PLUGINS
                    && self.plugins.keys().all(|version| valid_build_name(version)),
                "plugins",
            ),
            (
                self.calls.len() <= MOST_CALLS
                    && self
                        .calls
                        .iter()
                        .all(|calls| plain_name(&calls.tool) && plain_name(&calls.outcome)),
                "calls",
            ),
            (
                self.errors.len() <= MOST_CALLS && self.errors.keys().all(|code| plain_name(code)),
                "errors",
            ),
        ];
        match checks.iter().find(|(ok, _)| !ok) {
            Some((_, field)) => Err(format!("{field} is outside what a report may say")),
            None => Ok(()),
        }
    }

    /// The edition it says, as a word.
    pub fn edition(&self) -> &'static str {
        self.envelope.edition.map_or(OTHER, Edition::as_str)
    }
}
