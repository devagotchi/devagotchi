//! The one owner of invites' decisions: what an invite may be, its code, and how Cloud Admin lists
//! it. Its rows are `store.rs`'s; its endpoints `http.rs`'s; a sign-up spends one through
//! `identity::accounts::signup`.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::address::model::SpaceAddress;
use super::model::{
    DAYS_MAX, InviteMade, InviteMake, InviteOffer, InvitePlan, InviteRow, InviteState, LABEL_MAX,
    MONTHS_MAX, NOTE_MAX, OFFERS_MAX, OfferDuration, OfferIn, TenantOffers, for_another, invalid,
    invite_invalid, name_of_plan,
};
use super::store::{self, Stored};
use crate::commercial::tenancy::access::{Basis, model as access_model};
use crate::engine::store::transaction;
use crate::engine::system::now_secs;
use crate::identity::accounts::Accounts;
use crate::identity::accounts::claim::{crockford, crockford_normalized};
use crate::site::Site;

/// A code's random bytes: 80 bits, sixteen characters in four groups.
const CODE_BYTES: usize = 10;
const CODE_CHARS: usize = 16;
/// The path of the sign-up page a code's link opens, the code in its fragment.
pub const SIGN_UP_PATH: &str = "/signup";

/// A code as it is kept: the SHA-256 of its normal form; `None` when it cannot be a code.
pub fn kept(code: &str) -> Option<String> {
    crockford_normalized(code, CODE_CHARS).map(|code| crate::identity::accounts::hash(&code))
}

/// `make` held to what an invite may be, against `site`'s plans: its stored form, before an id
/// and a code are given.
pub(super) fn checked(site: &Site, make: &InviteMake, by: &str, now: u64) -> BridgeResult<Stored> {
    let label = make.label.trim().to_string();
    if label.chars().count() > LABEL_MAX || label.chars().any(char::is_control) {
        return Err(invalid(format!(
            "a label is at most {LABEL_MAX} characters on one line"
        )));
    }
    if make.uses == Some(0) {
        return Err(invalid("an invite is used at least once"));
    }
    let email = match make
        .email
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        None => None,
        Some(typed) => Some(
            crate::identity::accounts::email::normalize_email(typed)
                .ok_or_else(|| invalid(format!("{typed:?} is not an email address")))?,
        ),
    };
    if email.is_some() && make.uses != Some(1) {
        return Err(invalid("an invite to one person is used once"));
    }
    let note = match &make.note {
        None => site.info.early_access.invite.note.clone(),
        Some(note) => note.trim().to_string(),
    };
    if note.chars().count() > NOTE_MAX {
        return Err(invalid(format!("a note is at most {NOTE_MAX} characters")));
    }
    let offers = checked_offers(site, &make.offers)?;
    if !(1..=DAYS_MAX).contains(&make.days) {
        return Err(invalid(format!(
            "an invite stays live 1 to {DAYS_MAX} days"
        )));
    }
    let plan = match make.plan.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(id) => match site.info.plans.iter().find(|plan| plan.id == id) {
            Some(plan) => Some(plan.id.clone()),
            None => {
                return Err(BridgeError::new(
                    "unknown_plan",
                    format!("this service has no plan {id:?}"),
                ));
            }
        },
    };
    let (basis, cohort, grant_ends_at) = match &make.grant {
        None => (Basis::Standard, String::new(), None),
        Some(grant) => {
            let cohort = grant.cohort.trim().to_string();
            if cohort.is_empty() || !access_model::cohort_ok(&cohort) {
                return Err(invalid(
                    "an early-adopter grant names its cohort: lowercase letters, digits and dashes",
                ));
            }
            let ends = match grant.ends.trim() {
                "" => None,
                day => Some(
                    access_model::day_start(day)
                        .ok_or_else(|| invalid(format!("{day:?} is not a day (YYYY-MM-DD)")))?,
                ),
            };
            if ends.is_some_and(|ends| ends <= now) {
                return Err(invalid("an early-adopter grant ends after today"));
            }
            (Basis::Comped, cohort, ends)
        }
    };
    Ok(Stored {
        id: String::new(),
        hint: String::new(),
        label,
        uses_max: make.uses,
        uses: 0,
        expires_at: now + u64::from(make.days) * 24 * 3600,
        plan,
        basis,
        cohort,
        grant_ends_at,
        created_by: by.to_string(),
        created_at: now,
        revoked_at: None,
        email,
        note,
        offers,
        sent_via: None,
        sent_at: None,
        opened_at: None,
        // Held to the hub's names and the plan by `Accounts::invite_address_checked`, async.
        address: None,
    })
}

