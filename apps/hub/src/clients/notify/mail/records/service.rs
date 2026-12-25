//! The sending domain's records: planned from the provider in use's catalog entry, read in DNS
//! through the hub's resolver, and set through the DNS provider in use with the same zone
//! adapters the service's own names use (`crate::deployment::dns::zone`), each change on the home tenant's
//! audit chain before the next. Only a record whose name and value the hub knows is set; a DKIM
//! key the vendor makes for the account is said to be copied from the vendor.

use devagotchi_contracts::{BridgeError, BridgeResult};
use devagotchi_providers::{Kind, Provider, RecordPurpose, RecordType};

use super::model::{
    MailRecord, MailRecordsAnswer, Planned, RecordState, plan, spf_new, spf_of, spf_with,
};
use crate::clients::notify::mail::model::domain_of;
use crate::clients::notify::mail::service::Mail;
use crate::commercial::tenancy::address::lookup::{
    model::{CNAME, Data},
    service::Resolver,
};
use crate::deployment::dns::zone::{self, model::NewRecord};
use crate::identity::accounts::Accounts;
use crate::ops::providers::service::Providers;

/// How the records are reached for one caller.
pub struct Reach<'a> {
    pub mail: &'a Mail,
    pub providers: &'a Providers,
    pub resolver: &'a Resolver,
    /// Whether the DNS adapters not yet run against their vendor open for this caller
    /// (`dns.untried_adapters`).
    pub untried: bool,
    /// Whether this caller may set records (`service:manage`).
    pub may_set: bool,
    /// The tests' stand-in for the DNS provider.
    pub base: Option<String>,
}

fn refuse(code: &str, message: impl Into<String>) -> BridgeError {
    BridgeError::new(code, message)
}

fn plain(name: &str) -> String {
    name.trim_end_matches('.').to_ascii_lowercase()
}

/// What DNS answers at `planned`'s name, of its type, and where that leaves it.
async fn read_one(
    resolver: &Resolver,
    planned: &Planned,
) -> (Vec<String>, RecordState, Option<String>) {
    if planned.name.split('.').any(|label| label == "*") {
        return (Vec::new(), RecordState::AtVendor, None);
    }
    let found: Result<Vec<String>, String> = match planned.record_type {
        RecordType::Txt => resolver.txt(&planned.name).await,
        RecordType::Cname => resolver.ask(&planned.name, CNAME).await.map(|answer| {
            answer
                .records
                .into_iter()
                .filter_map(|record| match record.data {
                    Data::Cname(target) => Some(plain(&target)),
                    _ => None,
                })
                .collect()
        }),
        RecordType::Mx => return (Vec::new(), RecordState::Unread, planned.value.clone()),
    };
    let Ok(found) = found else {
        return (Vec::new(), RecordState::Unread, planned.value.clone());
    };
    match planned.purpose {
        RecordPurpose::Spf => {
            let spf = spf_of(&found);
            let kept: Vec<String> = spf.iter().map(|text| text.to_string()).collect();
            match spf.as_slice() {
                [] => (
                    kept,
                    RecordState::Missing,
                    Some(spf_new(&planned.mechanisms)),
                ),
                [one] => {
                    let (merged, lacked) = spf_with(one, &planned.mechanisms);
                    let state = if lacked {
                        RecordState::Wrong
                    } else {
                        RecordState::Right
                    };
                    (kept, state, Some(merged))
                }
                // Two SPF records make SPF fail (RFC 7208 §3.2): merged by hand.
                _ => (kept, RecordState::Wrong, None),
            }
        }
        RecordPurpose::Dmarc => {
            let dmarc: Vec<String> = found
                .into_iter()
                .filter(|text| text.trim().to_ascii_uppercase().starts_with("V=DMARC1"))
                .collect();
            let state = if dmarc.is_empty() {
                RecordState::Missing
            } else {
                RecordState::Right
            };
            (dmarc, state, planned.value.clone())
        }
        _ => {
            let want = planned.value.clone();
            let state = match (&want, found.is_empty()) {
                (_, true) => RecordState::Missing,
                (None, false) => RecordState::Present,
                (Some(want), false) => {
                    let want = match planned.record_type {
                        RecordType::Cname => plain(want),
                        _ => want.clone(),
                    };
                    if found.iter().any(|value| value.trim() == want) {
                        RecordState::Right
                    } else {
                        RecordState::Wrong
                    }
                }
            };
            (found, state, want)
        }
    }
}

