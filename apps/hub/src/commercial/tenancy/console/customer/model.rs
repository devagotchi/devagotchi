//! A customer's page's wire types (`.ai/engine/patterns/api.md`, POA&M 51 and 77): what Cloud
//! Admin › Customers › A customer shows staff about one customer, and the suspension staff set on
//! their space. They derive `specta::Type` under the crate's `typescript` feature, so the UI's
//! `tenancy` client is generated from them. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::notes::model::StaffNote;
use crate::commercial::tenancy::console::model::{CustomerRow, PlanChoice};
use crate::commercial::tenancy::invites::model::InviteRow;

/// Where Cloud Admin shows one customer (`?tenant=` names them), where every refusal leads.
pub const CUSTOMER_PATH: &str = "/cloud/customers/customer";
/// How many of a space's latest events the page shows, the newest first.
pub const EVENTS_SHOWN: u32 = 50;
/// How many steps of a space's plan history the page shows, the newest first.
pub const HISTORY_SHOWN: u32 = 100;
/// The most characters the reason for a suspension may have.
pub const REASON_MAX: usize = 200;
/// The events of a space's chain that are its plan's history: waiting, let in, put on a plan.
pub const PLAN_EVENTS: [&str; 3] = ["tenant.waiting", "tenant.admitted", "tenant.plan"];

/// `GET /api/v1/tenancy/customers/{tenant}`: the customer whose space this is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct CustomerQuery {
    pub tenant: String,
}

/// One customer, as their page shows them to the hub's staff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerAnswer {
    /// Whether the viewer changes things here (`customers:manage`) or only sees them.
    pub can_change: bool,
    /// The customer as Customers › Accounts lists them: who they are, their plan and how it is
    /// held, how they sign in, when they were last active, their addresses, and whether their
    /// space is suspended (`suspended_at`).
    pub customer: CustomerRow,
    /// Their account; `None` for a space with no account in it.
    pub account: Option<String>,
    /// When their space was made (seconds).
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub joined_at: u64,
    /// Whether they chose a password, and how many passkeys they hold.
    pub password: bool,
    pub passkeys: u32,
    /// Staff added them directly (a welcome link was made for them, POA&M 325).
    pub added_directly: bool,
    /// When their unused welcome link stops working; `None` once it is used, or none is live.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub welcome_until: Option<u64>,
    /// Their space's addresses, oldest first, each with its kind.
    pub addresses: Vec<CustomerAddress>,
    /// The site's plans, to put them on.
    pub plans: Vec<PlanChoice>,
    /// How their plan came to be: each wait, admission and change, the newest first.
    pub history: Vec<CustomerEvent>,
    /// What they hold against each of their plan's limits (`site::LIMIT_KEYS`).
    pub limits: Vec<LimitUse>,
    pub machines: Vec<CustomerMachine>,
    /// The AI apps connected to their account now, the latest used first.
    pub apps: Vec<CustomerApp>,
    /// The invite they came in by, as Sign-ups › Invites lists it (its note and offers).
    pub invite: Option<InviteRow>,
    /// The staff's notes about them, the newest first: only staff see these.
    pub notes: Vec<StaffNote>,
    /// What happened in their space, the newest first: its last [`EVENTS_SHOWN`] events.
    pub events: Vec<CustomerEvent>,
    /// Whether this hub sends mail, so a welcome sent again is emailed rather than handed over.
    pub mail: bool,
    /// The days a welcome link may live, and the one offered first.
    pub welcome_days: Vec<u16>,
    pub welcome_days_default: u16,
}

/// One address of a space: the host, and `random`, `username` or `custom` (its own domain).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerAddress {
    pub host: String,
    pub kind: String,
}

/// One step on a space's chain: when, who (an account, or `hub` for the service itself) and,
/// for an account, its name; what happened and its detail, as the chain keeps them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerEvent {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: u64,
    pub actor: String,
    pub by: Option<String>,
    pub event: String,
    pub detail: String,
}

/// One limit of their plan: how many they hold, and at most how many (`most`); `unlimited` when
/// the plan sets none, and neither when the plan leaves it to the hub's defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct LimitUse {
    pub key: String,
    pub used: u32,
    pub most: Option<u32>,
    pub unlimited: bool,
}

/// One of their machines: the name they gave it, the system its link said (while it is
/// connected), whether it is online, when its link last went away since the hub started, when it
/// joined, and the build it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerMachine {
    pub name: String,
    pub system: Option<String>,
    pub online: bool,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub last_seen: Option<u64>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub joined_at: u64,
    pub build: Option<String>,
}

/// One AI app connected to their account: its name, when it last refreshed its tokens, and when
/// the session its person chose ends (`None`: only when it goes unused).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerApp {
    pub name: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub active_at: u64,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub ends_at: Option<u64>,
}

/// `POST /api/v1/tenancy/suspend`: suspend this space, and why (kept on the chain, at most
/// [`REASON_MAX`] characters).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct CustomerSuspend {
    pub tenant: String,
    #[serde(default)]
    pub reason: String,
}

/// `POST /api/v1/tenancy/resume`: let this suspended space run again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct CustomerResume {
    pub tenant: String,
}
