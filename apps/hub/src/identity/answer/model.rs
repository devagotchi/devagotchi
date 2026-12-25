//! The one answer's wire types (`.ai/engine/patterns/api.md`). No IO here.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `GET /api/v1/identity/session`: the one answer the UI renders from (ADR 0027 point 2). Who
/// the browser is signed in as (or that it is not), and for them, on this hub and on the name the
/// request came on: what they may do (`permissions`, from `crate::identity::authz`), what is on for them
/// (`flags`, each flag the UI is given, through `Flags::get`) and what their plan includes
/// (`entitlements`). The root layout reads it once (`apps/web/src/routes/+layout.svelte`) and again
/// when the account's stream says `access.changed`; every shell and page reads it from there. The
/// engine checks each permission, flag and entitlement again on every call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SessionAnswer {
    pub signed_in: bool,
    /// Signed in as the hub's built-in account (ADR 0020): the shell says so, and offers the
    /// master account while the hub has none.
    pub builtin: bool,
    /// The account still lacks something every account says (a username, an email, a first and
    /// last name, an age attestation): the shell sends it to `/welcome` first.
    pub needs_profile: bool,
    /// The name they gave, if any.
    pub name: Option<String>,
    /// On a hosted hub's staff: the operator console is theirs to see.
    pub staff: bool,
    /// An operator: they change what the console shows.
    pub operator: bool,
    /// The hub's owner or an operator: the hub's settings are theirs.
    pub settings: bool,
    /// Every permission they hold now (`crate::identity::authz`): the owner every one, staff their roles',
    /// a customer none. Which of Cloud Admin's pages the menu shows them.
    pub permissions: Vec<crate::identity::authz::model::Permission>,
    /// The value of every flag the UI is given (`Flag::ui`), by key, evaluated for this caller's
    /// context (signed out included): whether the page or control it hides is shown.
    pub flags: BTreeMap<String, crate::ops::flags::model::Value>,
    /// What the caller's plan or edition includes, by entitlement key. Empty until the
    /// entitlements domain gives them (ADR 0027's 0027-e); a page shows each by its offer.
    pub entitlements: BTreeMap<String, EntitlementOffer>,
}

/// What the caller's plan or edition includes of one entitlement (ADR 0027 point 1): as the
/// address page's offers say it, `not_offered` (not shown), `paid` (shown with the plans),
/// `open` or `full`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EntitlementOffer {
    pub state: crate::commercial::tenancy::address::model::OfferState,
    /// The most it gives, for a count.
    pub limit: Option<u32>,
    /// Where the plans are, when the plan does not include it or all of it is used.
    pub plans: Option<String>,
}
