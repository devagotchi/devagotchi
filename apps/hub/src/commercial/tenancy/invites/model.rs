//! Invite codes' wire types (`.ai/engine/patterns/api.md`) and what an invite gives (POA&M 87; the
//! operator, 2026-12-22: "sign-up with invite codes"). Cloud Admin › Sign-ups › Invites makes, lists
//! and revokes them; a sign-up takes one. An invite may be sent to one person (POA&M 316): their
//! address, the team's note, what they receive and the offers it carries. The types derive
//! `specta::Type` under the crate's `typescript` feature, so the UI's `tenancy` client is generated
//! from them; and the refusals an invite is answered with. No IO here.

use devagotchi_contracts::BridgeError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::commercial::tenancy::access::Basis;
use crate::site::Site;

/// Where Cloud Admin shows the invites, where every refusal leads.
pub const INVITES_PATH: &str = "/cloud/signups/invites";
/// The most days an invite stays live.
pub const DAYS_MAX: u32 = 365;
/// The most characters an invite's label has.
pub const LABEL_MAX: usize = 80;
/// The most characters of the team's note on an invite.
pub const NOTE_MAX: usize = 2000;
/// The most offers one invite carries, and the most months a repeating one lasts.
pub const OFFERS_MAX: usize = 3;
pub const MONTHS_MAX: u8 = 120;

/// What a live invite gives the person who signs up with it, as a new tenant's access takes it:
/// in at once, on its plan (`None`: the site's default), held standard or comped for a cohort
/// until a day (an early-adopter grant).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invited {
    pub id: String,
    pub plan: Option<String>,
    pub basis: Basis,
    pub cohort: String,
    pub ends_at: Option<u64>,
    /// The one address it was sent to, which alone may take it; `None`: a code for anyone.
    pub email: Option<String>,
    pub offers: Vec<InviteOffer>,
    /// The friendly address it proposes for the space it makes, a label on the hub's names
    /// (POA&M 322); `None`: the space's random address alone.
    pub address: Option<String>,
}

/// How long an offer applies, as a payment provider's coupon says it (Stripe's `duration`): the
/// first payment only, a number of months, or for as long as the account pays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum OfferDuration {
    Once,
    Repeating,
    Forever,
}

/// An offer as staff give it on an invite: a percentage off, for how long (POA&M 316).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct OfferIn {
    /// 1 to 100.
    pub percent_off: u8,
    pub duration: OfferDuration,
    /// For a `repeating` offer only: 1 to [`MONTHS_MAX`] months.
    #[serde(default)]
    pub months: Option<u8>,
}

/// An offer an invite carries, and once accepted its tenant, as terms (POA&M 316): a coupon's, as
/// a payment provider takes them directly (Stripe's `percent_off`, `duration` and
/// `duration_in_months`, `months` here), and its label in the site's words, a coupon's `name`
/// ("50% off for your first 3 months", "20% off for life"). This core keeps them; billing applies
/// them (the commercial edition, ADR 0007, reads a tenant's with `extensions::HubHandle::offers`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteOffer {
    pub percent_off: u8,
    pub duration: OfferDuration,
    pub months: Option<u8>,
    pub label: String,
}

/// The offers a tenant took with the invite it accepted: what billing reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TenantOffers {
    /// The invite they came with.
    pub invite: String,
    pub offers: Vec<InviteOffer>,
}

/// An early-adopter grant an invite gives: its plan held free for a cohort, until a day if it
/// ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct EarlyGrant {
    /// Lowercase letters, digits and dashes: who it is for (`early-adopters`).
    pub cohort: String,
    /// When the grant ends, `YYYY-MM-DD`; empty: it does not.
    #[serde(default)]
    pub ends: String,
}

