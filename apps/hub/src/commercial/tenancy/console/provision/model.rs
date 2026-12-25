//! Adding a customer's wire types (`.ai/engine/patterns/api.md`, POA&M 325): what Cloud Admin ›
//! Customers › Add a customer offers, what staff send, and what adding them made. They derive
//! `specta::Type` under the crate's `typescript` feature, so the UI's `tenancy` client is generated
//! from them. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::commercial::tenancy::invites::address::model::SpaceAddress;
use crate::commercial::tenancy::invites::model::{EarlyGrant, InviteMessage, InvitePlan, OfferIn};
use crate::identity::profile::fields::model::FieldAsks;

/// Where Cloud Admin adds a customer, where every refusal leads.
pub const ADD_PATH: &str = "/cloud/customers/add";
/// The days a welcome link may live, as Cloud Admin offers them, and the one it starts with.
pub const WELCOME_DAYS: [u16; 3] = [1, 7, 30];
pub const WELCOME_DAYS_DEFAULT: u16 = 7;

/// `GET /api/v1/tenancy/customers`: what Customers › Add a customer offers: the plans a customer
/// may be put on, the team's note to start with (the site's), whether the hub sends mail (so the
/// welcome is emailed), the name a friendly address goes on, and the days a welcome link may live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerForm {
    pub plans: Vec<InvitePlan>,
    pub note: String,
    pub mail: bool,
    /// `None`: this hub gives spaces no addresses of their own.
    pub address_suffix: Option<String>,
    pub days: Vec<u16>,
    pub days_default: u16,
    /// What a customer is asked (identity's sign-up fields, POA&M 325): on the default plan, and on
    /// each plan, so the form asks only that.
    pub fields: FieldAsks,
    pub plan_fields: Vec<PlanFields>,
}

/// What a customer on one plan is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PlanFields {
    pub plan: String,
    pub fields: FieldAsks,
}

/// `POST /api/v1/tenancy/customers`: a customer staff add directly: their email and their names
/// as the plan's customers are asked them (left out or empty when not asked or optional; the rest
/// they give themselves), and what an invite to them would give: the plan (`None`: the site's
/// default), an early-adopter grant, the team's note (`None`: the site's; empty: none), up to three
/// offers and the friendly address for their space; and how many days their welcome link lives
/// ([`WELCOME_DAYS`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct CustomerMake {
    pub email: String,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub grant: Option<EarlyGrant>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub offers: Vec<OfferIn>,
    #[serde(default)]
    pub address: Option<String>,
    pub days: u16,
}

/// `POST /api/v1/tenancy/welcome`: a fresh welcome link for a customer staff added who has not
/// chosen a password yet, by their space, live this many days ([`WELCOME_DAYS`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct WelcomeSend {
    pub tenant: String,
    pub days: u16,
}

/// A welcome sent again: their fresh link (shown this once; the old one no longer works) and when
/// it ends, whether it was emailed to them (else staff hand it over, with the message) and, when
/// the mail server refused, why; and what the welcome says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct WelcomeSent {
    pub tenant: String,
    pub email: String,
    pub link: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub expires_at: u64,
    pub mailed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_error: Option<String>,
    pub message: InviteMessage,
}

/// A customer just added: their account and space, the invite made and taken for them (as
/// Sign-ups › Invites lists it), their welcome link (shown this once) and when it ends, whether it
/// was emailed to them (else staff hand it over, with the message) and, when the mail server
/// refused, why; what the welcome says; and what became of their friendly address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerMade {
    pub account: String,
    pub tenant: String,
    pub name: String,
    pub email: String,
    pub invite: String,
    pub link: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub expires_at: u64,
    pub mailed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_error: Option<String>,
    pub message: InviteMessage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<SpaceAddress>,
}