/// The DNS provider in use, and whether the hub sets records there for this caller.
async fn dns_in_use(
    reach: &Reach<'_>,
) -> BridgeResult<Option<(crate::ops::providers::service::InUse, bool)>> {
    let in_use = reach.providers.in_use(Kind::Dns).await?;
    Ok(in_use.map(|in_use| {
        let sets =
            zone::supports(in_use.provider) && (reach.untried || zone::tried(in_use.provider));
        (in_use, sets)
    }))
}

/// The records the sending domain needs for the email provider in use (the custom SMTP entry's
/// when mail goes through the install's server), each as DNS answers it now.
pub async fn read(reach: &Reach<'_>) -> BridgeResult<(MailRecordsAnswer, Vec<Planned>)> {
    let domain = reach
        .mail
        .sender()
        .map(|sender| sender.address)
        .as_deref()
        .and_then(domain_of);
    let email = reach.providers.in_use(Kind::Email).await?;
    let dns = dns_in_use(reach).await?;
    let dns_provider = dns.as_ref().map(|(in_use, _)| in_use.provider.name.clone());
    let can_set = reach.may_set && dns.as_ref().is_some_and(|(_, sets)| *sets);
    let custom: Option<&'static Provider> = devagotchi_providers::find(Kind::Email, "smtp");
    let (entry, credentials) = match &email {
        Some(in_use) => (Some(in_use.provider), in_use.credentials.clone()),
        None => (custom, Default::default()),
    };
    let mut answer = MailRecordsAnswer {
        domain: domain.clone(),
        provider: email.as_ref().map(|in_use| in_use.provider.name.clone()),
        dns_provider,
        can_set,
        records: Vec::new(),
        message: String::new(),
    };
    let (Some(domain), Some(entry)) = (domain, entry) else {
        answer.message =
            "Set the address mail is sent as first: its domain is the one these records are for."
                .into();
        return Ok((answer, Vec::new()));
    };
    let planned = plan(&entry.domain_records, &domain, &credentials);
    for each in &planned {
        let (found, state, want) = read_one(reach.resolver, each).await;
        let settable = can_set
            && !each.per_account()
            && each.record_type != RecordType::Mx
            && want.is_some()
            && matches!(state, RecordState::Missing | RecordState::Wrong);
        answer.records.push(MailRecord {
            key: each.key(),
            purpose: each.purpose,
            record_type: each.record_type,
            name: each.name.clone(),
            want,
            priority: each.priority,
            found,
            state,
            settable,
            note: each.note.clone(),
        });
    }
    let count = |states: &[RecordState]| {
        let all = answer.records.iter();
        all.filter(|record| states.contains(&record.state)).count()
    };
    let wrong = count(&[RecordState::Missing, RecordState::Wrong]);
    let unread = count(&[RecordState::Unread]);
    let at_vendor = count(&[RecordState::AtVendor, RecordState::Present]);
    let records = |n: usize| {
        if n == 1 {
            "1 record".to_string()
        } else {
            format!("{n} records")
        }
    };
    answer.message = match (wrong, unread, at_vendor) {
        (0, 0, 0) => format!("Every record {domain} needs is in place."),
        (0, 0, n) => format!(
            "Every record the hub can check is in place; {n} more {} copied from {}'s dashboard.",
            if n == 1 { "is" } else { "are" },
            entry.name
        ),
        (0, n, _) => format!(
            "{} for {domain} could not be read in DNS: check again in a minute.",
            records(n)
        ),
        (n, 0, _) => format!(
            "{} for {domain} {} a change.",
            records(n),
            if n == 1 { "needs" } else { "need" }
        ),
        (n, u, _) => format!(
            "{} for {domain} {} a change, and {u} could not be read in DNS.",
            records(n),
            if n == 1 { "needs" } else { "need" }
        ),
    };
    Ok((answer, planned))
}