/// `POST /api/v1/tenancy/invites`: a new invite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InviteMake {
    /// Who or what it is for, for the list: at most 80 characters.
    #[serde(default)]
    pub label: String,
    /// How many people may sign up with it: 1 for a single-use code; `None` for as many as come
    /// until it expires.
    pub uses: Option<u32>,
    /// How many days it stays live: 1 to 365.
    pub days: u32,
    /// The plan it puts its holder on; `None`: the site's default plan.
    pub plan: Option<String>,
    /// An early-adopter grant on that plan; `None`: the plan held as any other.
    pub grant: Option<EarlyGrant>,
    /// The one person it is for: emailed to them when the hub sends mail, else its link shown to
    /// hand over; only that address may take it, once. `None`: a code for anyone who has it.
    #[serde(default)]
    pub email: Option<String>,
    /// The team's note in it, as the person reads it; `None`: the site's (`site.json`
    /// `early_access.invite.note`); empty: none.
    #[serde(default)]
    pub note: Option<String>,
    /// The offers it carries, at most [`OFFERS_MAX`]: their labels are the engine's.
    #[serde(default)]
    pub offers: Vec<OfferIn>,
    /// The friendly address for the space it makes (POA&M 322): a label on the hub's names
    /// (`grace-hopper` of `grace-hopper.hub.example.com`), for an invite used once, on a plan that
    /// includes one, free now. `None` or empty: a random address, as every space has.
    #[serde(default)]
    pub address: Option<String>,
}

/// What an invite says to its person, made by the engine from the invite, its plan and grant and
/// the site's words: never typed by hand. `body` is the whole message, as emailed or copied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteMessage {
    pub to: Option<String>,
    pub subject: String,
    /// What they receive: the plan, its features and its grant, one line each.
    pub receives: Vec<String>,
    pub note: String,
    /// The offers, one line each.
    pub offers: Vec<String>,
    pub body: String,
}

/// `POST /api/v1/tenancy/invites/revoke`: the invite to end now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InviteRevoke {
    pub id: String,
}

/// Where an invite stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum InviteState {
    Live,
    UsedUp,
    Expired,
    Revoked,
}

/// One use of an invite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteUse {
    pub username: String,
    pub tenant: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub used_at: u64,
    /// What accepting it made, read back from the database: `None` when its space is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<InviteAccepted>,
}

/// What an accepted invite left, as kept: the account, its space, its plan and grant, its offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteAccepted {
    pub account: String,
    /// When its space was made (seconds); an invite accepted into an older account names its
    /// space's own beginning.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub space_made_at: u64,
    /// Whether that space is the hub's home tenant: the owner's own.
    pub home: bool,
    pub admitted: bool,
    pub plan: Option<String>,
    pub plan_name: String,
    pub basis: String,
    pub cohort: String,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub ends_at: Option<u64>,
    pub offers: Vec<InviteOffer>,
    /// The addresses its space answers at, oldest first (POA&M 322): its random one, and the
    /// friendly one when accepting gave it.
    #[serde(default)]
    pub addresses: Vec<String>,
}

/// One invite as Cloud Admin lists it. The code itself is never shown again after it is made:
/// `hint` is its last four characters, to tell codes apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteRow {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub state: InviteState,
    pub uses: u32,
    /// `None`: as many as come until it expires.
    pub uses_max: Option<u32>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub expires_at: u64,
    /// The plan it gives, by id and name; `None`: the site's default.
    pub plan: Option<String>,
    pub plan_name: Option<String>,
    /// `standard`, or `comped` for an early-adopter grant.
    pub basis: String,
    pub cohort: String,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub grant_ends_at: Option<u64>,
    pub created_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub created_at: u64,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub revoked_at: Option<u64>,
    /// Who signed up with it, newest first.
    pub used_by: Vec<InviteUse>,
    /// The one person it is for, the team's note and its offers (POA&M 316).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<InviteOffer>>,
    /// How it went out: `email`, or `link` (shown to staff to hand over); `None`: a code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub sent_at: Option<u64>,
    /// When its link was first opened, as its page checked it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub opened_at: Option<u64>,
    /// The friendly address it proposes for its space, whole (POA&M 322).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

/// A plan an invite may give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InvitePlan {
    pub id: String,
    pub name: String,
    pub default: bool,
    /// Whether a space on it may hold a friendly address (POA&M 322; ADR 0027's `address.kinds`
    /// holding `username`); else it has a random address only.
    #[serde(default)]
    pub address: bool,
}

