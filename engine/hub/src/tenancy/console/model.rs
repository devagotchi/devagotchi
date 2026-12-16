//! The operator console's wire types (`.ai/patterns/api.md`, increment 377): what the console
//! shows the hub's staff, and the changes an operator makes there. They derive `specta::Type`
//! under the crate's `typescript` feature, so the UI's `tenancy` client is generated from them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `GET /api/v1/tenancy/console`: everything the operator console shows, for the hub's staff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConsoleAnswer {
    /// Whether the person changes things here (an operator) or only sees them (staff).
    pub can_change: bool,
    /// Whether a stranger who signs up is let in at once, or waits: `open` or `early_access`.
    pub sign_up: String,
    /// Every customer: those waiting first, then those let in.
    pub customers: Vec<CustomerRow>,
    /// Every account that holds a staff role.
    pub staff: Vec<StaffRow>,
    /// The site's plans, to put a customer on.
    pub plans: Vec<PlanChoice>,
}

/// One customer (a tenant) as the console lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CustomerRow {
    pub tenant: String,
    /// Waiting to be let in (early access), or in.
    pub waiting: bool,
    /// When it joined the waiting list, or was let in (seconds).
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub since: Option<u64>,
    /// The plan it is on (`None`: the site's default), and how it holds it.
    pub plan: Option<String>,
    pub basis: String,
    pub cohort: String,
    /// The saved grant note for the operator editing it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// When a comped plan ends (seconds), if it does.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub ends_at: Option<u64>,
    /// Whether it is secured (a password, a passkey or a linked sign-in).
    pub secured: bool,
    /// Its linked sign-ins: provider, and the address when it is verified.
    pub sign_ins: Vec<String>,
    /// The AI app whose connect made it, when one did.
    pub made_by: Option<String>,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub last_active: Option<u64>,
    /// AI apps and terminals connected now.
    pub clients: u32,
    /// Its addresses on this hub, oldest first.
    pub hosts: Vec<String>,
}

/// One account holding a staff role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StaffRow {
    pub account: String,
    /// Its name, or its id when it gave none.
    pub name: String,
    /// `operator` or `staff`.
    pub role: String,
    /// Who gave it: an account's name, or `server` for the server's link.
    pub granted_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub granted_at: u64,
    /// Whether this row is the person reading.
    pub you: bool,
}

/// A plan a customer can be put on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PlanChoice {
    pub id: String,
    pub name: String,
    /// The plan a new customer gets.
    pub default: bool,
}

/// `POST /api/v1/tenancy/admit`: let these waiting customers in, on this plan if supplied.
/// Omitting the plan preserves the tenant's current assignment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct AdmitIn {
    pub tenants: Vec<String>,
    #[serde(default)]
    pub plan: Option<String>,
}

/// `POST /api/v1/tenancy/sign-up`: who gets in, `open` (at once) or `early_access` (when an
/// operator lets them in). Kept in Postgres (`hub_settings`, `tenancy.sign_up`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct SignUpSet {
    pub mode: String,
}

/// `POST /api/v1/tenancy/plan`: put a customer on a plan, held as `basis` says: `standard`,
/// `comped` (for a cohort, until a day `YYYY-MM-DD` if it ends, and why) or `paid`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct PlanSet {
    pub tenant: String,
    pub plan: String,
    #[serde(default)]
    pub basis: Option<String>,
    #[serde(default)]
    pub cohort: String,
    #[serde(default)]
    pub ends: String,
    #[serde(default)]
    pub note: String,
}

/// `POST /api/v1/tenancy/role-link`: a one-time link that gives `role` (`operator` or `staff`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RoleLinkIn {
    pub role: String,
}

/// The link, shown once, and how long it works.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RoleLinkMade {
    pub link: String,
    pub role: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub minutes: u64,
}

/// `POST /api/v1/tenancy/role-remove`: take `role` from `account`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RoleRemoveIn {
    pub account: String,
    pub role: String,
}
