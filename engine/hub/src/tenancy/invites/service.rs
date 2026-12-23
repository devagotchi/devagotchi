//! The one owner of invites' decisions: what an invite may be, its code, and how Cloud Admin lists
//! it. Its rows are `store.rs`'s; its endpoints `http.rs`'s; a sign-up spends one through
//! `identity::accounts::signup`.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{
    DAYS_MAX, InviteMade, InviteMake, InvitePlan, InviteRow, InviteState, LABEL_MAX,
};
use super::store::{self, Stored};
use crate::identity::accounts::Accounts;
use crate::identity::accounts::claim::{crockford, crockford_normalized};
use crate::machines::now_secs;
use crate::site::Site;
use crate::tenancy::access::{Basis, model as access_model};

/// A code's random bytes: 80 bits, sixteen characters in four groups.
const CODE_BYTES: usize = 10;
const CODE_CHARS: usize = 16;
/// The path of the sign-up page a code's link opens, the code in its fragment.
pub const SIGN_UP_PATH: &str = "/signup";

/// A code as it is kept: the SHA-256 of its normal form; `None` when it cannot be a code.
pub fn kept(code: &str) -> Option<String> {
    crockford_normalized(code, CODE_CHARS).map(|code| crate::identity::accounts::hash(&code))
}

fn invalid(why: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_invite", why)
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
    })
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
    let mut invite = checked(&site, make, by, now)?;
    let code = crockford(&crate::machines::random::<CODE_BYTES>());
    let plain = crockford_normalized(&code, CODE_CHARS)
        .ok_or_else(|| BridgeError::new("invite_code", "the new code did not read back"))?;
    invite.id = new_id(crate::machines::random::<10>());
    invite.hint = plain[CODE_CHARS - 4..].to_string();
    store::insert(
        accounts.store(),
        &invite,
        &crate::identity::accounts::hash(&plain),
    )
    .await?;
    let link = format!("{}{SIGN_UP_PATH}#invite={code}", base.trim_end_matches('/'));
    Ok(InviteMade {
        invite: row(&site, &invite, Vec::new(), &invite.created_by, now),
        code,
        link,
    })
}

/// `invite` as Cloud Admin lists it, made by `by_name`.
pub fn row(
    site: &Site,
    invite: &Stored,
    used_by: Vec<super::model::InviteUse>,
    by_name: &str,
    now: u64,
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
        used_by,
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