/// An invite's offers held to what they may be, each labelled in `site`'s words: at most
/// [`OFFERS_MAX`], each 1 to 100 percent off, a repeating one for 1 to [`MONTHS_MAX`] months and
/// no other one for a number of months.
fn checked_offers(site: &Site, offers: &[OfferIn]) -> BridgeResult<Vec<InviteOffer>> {
    if offers.len() > OFFERS_MAX {
        return Err(invalid(format!(
            "an invite carries at most {OFFERS_MAX} offers"
        )));
    }
    let copy = &site.info.early_access.invite;
    offers
        .iter()
        .map(|offer| {
            if !(1..=100).contains(&offer.percent_off) {
                return Err(invalid("an offer is 1 to 100 percent off"));
            }
            let percent = ("percent", offer.percent_off.to_string());
            let (months, words) = match (offer.duration, offer.months) {
                (OfferDuration::Repeating, Some(months)) if (1..=MONTHS_MAX).contains(&months) => {
                    let words = if months == 1 {
                        &copy.repeating_one
                    } else {
                        &copy.repeating
                    };
                    (Some(months), words)
                }
                (OfferDuration::Repeating, _) => {
                    return Err(invalid(format!(
                        "a repeating offer lasts 1 to {MONTHS_MAX} months"
                    )));
                }
                (OfferDuration::Once, None) => (None, &copy.once),
                (OfferDuration::Forever, None) => (None, &copy.forever),
                (OfferDuration::Once | OfferDuration::Forever, Some(_)) => {
                    return Err(invalid("only a repeating offer lasts a number of months"));
                }
            };
            let fill = [percent, ("months", months.unwrap_or(0).to_string())];
            Ok(InviteOffer {
                percent_off: offer.percent_off,
                duration: offer.duration,
                months,
                label: filled(site, words, &fill),
            })
        })
        .collect()
}

/// An invite's id: `inv_` and 16 lowercase base32 characters.
fn new_id(random: [u8; 10]) -> String {
    let plain = crate::identity::accounts::new_account_id({
        let mut wide = [0u8; 16];
        wide[..10].copy_from_slice(&random);
        wide
    });
    format!("inv_{}", &plain["acct_".len().."acct_".len() + 16])
}

/// The invite `make` asks for, by `by` at `now`, held to every rule, with its id and code, nothing
/// written: its stored form, its code and the code as kept (a customer staff add too, POA&M 325).
pub(crate) async fn drawn(
    accounts: &Accounts,
    make: &InviteMake,
    by: &str,
    now: u64,
) -> BridgeResult<(Stored, String, String)> {
    let mut invite = checked(&accounts.site(), make, by, now)?;
    invite.address = accounts.invite_address_checked(make).await?;
    let code = crockford(&crate::engine::system::random::<CODE_BYTES>());
    let plain = crockford_normalized(&code, CODE_CHARS)
        .ok_or_else(|| BridgeError::new("invite_code", "the new code did not read back"))?;
    invite.id = new_id(crate::engine::system::random::<10>());
    invite.hint = plain[CODE_CHARS - 4..].to_string();
    Ok((invite, code, crate::identity::accounts::hash(&plain)))
}

/// Make the invite `make` asks for, by `by`: kept, recorded, and its code with the sign-up link
/// (on `base`, the address the person's request came on) handed back this once.
pub async fn make(
    accounts: &Accounts,
    make: &InviteMake,
    by: &str,
    base: &str,
) -> BridgeResult<InviteMade> {
    let now = now_secs();
    let site = accounts.site();
    let (invite, code, hash) = drawn(accounts, make, by, now).await?;
    store::insert(accounts.store(), &invite, &hash).await?;
    let link = format!("{}{SIGN_UP_PATH}#invite={code}", base.trim_end_matches('/'));
    let address = (invite.address.as_deref()).and_then(|label| accounts.invite_address_url(label));
    let says = invite.email.is_some() || !invite.note.is_empty() || !invite.offers.is_empty();
    let message = (says || address.is_some())
        .then(|| message(&site, &invite, &link, make.days, address.as_deref()));
    Ok(InviteMade {
        invite: row(&site, &invite, Vec::new(), &invite.created_by, now, address),
        code,
        link,
        message,
        email_error: None,
    })
}

