//! An act on a zone, whoever's names they are: find the zone that holds a domain, read and judge
//! each host's records, and set them as the plan says, each change recorded in the caller's
//! audit ledger before it is reported and the next is made. Every step is said in plain words
//! as it happens ([`Steps`]): to the fix's answer, and to whoever watches it live (the DNS
//! screen, through the fix's event stream). The service's own names (`super::service`) act
//! through this with the home tenant's chain; a customer's own domain (POA&M 97) is to act
//! through it with theirs.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`find`], [`judge`], [`apply`], [`Steps`] and the [`Ledger`] a caller records changes in, to
//! `super::service`.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `super::zone` (the adapter), `super::plan` (what each host should have), `super::model` (the
//! wire types a step and a change are).

use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Mutex;

use tokio::sync::mpsc::UnboundedSender;

use super::model::{DnsAction, DnsChange, DnsDone, DnsLeft, DnsOutcome, DnsStep, DnsStepKind};
use super::plan::{self, Judged, Step};
use super::zone::model::{Found, NewRecord, ZoneError};
use super::zone::{Pending, Zone};

/// The steps of one act, kept for its answer and sent, as each is taken, to whoever watches.
#[derive(Default)]
pub struct Steps {
    taken: Mutex<Vec<DnsStep>>,
    watching: Option<UnboundedSender<DnsStep>>,
}

impl Steps {
    /// Steps kept for the answer only.
    pub fn kept() -> Self {
        Self::default()
    }

    /// Steps kept, and each sent to `watching` as it is taken.
    pub fn watched(watching: UnboundedSender<DnsStep>) -> Self {
        Self {
            taken: Mutex::default(),
            watching: Some(watching),
        }
    }

    /// One step taken.
    pub fn say(&self, kind: DnsStepKind, host: Option<&str>, outcome: DnsOutcome, words: String) {
        let step = DnsStep {
            kind,
            host: host.map(str::to_string),
            outcome,
            words,
        };
        if let Some(watching) = &self.watching {
            // A watcher that left stops watching; the act goes on.
            let _ = watching.send(step.clone());
        }
        self.taken.lock().expect("steps lock").push(step);
    }

    /// Every step taken, in order.
    pub fn taken(&self) -> Vec<DnsStep> {
        self.taken.lock().expect("steps lock").clone()
    }
}

/// Where an act records each change it made: an audit chain. `event` is `dns.create`,
/// `dns.update` or `dns.delete`; `detail` names the host, the record and the provider, never a
/// credential. The error is in words, already logged by the ledger.
pub trait Ledger: Send + Sync {
    fn record<'a>(&'a self, event: &'a str, detail: &'a str) -> Pending<'a, ()>;
}

/// The zone at `zone`'s provider that holds `domain`, said as a step.
pub async fn find(zone: &Zone, domain: &str, steps: &Steps) -> Result<Option<Found>, ZoneError> {
    let provider = zone.provider_name();
    let said = |outcome, words| steps.say(DnsStepKind::Zone, None, outcome, words);
    match zone.find(domain).await {
        Ok(Some(found)) => {
            let state = match found.answering() {
                Some(true) => ", answering for the domain".to_string(),
                Some(false) => format!(
                    ", which {provider} says is {}: it keeps the records but does not answer for the domain until its nameservers point at {provider}",
                    found.status
                ),
                None => String::new(),
            };
            said(
                DnsOutcome::Done,
                format!("Found the zone {} at {provider}{state}.", found.name),
            );
            Ok(Some(found))
        }
        Ok(None) => {
            said(
                DnsOutcome::Failed,
                format!("{provider} holds no zone for {domain} that these credentials reach."),
            );
            Ok(None)
        }
        Err(error) => {
            said(
                DnsOutcome::Failed,
                format!("{provider} was not read: {}", error.message()),
            );
            Err(error)
        }
    }
}

/// Each of `hosts`' records at `found`, judged against an A to `ipv4` (and an AAAA to `ipv6`),
/// each said as a step.
pub async fn judge(
    zone: &Zone,
    found: &Found,
    hosts: &[String],
    ipv4: Ipv4Addr,
    ipv6: Option<Ipv6Addr>,
    steps: &Steps,
) -> Result<Vec<Judged>, ZoneError> {
    let mut judged = Vec::new();
    for host in hosts {
        let records = match zone.records(found, host).await {
            Ok(records) => records,
            Err(error) => {
                steps.say(
                    DnsStepKind::Read,
                    Some(host),
                    DnsOutcome::Failed,
                    format!("{host} was not read: {}", error.message()),
                );
                return Err(error);
            }
        };
        let one = plan::judge(&records, ipv4, ipv6);
        let now = if one.now.is_empty() {
            "no address records".to_string()
        } else {
            one.now
                .iter()
                .map(|record| record.describe())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let verdict = match &one.why {
            None => "it is right".to_string(),
            Some(why) => format!("it needs a change. {why}"),
        };
        steps.say(
            DnsStepKind::Read,
            Some(host),
            DnsOutcome::Done,
            format!("Read {host}: {now}; {verdict}"),
        );
        judged.push(one);
    }
    Ok(judged)
}

/// Why an act stopped part-way; the changes before it were made and recorded.
#[derive(Debug)]
pub enum Stopped {
    /// A change at the provider failed: what failed, with what was made before it.
    Change(ZoneError, String),
    /// The ledger did not take a change that was made: what, with what was made before it.
    Audit(String),
}

/// What a fix changes, and where it records each change.
pub struct Fix<'a> {
    /// Each host and its judged records, in order.
    pub planned: &'a [(String, Judged)],
    /// The hosts to set; none: all.
    pub hosts: &'a [String],
    /// The hosts whose CNAME, proxied record or stray address may be replaced.
    pub replace: &'a [String],
    /// The account the changes are made with, as the audit names it (its label).
    pub account: &'a str,
    pub ledger: &'a dyn Ledger,
}