/// Set the records `keys` names through the DNS provider in use, as `by`: each one the hub can
/// set (its name and value known, missing or wrong), the SPF record merged into the one there,
/// each change on the home tenant's audit chain before the next. The changes made, in words, and
/// the records read again.
pub async fn set(
    reach: &Reach<'_>,
    accounts: &Accounts,
    by: &str,
    keys: &[String],
) -> BridgeResult<(Vec<String>, MailRecordsAnswer)> {
    let (answer, _) = read(reach).await?;
    let Some(domain) = answer.domain.clone() else {
        return Err(refuse("mail_no_sender", answer.message));
    };
    if keys.is_empty() {
        return Err(refuse(
            "invalid_request",
            "Name at least one record to set.",
        ));
    }
    let mut chosen = Vec::new();
    for key in keys {
        let record = answer
            .records
            .iter()
            .find(|record| &record.key == key)
            .ok_or_else(|| refuse("unknown_record", format!("{domain} needs no record {key}.")))?;
        if !record.settable {
            return Err(refuse(
                "not_settable",
                format!(
                    "The hub cannot set {key}: its value comes from the provider's dashboard, it is in place, or no DNS provider that sets records is connected."
                ),
            ));
        }
        chosen.push(record.clone());
    }
    let Some((dns, true)) = dns_in_use(reach).await? else {
        return Err(refuse(
            "dns_no_provider",
            "Connect a DNS provider the hub sets records at in Settings › Providers.",
        ));
    };
    let zone = zone::open(dns.provider, &dns.credentials, reach.base.as_deref())
        .map_err(|error| refuse("dns_failed", error.message().to_string()))?
        .ok_or_else(|| refuse("dns_not_supported", "The hub cannot set records there."))?;
    let found = zone
        .find(&domain)
        .await
        .map_err(|error| refuse("dns_failed", error.message().to_string()))?
        .ok_or_else(|| {
            refuse(
                "dns_no_zone",
                format!(
                    "{} holds no zone for {domain} that this connection reaches.",
                    dns.provider.name
                ),
            )
        })?;
    let home = accounts.home_tenant().await?;
    let mut changed = Vec::new();
    for record in chosen {
        let want = record.want.clone().unwrap_or_default();
        let kind = record.record_type.as_str();
        let held = zone
            .records(&found, &record.name)
            .await
            .map_err(|error| refuse("dns_failed", error.message().to_string()))?;
        // What it replaces: the one SPF record at its name, or the record of its type there.
        let replaced = held.iter().find(|each| {
            each.kind.eq_ignore_ascii_case(kind)
                && (record.purpose != RecordPurpose::Spf
                    || each
                        .content
                        .trim_matches('"')
                        .to_ascii_lowercase()
                        .starts_with("v=spf1"))
        });
        let new = NewRecord {
            kind,
            name: &record.name,
            content: &want,
        };
        let (event, words) = match replaced {
            Some(old) if record.state == RecordState::Wrong => (
                "mail.record.update",
                format!("{kind} {} from {} to {want}", record.name, old.content),
            ),
            _ => (
                "mail.record.create",
                format!("{kind} {} {want}", record.name),
            ),
        };
        accounts.record(&home, by, event, &words).await?;
        let made = match replaced {
            Some(old) if record.state == RecordState::Wrong => {
                zone.overwrite(&found, &old.id, new).await
            }
            _ => zone.create(&found, new).await,
        };
        if let Err(error) = made {
            let before = if changed.is_empty() {
                String::new()
            } else {
                format!(" Made before it: {}.", changed.join("; "))
            };
            return Err(refuse("dns_failed", format!("{}{before}", error.message())));
        }
        changed.push(words);
    }
    let (answer, _) = read(reach).await?;
    Ok((changed, answer))
}