/// What invite `make` would say, by `by`, before it is made: its link stands in as words, its
/// friendly address held to the same rules as when it is made.
pub async fn preview(
    accounts: &Accounts,
    make: &InviteMake,
    by: &str,
) -> BridgeResult<super::model::InviteMessage> {
    let (invite, _, _) = drawn(accounts, make, by, now_secs()).await?;
    let address = (invite.address.as_deref()).and_then(|label| accounts.invite_address_url(label));
    let (site, link) = (accounts.site(), "(the invite's link)");
    Ok(message(&site, &invite, link, make.days, address.as_deref()))
}

/// `invite` as Cloud Admin lists it, made by `by_name`, its friendly address whole (`address`).
pub fn row(
    site: &Site,
    invite: &Stored,
    used_by: Vec<super::model::InviteUse>,
    by_name: &str,
    now: u64,
    address: Option<String>,
) -> InviteRow {
    let plan_name = invite.plan.as_ref().and_then(|id| {
        site.info
            .plans
            .iter()
            .find(|plan| &plan.id == id)
            .map(|plan| crate::site::Ctx::new(site).plain(&plan.name))
    });
    InviteRow {
        id: invite.id.clone(),
        label: invite.label.clone(),
        hint: invite.hint.clone(),
        state: invite.state(now),
        uses: invite.uses,
        uses_max: invite.uses_max,
        expires_at: invite.expires_at,
        plan: invite.plan.clone(),
        plan_name,
        basis: invite.basis.as_str().to_string(),
        cohort: invite.cohort.clone(),
        grant_ends_at: invite.grant_ends_at,
        created_by: by_name.to_string(),
        created_at: invite.created_at,
        revoked_at: invite.revoked_at,
        used_by: used_by
            .into_iter()
            .map(|mut used| {
                if let Some(made) = &mut used.made {
                    made.plan_name = name_of_plan(site, made.plan.as_deref());
                }
                used
            })
            .collect(),
        email: invite.email.clone(),
        note: Some(invite.note.clone()),
        offers: Some(invite.offers.clone()),
        sent_via: invite.sent_via.clone(),
        sent_at: invite.sent_at,
        opened_at: invite.opened_at,
        address,
    }
}

/// The plans an invite may give, from `site`.
pub fn plans(site: &Site) -> Vec<InvitePlan> {
    site.info
        .plans
        .iter()
        .map(|plan| InvitePlan {
            id: plan.id.clone(),
            name: crate::site::Ctx::new(site).plain(&plan.name),
            default: plan.default,
            address: super::address::service::plan_includes(site, Some(&plan.id)),
        })
        .collect()
}

/// What a typed or linked code is now, for the sign-up page before anything is sent: the invite
/// when it is live, `None` otherwise (a code that is not one, or one used up, expired or
/// revoked, reads the same).
pub async fn live(accounts: &Accounts, code: &str) -> BridgeResult<Option<Stored>> {
    let Some(hash) = kept(code) else {
        return Ok(None);
    };
    let now = now_secs();
    Ok(store::find(accounts.store(), &hash)
        .await?
        .filter(|invite| invite.state(now) == InviteState::Live))
}

