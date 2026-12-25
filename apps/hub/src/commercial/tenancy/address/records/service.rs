//! A domain's two records: what DNS answers for them ([`check`]), and setting them at the
//! domain's DNS provider through the space's own connection ([`set`]).

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, Ipv6Addr};

use devagotchi_contracts::{BridgeError, BridgeResult};
use devagotchi_providers::Provider;

use super::super::lookup::service::Resolver;
use super::super::model::{Checked, RecordState, address_state, ownership_state, txt_name};
use super::super::store::Claim;
use crate::deployment::dns::model::DnsAction;
use crate::deployment::dns::zone::{
    self,
    model::{NewRecord, ZoneError},
};

/// What DNS answers for `claim`'s two records: each record's state, whether both check out,
/// and what that means, in words.
pub async fn check(
    resolver: &Resolver,
    claim: &Claim,
    ipv4: Ipv4Addr,
    ipv6: Option<Ipv6Addr>,
) -> (Vec<Checked>, bool, String) {
    let domain = claim.host.as_str();
    let txt = resolver.txt(&txt_name(domain)).await;
    let addresses = resolver.addresses(domain).await;
    let mut said = Vec::new();
    let ownership = match &txt {
        Ok(found) => ownership_state(found, &claim.token),
        Err(_) => RecordState::Unknown,
    };
    let (four, six, a, aaaa) = match &addresses {
        Ok((four, six)) => (
            four.iter().map(|ip| ip.to_string()).collect::<Vec<_>>(),
            six.iter().map(|ip| ip.to_string()).collect::<Vec<_>>(),
            address_state(four, Some(&ipv4)),
            address_state(six, ipv6.as_ref()),
        ),
        Err(_) => (
            Vec::new(),
            Vec::new(),
            RecordState::Unknown,
            RecordState::Unknown,
        ),
    };
    match ownership {
        RecordState::Missing => said.push(format!(
            "The TXT record at {} is not there yet.",
            txt_name(domain)
        )),
        RecordState::Wrong => said.push(format!(
            "The TXT record at {} holds something else: set it to the value shown.",
            txt_name(domain)
        )),
        _ => {}
    }
    match a {
        RecordState::Missing => said.push(format!("{domain} does not point anywhere yet.")),
        RecordState::Wrong => said.push(format!(
            "{domain} points at {}, not at this service: set its A record to {ipv4}.",
            four.join(", ")
        )),
        _ => {}
    }
    if aaaa == RecordState::Wrong {
        said.push(match ipv6 {
            Some(ipv6) => format!(
                "{domain} also points at {}: set its AAAA record to {ipv6}.",
                six.join(", ")
            ),
            None => format!(
                "{domain} also has an IPv6 address, {}, that is not this service's: remove that AAAA record.",
                six.join(", ")
            ),
        });
    }
    if let Some(why) = txt.as_ref().err().or(addresses.as_ref().err()) {
        said.push(format!("{why}. Check again in a minute."));
    }
    // An AAAA the domain does not have is fine: it is reached over IPv4.
    let aaaa_fine =
        matches!(aaaa, RecordState::Right) || (ipv6.is_some() && aaaa == RecordState::Missing);
    let both = ownership == RecordState::Right && a == RecordState::Right && aaaa_fine;
    let message = if both {
        format!("Both records check out: {domain} opens your space.")
    } else {
        said.push("DNS can take a few minutes to show a new record.".into());
        said.join(" ")
    };
    let mut checked = vec![
        Checked {
            kind: "TXT".into(),
            state: ownership,
            found: txt.unwrap_or_default(),
        },
        Checked {
            kind: "A".into(),
            state: a,
            found: four,
        },
    ];
    if ipv6.is_some() || aaaa == RecordState::Wrong {
        checked.push(Checked {
            kind: "AAAA".into(),
            state: aaaa,
            found: six,
        });
    }
    (checked, both, message)
}

/// A provider's refusal or failure, with the changes made before it.
fn zone_refused(error: ZoneError, made: &[String]) -> BridgeError {
    let code = match error {
        ZoneError::Refused(_) => "dns_refused",
        ZoneError::Failed(_) => "dns_failed",
    };
    let before = if made.is_empty() {
        String::new()
    } else {
        format!(" Made before it: {}.", made.join(", "))
    };
    BridgeError::new(code, format!("{}{before}", error.message()))
}

/// Set `claim`'s records at `provider` with `credentials` (`base`: the tests' stand-in): the TXT
/// that proves it, when it is not there, and its address records. Address records the domain
/// has of its own are changed only on `replace`; nothing else at the domain is touched. Each
/// change made, in words.
pub async fn set(
    provider: &Provider,
    credentials: &BTreeMap<String, String>,
    base: Option<&str>,
    claim: &Claim,
    (ipv4, ipv6): (Ipv4Addr, Option<Ipv6Addr>),
    replace: bool,
) -> BridgeResult<Vec<String>> {
    let mut made = Vec::new();
    let zone = zone::open(provider, credentials, base)
        .map_err(|error| zone_refused(error, &made))?
        .ok_or_else(|| {
            BridgeError::new(
                "dns_not_supported",
                format!(
                    "The hub cannot set records at {} yet: set them there by hand.",
                    provider.name
                ),
            )
        })?;
    let domain = claim.host.as_str();
    let found = zone
        .find(domain)
        .await
        .map_err(|error| zone_refused(error, &made))?
        .ok_or_else(|| {
            BridgeError::new(
                "dns_no_zone",
                format!(
                    "{} has no zone for {domain} that this connection reaches: add the domain there, or connect a token that reaches it.",
                    provider.name
                ),
            )
        })?;
    let txt = txt_name(domain);
    let proof = zone
        .records(&found, &txt)
        .await
        .map_err(|error| zone_refused(error, &made))?;
    let proved = proof
        .iter()
        .any(|record| record.kind == "TXT" && record.content.trim_matches('"') == claim.token);
    let address = zone
        .records(&found, domain)
        .await
        .map_err(|error| zone_refused(error, &made))?;
    let judged = crate::deployment::dns::plan::judge(&address, ipv4, ipv6);
    let theirs = (judged.steps.iter()).any(|step| step.change.action != DnsAction::Create);
    if theirs && !replace {
        return Err(BridgeError::new(
            "records_in_the_way",
            format!(
                "{} {domain} points somewhere already. Let the hub replace those records, or change them at {} yourself.",
                judged.why.clone().unwrap_or_default(),
                provider.name
            )
            .trim()
            .to_string(),
        ));
    }
    if !proved {
        let record = NewRecord {
            kind: "TXT",
            name: &txt,
            content: &claim.token,
        };
        zone.create(&found, record)
            .await
            .map_err(|error| zone_refused(error, &made))?;
        made.push(format!("create TXT {txt}"));
    }
    for step in &judged.steps {
        let record = NewRecord {
            kind: &step.change.record.kind,
            name: domain,
            content: &step.change.record.content,
        };
        let done = match (step.change.action, step.id.as_deref()) {
            (DnsAction::Create, _) => zone.create(&found, record).await.map(|_| ()),
            (DnsAction::Update, Some(id)) => zone.overwrite(&found, id, record).await.map(|_| ()),
            (DnsAction::Delete, Some(id)) => zone.delete(&found, id).await,
            _ => continue,
        };
        done.map_err(|error| zone_refused(error, &made))?;
        made.push(format!("{} at {domain}", step.change.describe()));
    }
    Ok(made)
}
