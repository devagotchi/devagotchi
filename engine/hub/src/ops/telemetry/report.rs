//! A telemetry report: what one hub did on one UTC day, and nothing else. The fields are fixed
//! (`deny_unknown_fields`), every name in it comes from a fixed vocabulary or a rule
//! ([`Report::check`]), and a receiving hub refuses a report that does not check out. A test
//! fails if a field is added without being listed in `docs/telemetry.md`.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{PLATFORM_ARCHES, PLATFORM_OSES, valid_build_name, valid_platform};
use serde::{Deserialize, Serialize};

use crate::ops::analytics::funnel::FAMILIES;

/// The report's version; a receiver takes only the versions it knows.
pub const SCHEMA: u32 = 1;
/// The most (tool, outcome) rows a report carries; the rest are counted as `other`.
pub const MOST_CALLS: usize = 400;
/// The most plugin versions a report carries.
pub const MOST_PLUGINS: usize = 16;
/// What a name outside its vocabulary is counted as.
pub const OTHER: &str = "other";
/// A hub's age in days, in buckets: how long hubs keep running, without a date that could
/// single one out.
pub const AGES: [&str; 6] = ["0-1", "2-7", "8-30", "31-90", "91-365", "366+"];
/// The editions a report may say.
pub const EDITIONS: [&str; 2] = ["self_hosted", "hosted"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: u32,
    /// Random, for this report alone (32 hex): two reports of one hub cannot be joined.
    pub id: String,
    /// The UTC day it counts, `YYYY-MM-DD`.
    pub day: String,
    pub hub: Hub,
    /// Accounts that made at least one call that day.
    pub accounts: u64,
    /// Machines enrolled and not revoked, by platform (`linux-x86_64`, or `unknown`).
    pub machines: BTreeMap<String, u64>,
    /// Calls by the family of AI client that made them (`claude`, `chatgpt`, `grok`, `cursor`,
    /// `other`, or `none` for a caller that registered no name).
    pub clients: BTreeMap<String, u64>,
    /// Calls by the Devagotchi plugin's version, for calls that came through it.
    pub plugins: BTreeMap<String, u64>,
    /// The audit chain's lines that day, by tool and outcome.
    pub calls: Vec<Calls>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hub {
    /// The build (`main-9e38f47`, `0.2.0`).
    pub build: String,
    /// The hub's own operating system and processor, or `other`.
    pub os: String,
    pub arch: String,
    /// `self_hosted` or `hosted`.
    pub edition: String,
    /// One of [`AGES`].
    pub age_days: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    crate::mcp::Hub::router()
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

/// This hub, as a report says it.
pub fn this_hub(hosted: bool, started: u64, now: u64) -> Hub {
    let known = |value: &str, known: &[&str]| {
        if known.contains(&value) {
            value.to_string()
        } else {
            OTHER.to_string()
        }
    };
    Hub {
        build: crate::ops::diagnostics::BUILD.to_string(),
        os: known(std::env::consts::OS, &PLATFORM_OSES),
        arch: known(std::env::consts::ARCH, &PLATFORM_ARCHES),
        edition: EDITIONS[usize::from(hosted)].to_string(),
        age_days: age_days(started, now).to_string(),
    }
}

/// What a day's report is made from: its counts by kind and key (`telemetry_counts`), and
/// the machines by platform now.
#[derive(Debug, Default, Clone)]
pub struct Made {
    pub counts: Vec<(String, String, u64)>,
    pub machines: BTreeMap<String, u64>,
}

/// The day's report. A tool the hub does not declare (`tools`) and an outcome that is not a
/// plain name are counted as [`OTHER`], so nothing a caller typed can reach a report.
pub fn make(id: String, day: &str, hub: Hub, made: &Made, tools: &BTreeSet<String>) -> Report {
    let mut accounts = 0u64;
    let mut clients = BTreeMap::new();
    let mut plugins: BTreeMap<String, u64> = BTreeMap::new();
    let mut calls: BTreeMap<(String, String), u64> = BTreeMap::new();
    for (kind, key, count) in &made.counts {
        match kind.as_str() {
            "account" => accounts += 1,
            "client" => {
                let family =
                    if FAMILIES.contains(&key.as_str()) || key == super::counters::NO_CLIENT {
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
    Report {
        schema: SCHEMA,
        id,
        day: day.to_string(),
        hub,
        accounts,
        machines,
        clients,
        plugins: plugins.into_iter().collect(),
        calls,
    }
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
        let checks: [(bool, &str); 12] = [
            (self.schema == SCHEMA, "schema"),
            (hex32(&self.id), "id"),
            (iso_day(&self.day), "day"),
            (valid_build_name(&self.hub.build), "hub.build"),
            (known(&self.hub.os, &PLATFORM_OSES), "hub.os"),
            (known(&self.hub.arch, &PLATFORM_ARCHES), "hub.arch"),
            (EDITIONS.contains(&self.hub.edition.as_str()), "hub.edition"),
            (AGES.contains(&self.hub.age_days.as_str()), "hub.age_days"),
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
                    FAMILIES.contains(&family.as_str()) || family == super::counters::NO_CLIENT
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
        ];
        match checks.iter().find(|(ok, _)| !ok) {
            Some((_, field)) => Err(format!("{field} is outside what a report may say")),
            None => Ok(()),
        }
    }
}