/// `GET /api/v1/tenancy/invites`: every invite, newest first, the plans one may give, the sign-up
/// rule now, and whether the person changes them here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InvitesAnswer {
    pub can_change: bool,
    /// `open`, `early_access` or `closed`.
    pub sign_up: String,
    pub invites: Vec<InviteRow>,
    pub plans: Vec<InvitePlan>,
    /// The team's note a new invite starts with: the site's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the hub sends mail now, so an invite to a person is emailed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail: Option<bool>,
    /// The name a friendly address goes on (`hub.example.com`, POA&M 322); `None`: this hub
    /// gives spaces no addresses of their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_suffix: Option<String>,
}

/// A new invite, its code shown this once, and the sign-up link that carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteMade {
    pub invite: InviteRow,
    pub code: String,
    pub link: String,
    /// What it says to its person, its link in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<InviteMessage>,
    /// Why the email to its person was not sent, when the hub tried and the mail server refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_error: Option<String>,
}

/// What an invite says, in the site's words (`site.json` `early_access.invite`), these built in
/// unless the site says them; and the welcome of a customer staff added, which is an invite taken
/// on their behalf. `{product}`, `{plan}`, `{price}`, `{cohort}`, `{day}`, `{percent}`,
/// `{months}`, `{days}` and `{address}` are filled in. An offer's words are its label.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct InviteCopy {
    pub subject: String,
    pub opening: String,
    /// The team's note a new invite starts with, which staff edit per invite.
    pub note: String,
    pub receives: String,
    pub plan: String,
    pub grant: String,
    pub grant_ends: String,
    /// The friendly address their space gets (POA&M 322), among what they receive.
    pub address: String,
    pub offers: String,
    pub once: String,
    pub repeating: String,
    pub repeating_one: String,
    pub forever: String,
    pub accept: String,
    pub signature: String,
    /// The welcome of a customer staff added (POA&M 325): its subject, its first line, and the
    /// line before its link, which sets their password.
    pub welcome_subject: String,
    pub welcome_opening: String,
    pub welcome_accept: String,
}

impl Default for InviteCopy {
    fn default() -> Self {
        let s = |text: &str| text.to_string();
        Self {
            subject: s("You are invited to {product}"),
            opening: s("You are invited to {product}."),
            note: s(
                "If you choose to accept this early access, you will receive full access during early release and testing.",
            ),
            receives: s("What you receive:"),
            plan: s("The {plan} plan ({price})"),
            grant: s("Free for {cohort}"),
            grant_ends: s("Free for {cohort} until {day}"),
            address: s("Your own address: {address}"),
            offers: s("Your offers:"),
            once: s("{percent}% off your first payment"),
            repeating: s("{percent}% off for your first {months} months"),
            repeating_one: s("{percent}% off your first month"),
            forever: s("{percent}% off for life"),
            accept: s("Accept it within {days} days with this link; it works once:"),
            signature: s("The {product} team"),
            welcome_subject: s("Your {product} account is ready"),
            welcome_opening: s("Your {product} account is ready."),
            welcome_accept: s(
                "Choose your password within {days} days with this link; it works once:",
            ),
        }
    }
}

/// Refused when an invite asked for cannot be one, and why.
pub(crate) fn invalid(why: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_invite", why)
}

/// Refused when a code taken is not a live invite.
pub(crate) fn invite_invalid() -> BridgeError {
    BridgeError::new(
        "invite_invalid",
        "that invite is not one this service made, or it was used up, expired or revoked",
    )
}

/// Refused when an invite names an address the account taking it does not sign in with.
pub(crate) fn for_another() -> BridgeError {
    BridgeError::new(
        "invite_for_another",
        "This invite was sent to another address: sign in with the account it was sent to, or ask \
for one to yours.",
    )
}

/// The name of plan `id` in `site` (`None`, or a plan it no longer lists: its default plan's).
pub fn name_of_plan(site: &Site, id: Option<&str>) -> String {
    let (plan, _) = site.plan_for(id);
    plan.map_or_else(String::new, |plan| {
        crate::site::Ctx::new(site).plain(&plan.name)
    })
}
