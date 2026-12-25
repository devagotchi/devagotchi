//! The operator's usage, as the typed API carries it (`.ai/engine/patterns/api.md`, increment 362):
//! what every tenant used over a range of days, by plan, basis and cohort, by tenant and by
//! tool. The hosted hub's operator reads it on `/operator/usage` (`tenancy/web/usage.rs`) and
//! through `tenancy_usage_get` (`http.rs`); an edition reads it through `HubHandle::usage`.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature, so the UI's client is
//! generated from them (`devtool/api-codegen`, the `tenancy` domain).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The usage page's address (`/operator/usage`, `tenancy/web/usage.rs`).
pub const USAGE_PATH: &str = "/operator/usage";
/// The ranges usage is shown over, in days, and the one shown when none is asked for.
pub const USAGE_DAYS: [u32; 3] = [7, 30, 90];
pub const DEFAULT_USAGE_DAYS: u32 = 30;

/// `GET /api/v1/tenancy/usage`: the days to sum over.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct UsageQuery {
    /// Days back from today, one of the answer's `ranges`; 30 when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,
}

/// What some MCP calls came to: counts, bytes, estimated tokens and time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UsageTotals {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub calls: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub errors: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub argument_bytes: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub answer_bytes: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub tokens: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub duration_ms: u64,
}

/// The tenants on one plan, held one way, in one cohort, and what they used together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UsageGroup {
    /// The plan id; empty for tenants with no plan on file.
    pub plan: String,
    /// `standard`, `comped` or `paid` (`tenancy::access::Basis`).
    pub basis: String,
    pub cohort: String,
    /// Tenants let in on it, whether they used anything or not.
    pub tenants: u32,
    pub totals: UsageTotals,
}

/// One tenant, its plan and how it holds it, and what it used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TenantUsage {
    pub tenant: String,
    pub plan: String,
    pub basis: String,
    pub cohort: String,
    /// When a comped plan ends, `YYYY-MM-DD`; and whether it has, the tenant now on the
    /// default plan.
    pub ends: Option<String>,
    pub ended: bool,
    pub totals: UsageTotals,
    /// Its most called tools, at most three, the most first.
    pub top_tools: Vec<String>,
    /// The last day it called anything in the range, `YYYY-MM-DD`.
    pub last_day: Option<String>,
}

/// One tool: its calls across every tenant, and how many tenants used it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ToolUsage {
    pub tool: String,
    pub tenants: u32,
    pub totals: UsageTotals,
}

/// `GET /api/v1/tenancy/usage`: what every tenant used over the range, by plan, basis and cohort,
/// by tenant and by tool. For the hosted hub's operator only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UsageAnswer {
    /// The days summed, and the ranges offered.
    pub days: u32,
    pub ranges: Vec<u32>,
    /// The range's first day, `YYYY-MM-DD`.
    pub since: String,
    /// Whether this hub counts usage at all (a hosted hub with analytics on).
    pub metered: bool,
    pub total: UsageTotals,
    /// By plan, basis and cohort; the most calls first.
    pub groups: Vec<UsageGroup>,
    /// Every tenant let in, the most calls first.
    pub tenants: Vec<TenantUsage>,
    /// Every tool called, the most calls first.
    pub tools: Vec<ToolUsage>,
}

// The operator console's and the address page's wire types, so the `tenancy` client carries
// them too.
pub use crate::commercial::tenancy::address::model::{
    AddressAnswer, AddressChanged, DomainAdd, DomainNamed, DomainSet, UsernameTake,
};
pub use crate::commercial::tenancy::console::customer::model::{
    CustomerAddress, CustomerAnswer, CustomerApp, CustomerEvent, CustomerMachine, CustomerQuery,
    CustomerResume, CustomerSuspend, LimitUse,
};
pub use crate::commercial::tenancy::console::customer::notes::model::{
    NoteAdd, NoteDelete, NotesAnswer, StaffNote,
};
pub use crate::commercial::tenancy::console::model::{
    AdmitIn, ConsoleAnswer, CustomerRow, PlanChoice, PlanSet, RoleLinkIn, RoleLinkMade, SignUpSet,
};
pub use crate::commercial::tenancy::console::provision::model::{
    CustomerForm, CustomerMade, CustomerMake, WelcomeSend, WelcomeSent,
};
pub use crate::commercial::tenancy::invites::address::model::{
    AddressState, InviteAddress, InviteAddressIn, SpaceAddress,
};
pub use crate::commercial::tenancy::invites::model::{
    EarlyGrant, InviteAccepted, InviteMade, InviteMake, InviteMessage, InviteOffer, InvitePlan,
    InviteRevoke, InviteRow, InviteState, InviteUse, InvitesAnswer, OfferDuration, OfferIn,
    TenantOffers,
};
pub use crate::commercial::tenancy::plans::model::{PlanRow, PlansAnswer, PlansSet};
pub use crate::commercial::tenancy::service::model::{ServiceAnswer, SignInOffered};
