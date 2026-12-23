//! Invite codes' wire types (`.ai/engine/patterns/api.md`) and what an invite gives (POA&M 87; the
//! operator, 2026-12-22: "sign-up with invite codes"). Cloud Admin › Sign-ups › Invites makes, lists
//! and revokes them; a sign-up takes one. The types derive `specta::Type` under the crate's
//! `typescript` feature, so the UI's `tenancy` client is generated from them. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::tenancy::access::Basis;

/// Where Cloud Admin shows the invites, where every refusal leads.
pub const INVITES_PATH: &str = "/cloud/signups/invites";
/// The most days an invite stays live.
pub const DAYS_MAX: u32 = 365;
/// The most characters an invite's label has.
pub const LABEL_MAX: usize = 80;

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
}

/// A plan an invite may give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InvitePlan {
    pub id: String,
    pub name: String,
    pub default: bool,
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
}

/// A new invite, its code shown this once, and the sign-up link that carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteMade {
    pub invite: InviteRow,
    pub code: String,
    pub link: String,
}
