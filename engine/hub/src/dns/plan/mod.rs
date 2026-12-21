//! One host's records judged against what it should have: whether it is right, missing or
//! elsewhere, why in words, and the steps that set it. No IO here.
//!
//! Only address records count (A, AAAA, CNAME); every other record at the name stays as it is.
//! A record already right is kept. A DNS-only A or AAAA with another address is updated in
//! place. A CNAME, a proxied record, a second address of a kind, or an AAAA when the server has
//! no IPv6 set is replaced: those steps say so (`replaces`), and a fix takes them only at a host
//! the operator names.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`judge`], to `super::service`.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `super::zone::model` (a record as the provider holds it), `super::model` (the wire types).

use std::net::{Ipv4Addr, Ipv6Addr};

use super::model::{DnsAction, DnsChange, DnsRecord, DnsState};
use super::zone::model::Record;

#[cfg(test)]
mod tests;

/// One step of a host's plan: the change, and the provider's id of the record an update or a
/// delete names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub change: DnsChange,
    pub id: Option<String>,
}

/// A host's records against what it should have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub state: DnsState,
    /// Its address records now.
    pub now: Vec<DnsRecord>,
    /// What is wrong, as a sentence; none when it is right.
    pub why: Option<String>,
    pub steps: Vec<Step>,
}

impl Judged {
    /// Whether a step replaces something, so the host must be named.
    pub fn needs_replace(&self) -> bool {
        self.steps.iter().any(|step| step.change.replaces)
    }
}

/// The records a host should have: an A to `ipv4`, and an AAAA to `ipv6` when it is set.
pub fn wanted(ipv4: Ipv4Addr, ipv6: Option<Ipv6Addr>) -> Vec<DnsRecord> {
    let mut want = vec![address("A", ipv4.to_string())];
    want.extend(ipv6.map(|ipv6| address("AAAA", ipv6.to_string())));
    want
}

fn address(kind: &str, content: String) -> DnsRecord {
    DnsRecord {
        kind: kind.to_string(),
        content,
        proxied: false,
    }
}

fn view(record: &Record) -> DnsRecord {
    DnsRecord {
        kind: record.kind.clone(),
        content: record.content.clone(),
        proxied: record.proxied,
    }
}

/// `records` (everything the provider holds at the host's name) against an A to `ipv4` and,
/// when set, an AAAA to `ipv6`.
pub fn judge(records: &[Record], ipv4: Ipv4Addr, ipv6: Option<Ipv6Addr>) -> Judged {
    let held: Vec<&Record> = records
        .iter()
        .filter(|record| matches!(record.kind.as_str(), "A" | "AAAA" | "CNAME"))
        .collect();
    let mut plan = Plan::default();
    // A CNAME holds the whole name: it goes before an address can take it.
    let cnames: Vec<&Record> = held.iter().copied().filter(|r| r.kind == "CNAME").collect();
    for cname in &cnames {
        plan.why.push(format!(
            "it is a CNAME to {}{}",
            cname.content,
            if cname.proxied { ", proxied" } else { "" }
        ));
        plan.delete(cname);
    }
    let of = |kind: &str| -> Vec<&Record> {
        held.iter()
            .copied()
            .filter(|record| record.kind == kind)
            .collect()
    };
    let named = cnames.is_empty();
    plan.kind("A", Some(ipv4.to_string()), &of("A"), named, |content| {
        content.parse::<Ipv4Addr>() == Ok(ipv4)
    });
    plan.kind(
        "AAAA",
        ipv6.map(|ipv6| ipv6.to_string()),
        &of("AAAA"),
        named,
        |content| ipv6.is_some_and(|ipv6| content.parse::<Ipv6Addr>() == Ok(ipv6)),
    );
    let state = if plan.steps.is_empty() {
        DnsState::Right
    } else if plan
        .steps
        .iter()
        .all(|step| step.change.action == DnsAction::Create)
    {
        DnsState::Missing
    } else {
        DnsState::Elsewhere
    };
    let why = (!plan.why.is_empty()).then(|| {
        let mut sentence = plan.why.join("; ");
        if let Some(first) = sentence.get(..1) {
            sentence.replace_range(..1, &first.to_ascii_uppercase());
        }
        sentence.push('.');
        sentence
    });
    Judged {
        state,
        now: held.into_iter().map(view).collect(),
        why,
        steps: plan.steps,
    }
}

#[derive(Default)]
struct Plan {
    steps: Vec<Step>,
    why: Vec<String>,
}

impl Plan {
    fn delete(&mut self, record: &Record) {
        self.steps.push(Step {
            change: DnsChange {
                action: DnsAction::Delete,
                record: view(record),
                was: None,
                replaces: true,
            },
            id: Some(record.id.clone()),
        });
    }

    /// The `kind` records `have` against `want` (none: the server has no address of that kind).
    /// `say_missing`: a missing record is worth saying (not when a CNAME held the name).
    fn kind(
        &mut self,
        kind: &str,
        want: Option<String>,
        have: &[&Record],
        say_missing: bool,
        right: impl Fn(&str) -> bool,
    ) {
        let Some(want) = want else {
            for record in have {
                self.why.push(format!(
                    "it has an {kind} record for {} and no IPv6 address is set for this server",
                    record.content
                ));
                self.delete(record);
            }
            return;
        };
        let keep = have
            .iter()
            .position(|record| !record.proxied && right(&record.content));
        let reuse = keep
            .or_else(|| have.iter().position(|record| !record.proxied))
            .or((!have.is_empty()).then_some(0));
        let Some(index) = reuse else {
            if say_missing {
                self.why.push(format!("it has no {kind} record"));
            }
            self.steps.push(Step {
                change: DnsChange {
                    action: DnsAction::Create,
                    record: address(kind, want),
                    was: None,
                    replaces: false,
                },
                id: None,
            });
            return;
        };
        let record = have[index];
        if keep != Some(index) {
            self.why.push(if record.proxied {
                format!(
                    "its {kind} record {} is proxied, so the provider's edge answers in place of this server",
                    record.content
                )
            } else {
                format!("its {kind} record points at {}", record.content)
            });
            self.steps.push(Step {
                change: DnsChange {
                    action: DnsAction::Update,
                    record: address(kind, want),
                    was: Some(view(record)),
                    replaces: record.proxied,
                },
                id: Some(record.id.clone()),
            });
        }
        for (other_index, other) in have.iter().enumerate() {
            if other_index != index {
                self.why.push(format!(
                    "it has another {kind} record, {}{}",
                    other.content,
                    if other.proxied { ", proxied" } else { "" }
                ));
                self.delete(other);
            }
        }
    }
}
