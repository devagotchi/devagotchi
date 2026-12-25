//! Adding a customer's decisions above the accounts (POA&M 325): the invite a customer staff add
//! is, and the welcome it says to them. Pure: the handlers (`http.rs`) hand it what they read, and
//! the provisioning itself is `identity::accounts::welcome`'s.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{CustomerMake, WELCOME_DAYS};
use crate::commercial::tenancy::invites::model::{InviteMake, InviteMessage, LABEL_MAX};
use crate::commercial::tenancy::invites::service::{filled, message};
use crate::commercial::tenancy::invites::store::Stored;
use crate::site::Site;

/// The invite a customer staff add is, held to the welcome link's days ([`WELCOME_DAYS`]): to their
/// one address, used once, labelled with their name for Sign-ups › Invites, and giving what the
/// form chose. Its other rules are the invite's and the account's (`Accounts::provision`).
pub(crate) fn invite_of(make: &CustomerMake) -> BridgeResult<InviteMake> {
    if !WELCOME_DAYS.contains(&make.days) {
        return Err(BridgeError::new(
            "invalid_invite",
            format!("a welcome link works for {WELCOME_DAYS:?} days"),
        ));
    }
    let name = format!("{} {}", make.first_name.trim(), make.last_name.trim());
    Ok(InviteMake {
        label: name.trim().chars().take(LABEL_MAX).collect(),
        uses: Some(1),
        days: u32::from(make.days),
        plan: make.plan.clone(),
        grant: make.grant.clone(),
        email: Some(make.email.clone()),
        note: make.note.clone(),
        offers: make.offers.clone(),
        address: make.address.clone(),
    })
}

/// The welcome `invite` says to the customer it was made for, in `site`'s words (`site.json`
/// `early_access.invite`, its `welcome_*` lines): what they receive (the friendly `address` their
/// space got among it, whole), the team's note and their offers as an invite says them, then
/// `link` to choose their password within `days`.
pub(crate) fn welcome(
    site: &Site,
    invite: &Stored,
    link: &str,
    days: u16,
    address: Option<&str>,
) -> InviteMessage {
    let copy = &site.info.early_access.invite;
    let says = message(site, invite, link, u32::from(days), address);
    let mut body = vec![filled(site, &copy.welcome_opening, &[])];
    if !says.note.is_empty() {
        body.push(says.note.clone());
    }
    for (title, lines) in [
        (&copy.receives, &says.receives),
        (&copy.offers, &says.offers),
    ] {
        if !lines.is_empty() {
            let lines: Vec<String> = lines.iter().map(|line| format!("- {line}")).collect();
            body.push(format!("{title}\n{}", lines.join("\n")));
        }
    }
    let accept = filled(site, &copy.welcome_accept, &[("days", days.to_string())]);
    body.push(format!("{accept}\n{link}"));
    body.push(filled(site, &copy.signature, &[]));
    InviteMessage {
        subject: filled(site, &copy.welcome_subject, &[]),
        body: body.join("\n\n") + "\n",
        ..says
    }
}