/// `text` with each `{name}` of `fill` in place, the product's name for `{product}`.
pub(crate) fn filled(site: &Site, text: &str, fill: &[(&str, String)]) -> String {
    let mut out = text.replace("{product}", site.name());
    for (name, value) in fill {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// What `invite` says to its person, in `site`'s words (`site.json` `early_access.invite`): what
/// they receive (its plan, the plan's features, its grant and the friendly `address` their space
/// gets, whole), the team's note, its offers, and `link` to accept it within `days`. The whole
/// message is `body`, as it is emailed or copied.
pub fn message(
    site: &Site,
    invite: &Stored,
    link: &str,
    days: u32,
    address: Option<&str>,
) -> super::model::InviteMessage {
    let copy = &site.info.early_access.invite;
    let (plan, _) = site.plan_for(invite.plan.as_deref());
    let ctx = crate::site::Ctx::new(site);
    let mut receives = Vec::new();
    if let Some(plan) = plan {
        let fill = [
            ("plan", ctx.plain(&plan.name)),
            ("price", ctx.plain(&plan.price)),
        ];
        receives.push(filled(site, &copy.plan, &fill));
        receives.extend(plan.features.iter().map(|feature| ctx.plain(feature)));
    }
    if invite.basis == Basis::Comped {
        let cohort = ("cohort", invite.cohort.clone());
        receives.push(match invite.grant_ends_at {
            Some(ends) => {
                let day = ("day", access_model::date_of(ends));
                filled(site, &copy.grant_ends, &[cohort, day])
            }
            None => filled(site, &copy.grant, &[cohort]),
        });
    }
    if let Some(address) = address {
        receives.push(filled(site, &copy.address, &[("address", address.into())]));
    }
    let offers: Vec<String> = invite
        .offers
        .iter()
        .map(|offer| offer.label.clone())
        .collect();
    let mut body = vec![filled(site, &copy.opening, &[])];
    if !invite.note.is_empty() {
        body.push(invite.note.clone());
    }
    if !receives.is_empty() {
        let lines: Vec<String> = receives.iter().map(|line| format!("- {line}")).collect();
        body.push(format!("{}\n{}", copy.receives, lines.join("\n")));
    }
    if !offers.is_empty() {
        let lines: Vec<String> = offers.iter().map(|line| format!("- {line}")).collect();
        body.push(format!("{}\n{}", copy.offers, lines.join("\n")));
    }
    let accept = filled(site, &copy.accept, &[("days", days.to_string())]);
    body.push(format!("{accept}\n{link}"));
    body.push(filled(site, &copy.signature, &[]));
    super::model::InviteMessage {
        to: invite.email.clone(),
        subject: filled(site, &copy.subject, &[]),
        receives,
        note: invite.note.clone(),
        offers,
        body: body.join("\n\n") + "\n",
    }
}

impl Accounts {
    /// The offers `tenant` took with an invite, and that invite's id: `None` when it took none.
    pub async fn offers_of(&self, tenant: &str) -> BridgeResult<Option<TenantOffers>> {
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            Ok(crate::commercial::tenancy::access::store::offers_in(connection, tenant).await?)
        })
    }

    /// Take invite `code` into `account`, an account this hub has (POA&M 316: the owner inviting
    /// their own address, or a customer invited by the address they sign in with), in one
    /// transaction: its one use spent, its plan, grant and offers on the account's own space (the
    /// owner's is the home tenant), the friendly address it proposes given where the space may
    /// hold it (POA&M 322), its use noted on the invite and on both chains. Its space, and what
    /// became of that address. `invite_invalid` for a code that is not live, `invite_for_another`
    /// when it names an address this account does not sign in with or the account is the built-in
    /// one.
    pub async fn accept_invite(
        &self,
        account: &str,
        code: &str,
    ) -> BridgeResult<(String, Option<SpaceAddress>)> {
        let hash = kept(code).ok_or_else(invite_invalid)?;
        let now = now_secs();
        let invite = store::find(&self.store, &hash)
            .await?
            .filter(|invite| invite.state(now) == InviteState::Live)
            .ok_or_else(invite_invalid)?;
        if self.is_builtin(account).await? {
            return Err(for_another());
        }
        if let Some(email) = &invite.email {
            let reached = self.reset_target(email).await?;
            if reached.is_none_or(|target| target.account != account) {
                return Err(for_another());
            }
        }
        let holder = self
            .get(account)
            .await?
            .ok_or_else(|| BridgeError::new("no_account", "this account is gone"))?;
        let username = self
            .profile(account)
            .await?
            .and_then(|profile| profile.username)
            .unwrap_or_else(|| holder.name.clone());
        let site = self.site();
        let default_plan = site.default_plan().map(|plan| plan.id.clone());
        let tenant = holder.tenant.clone();
        let address = transaction!(&self.store, |connection| {
            let invited = store::redeem_in(connection, &hash, now).await?;
            self.store.scope(connection, &tenant).await?;
            let access = crate::commercial::tenancy::access::store::take_in(
                connection,
                &tenant,
                &invited,
                default_plan.as_deref(),
                now,
            )
            .await?;
            if !access {
                return Err(
                    BridgeError::new("unknown_tenant", "this account's space is gone").into(),
                );
            }
            crate::commercial::tenancy::access::store::keep_offers_in(
                connection, &tenant, &invited,
            )
            .await?;
            let address = self
                .invited_address_in(connection, &tenant, &invited, now)
                .await?;
            crate::identity::accounts::tenants::record_in(
                connection,
                &tenant,
                account,
                "tenant.invite_taken",
                &invited.id,
                now,
            )
            .await?;
            crate::engine::events::service::access_changed_in(
                &self.store,
                connection,
                account,
                crate::engine::events::service::AccessWhy::Plan,
                now,
            )
            .await?;
            store::note_use_in(
                &self.store,
                connection,
                &invited.id,
                account,
                &tenant,
                &username,
                now,
            )
            .await?;
            Ok(address)
        })?;
        Ok((tenant, address))
    }
}