/// `fix`'s plan carried out at `found`: only its hosts, a replacement only at a host it lets be
/// replaced. Each change is recorded in its ledger before the next is made; a host whose plan
/// replaces something it may not is left, and said why.
pub async fn apply(
    zone: &Zone,
    found: &Found,
    fix: Fix<'_>,
    steps: &Steps,
) -> Result<(Vec<DnsDone>, Vec<DnsLeft>), Stopped> {
    let Fix {
        planned,
        hosts,
        replace,
        account,
        ledger,
    } = fix;
    let provider = zone.provider_name();
    let (mut changed, mut left) = (Vec::new(), Vec::new());
    for (host, judged) in planned {
        let chosen = hosts.is_empty() || hosts.contains(host);
        if judged.steps.is_empty() || !chosen {
            continue;
        }
        if judged.needs_replace() && !replace.contains(host) {
            let why = format!(
                "{} It was left as it is: replacing it moves {host} to this server, and was not chosen.",
                judged.why.as_deref().unwrap_or_default(),
            );
            steps.say(
                DnsStepKind::Left,
                Some(host),
                DnsOutcome::Skipped,
                format!("Left {host} as it is: replacing what it points at was not chosen."),
            );
            left.push(DnsLeft {
                host: host.clone(),
                why,
            });
            continue;
        }
        for step in &judged.steps {
            let change = &step.change;
            if let Err(error) = carry_out(zone, found, host, step).await {
                steps.say(
                    DnsStepKind::Change,
                    Some(host),
                    DnsOutcome::Failed,
                    format!(
                        "Could not {} at {host}: {}",
                        change.describe(),
                        error.message()
                    ),
                );
                let words = format!(
                    "{}At {host}, {} was not done: {} Nothing after it was changed.",
                    done_so_far(&changed),
                    change.describe(),
                    error.message()
                );
                return Err(Stopped::Change(error, words));
            }
            steps.say(
                DnsStepKind::Change,
                Some(host),
                DnsOutcome::Done,
                format!("{} at {host}, at {provider}.", made(change)),
            );
            let event = match change.action {
                DnsAction::Create => "dns.create",
                DnsAction::Update => "dns.update",
                DnsAction::Delete => "dns.delete",
            };
            let detail = format!("{host}: {} at {account}", change.describe());
            if ledger.record(event, &detail).await.is_err() {
                steps.say(
                    DnsStepKind::Audit,
                    Some(host),
                    DnsOutcome::Failed,
                    "The audit log did not take that change, so nothing after it was changed."
                        .into(),
                );
                return Err(Stopped::Audit(format!(
                    "{}At {host}, {} was made at the provider but the audit chain did not take it. Nothing after it was changed; try again in a minute.",
                    done_so_far(&changed),
                    change.describe()
                )));
            }
            steps.say(
                DnsStepKind::Audit,
                Some(host),
                DnsOutcome::Done,
                format!("Recorded in the audit log as {event}."),
            );
            changed.push(DnsDone {
                host: host.clone(),
                change: change.clone(),
            });
        }
    }
    Ok((changed, left))
}

/// A change made, as a sentence's start: `Added A 203.0.113.7`, `Changed A 198.51.100.4 to A
/// 203.0.113.7`, `Removed CNAME preview.example.net (proxied)`.
fn made(change: &DnsChange) -> String {
    match (change.action, &change.was) {
        (DnsAction::Create, _) => format!("Added {}", change.record.describe()),
        (DnsAction::Update, Some(was)) => {
            format!("Changed {} to {}", was.describe(), change.record.describe())
        }
        (DnsAction::Update, None) => format!("Changed it to {}", change.record.describe()),
        (DnsAction::Delete, _) => format!("Removed {}", change.record.describe()),
    }
}

/// `Made 2 changes (app.example.com: create A …; …). `, or nothing.
fn done_so_far(changed: &[DnsDone]) -> String {
    if changed.is_empty() {
        return String::new();
    }
    let each: Vec<String> = changed
        .iter()
        .map(|done| format!("{}: {}", done.host, done.change.describe()))
        .collect();
    format!(
        "Made {} change{} ({}). ",
        changed.len(),
        if changed.len() == 1 { "" } else { "s" },
        each.join("; ")
    )
}

/// One step at the provider.
async fn carry_out(zone: &Zone, found: &Found, host: &str, step: &Step) -> Result<(), ZoneError> {
    let record = NewRecord {
        kind: &step.change.record.kind,
        name: host,
        content: &step.change.record.content,
    };
    match (step.change.action, step.id.as_deref()) {
        (DnsAction::Create, _) => zone.create(found, record).await,
        (DnsAction::Update, Some(id)) => zone.overwrite(found, id, record).await,
        (DnsAction::Delete, Some(id)) => zone.delete(found, id).await,
        (_, None) => Err(ZoneError::Failed(
            "the plan named no record to change.".into(),
        )),
    }
}
