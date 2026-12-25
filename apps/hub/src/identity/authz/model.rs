//! Authorization's types and rules (platform-foundations D4, D5): every permission the hub
//! checks, as `domain:action`, with its plain words and its area, and the built-in roles, each a
//! set of them. This is the one list: the built-in roles in Postgres are synced from it at every
//! start, and a custom role may only hold permissions named here. The wire types of the roles
//! and staff screens follow. No IO here.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One thing an account may do, checked in the hub (`Authz::can`) and in Postgres
/// (`devagotchi.authz_can`). On the wire it is its name, `domain:action` ([`Permission::as_str`]),
/// and the UI's `Permission` type is generated from it (ADR 0027 point 2), never typed by hand.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub enum Permission {
    #[serde(rename = "service:read")]
    ServiceRead,
    #[serde(rename = "service:manage")]
    ServiceManage,
    #[serde(rename = "customers:read")]
    CustomersRead,
    #[serde(rename = "customers:manage")]
    CustomersManage,
    #[serde(rename = "invites:manage")]
    InvitesManage,
    #[serde(rename = "plans:manage")]
    PlansManage,
    #[serde(rename = "billing:read")]
    BillingRead,
    #[serde(rename = "billing:manage")]
    BillingManage,
    #[serde(rename = "providers:read")]
    ProvidersRead,
    #[serde(rename = "providers:manage")]
    ProvidersManage,
    #[serde(rename = "staff:read")]
    StaffRead,
    #[serde(rename = "staff:manage")]
    StaffManage,
    #[serde(rename = "roles:manage")]
    RolesManage,
    #[serde(rename = "insights:read")]
    InsightsRead,
    #[serde(rename = "audit:read")]
    AuditRead,
    #[serde(rename = "support:access")]
    SupportAccess,
    /// The seam for support acting as a customer (platform-foundations R5): defined, held by no
    /// built-in role, and not offered to a custom role until R5 builds what it opens.
    #[serde(rename = "support:act-as")]
    SupportActAs,
    #[serde(rename = "settings:manage")]
    SettingsManage,
    /// See the site's posts, guides, videos, changelog and help, drafts included.
    #[serde(rename = "content:read")]
    ContentRead,
    /// Write, publish, schedule, unpublish and delete them (`crate::site::content`).
    #[serde(rename = "content:manage")]
    ContentManage,
    /// See what visitors asked for on the site's Talk to an expert page (`feedback::requests`).
    #[serde(rename = "requests:read")]
    RequestsRead,
    /// Answer those requests and close them.
    #[serde(rename = "requests:answer")]
    RequestsAnswer,
}

/// Where a permission belongs, for a roles screen that groups them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    Service,
    Customers,
    Billing,
    Providers,
    Staff,
    Insights,
    Support,
    /// The site's posts, guides, videos, changelog and help (`crate::site::content`).
    Content,
}

impl Area {
    /// Every area, in the order a roles screen shows them.
    pub const ALL: [Area; 8] = [
        Area::Service,
        Area::Customers,
        Area::Billing,
        Area::Providers,
        Area::Staff,
        Area::Insights,
        Area::Support,
        Area::Content,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Area::Service => "service",
            Area::Customers => "customers",
            Area::Billing => "billing",
            Area::Providers => "providers",
            Area::Staff => "staff",
            Area::Insights => "insights",
            Area::Support => "support",
            Area::Content => "content",
        }
    }

    /// Its name on the roles screen.
    pub fn label(self) -> &'static str {
        match self {
            Area::Service => "The service",
            Area::Customers => "Customers",
            Area::Billing => "Plans and billing",
            Area::Providers => "Providers",
            Area::Staff => "Staff and roles",
            Area::Insights => "Measurements and audit",
            Area::Support => "Support",
            Area::Content => "The site's content",
        }
    }
}

impl Permission {
    /// Every permission, in the order a roles screen lists them.
    pub const ALL: [Permission; 22] = [
        Permission::ServiceRead,
        Permission::ServiceManage,
        Permission::SettingsManage,
        Permission::CustomersRead,
        Permission::CustomersManage,
        Permission::InvitesManage,
        Permission::PlansManage,
        Permission::BillingRead,
        Permission::BillingManage,
        Permission::ProvidersRead,
        Permission::ProvidersManage,
        Permission::StaffRead,
        Permission::StaffManage,
        Permission::RolesManage,
        Permission::InsightsRead,
        Permission::AuditRead,
        Permission::SupportAccess,
        Permission::SupportActAs,
        Permission::RequestsRead,
        Permission::RequestsAnswer,
        Permission::ContentRead,
        Permission::ContentManage,
    ];

    /// Its name, `domain:action`, as Postgres and the API keep it (`[a-z-]` on each side, as
    /// migration 0064 checks).
    pub fn as_str(self) -> &'static str {
        match self {
            Permission::ServiceRead => "service:read",
            Permission::ServiceManage => "service:manage",
            Permission::SettingsManage => "settings:manage",
            Permission::CustomersRead => "customers:read",
            Permission::CustomersManage => "customers:manage",
            Permission::InvitesManage => "invites:manage",
            Permission::PlansManage => "plans:manage",
            Permission::BillingRead => "billing:read",
            Permission::BillingManage => "billing:manage",
            Permission::ProvidersRead => "providers:read",
            Permission::ProvidersManage => "providers:manage",
            Permission::StaffRead => "staff:read",
            Permission::StaffManage => "staff:manage",
            Permission::RolesManage => "roles:manage",
            Permission::InsightsRead => "insights:read",
            Permission::AuditRead => "audit:read",
            Permission::SupportAccess => "support:access",
            Permission::SupportActAs => "support:act-as",
            Permission::ContentRead => "content:read",
            Permission::ContentManage => "content:manage",
            Permission::RequestsRead => "requests:read",
            Permission::RequestsAnswer => "requests:answer",
        }
    }

    /// What it lets a person do, in plain words.
    pub fn label(self) -> &'static str {
        match self {
            Permission::ServiceRead => {
                "See the service's overview: what is set up and how it runs."
            }
            Permission::ServiceManage => {
                "Change how the service runs: who may sign up, its addresses, its updates."
            }
            Permission::SettingsManage => {
                "Change the hub's own settings: sign-in, email, measurements."
            }
            Permission::CustomersRead => "See the customers and their accounts.",
            Permission::CustomersManage => {
                "Add a customer, let one in, move one to a plan, comp one for a while, suspend and resume one, send a welcome again, write notes."
            }
            Permission::InvitesManage => {
                "Make and revoke invite codes, and see who signed up with each."
            }
            Permission::PlansManage => "Change the plans and prices customers choose from.",
            Permission::BillingRead => "See plans, payments, subscriptions and invoices.",
            Permission::BillingManage => {
                "Connect payment providers, refund, change a subscription."
            }
            Permission::ProvidersRead => "See the providers the service runs on.",
            Permission::ProvidersManage => "Connect, check, choose and disconnect providers.",
            Permission::StaffRead => {
                "See who helps run the service, their roles and what each role allows."
            }
            Permission::StaffManage => {
                "Invite staff, give them roles for good or until a day, take roles away."
            }
            Permission::RolesManage => "Make, change and delete the service's own roles.",
            Permission::InsightsRead => "See the service's measurements: visits, sign-ups, usage.",
            Permission::AuditRead => "Read the record of every change.",
            Permission::SupportAccess => "Open a customer's space with their consent, for a time.",
            Permission::SupportActAs => {
                "Act as a customer for a ticket and a reason, for a time, as they see."
            }
            Permission::ContentRead => {
                "See the site's posts, guides, help and videos, drafts included, and each page's words for search engines."
            }
            Permission::ContentManage => {
                "Write, publish, schedule, unpublish and delete the site's posts, guides, help and videos; set each page's search title, description, share picture and indexing, and the search engines' codes."
            }
            Permission::RequestsRead => {
                "See what visitors asked for on the site's Talk to an expert page: their name, email and words."
            }
            Permission::RequestsAnswer => {
                "Answer those requests, by email when the hub sends mail, and close them."
            }
        }
    }

    pub fn area(self) -> Area {
        match self {
            Permission::ServiceRead | Permission::ServiceManage | Permission::SettingsManage => {
                Area::Service
            }
            Permission::CustomersRead | Permission::CustomersManage | Permission::InvitesManage => {
                Area::Customers
            }
            Permission::PlansManage | Permission::BillingRead | Permission::BillingManage => {
                Area::Billing
            }
            Permission::ProvidersRead | Permission::ProvidersManage => Area::Providers,
            Permission::StaffRead | Permission::StaffManage | Permission::RolesManage => {
                Area::Staff
            }
            Permission::InsightsRead | Permission::AuditRead => Area::Insights,
            Permission::SupportAccess
            | Permission::SupportActAs
            | Permission::RequestsRead
            | Permission::RequestsAnswer => Area::Support,
            Permission::ContentRead | Permission::ContentManage => Area::Content,
        }
    }

    /// Whether a custom role may hold it now: everything but what R5 has yet to build
    /// (`support:act-as`, which would otherwise wake in a role made before it means anything).
    pub fn offered(self) -> bool {
        self != Permission::SupportActAs
    }

    pub fn parse(text: &str) -> Option<Permission> {
        Permission::ALL
            .into_iter()
            .find(|permission| permission.as_str() == text)
    }

    /// Whether it only reads.
    pub fn reads(self) -> bool {
        self.as_str().ends_with(":read")
    }
}

/// A role every hub has, its permissions decided here.
#[derive(Debug, Clone, Copy)]
pub struct BuiltinRole {
    /// `[a-z0-9-]`: its id in `authz_roles`.
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub permissions: fn() -> BTreeSet<Permission>,
}

impl BuiltinRole {
    pub fn holds(&self, permission: Permission) -> bool {
        (self.permissions)().contains(&permission)
    }
}

/// Every permission a role may be given today: Admin's set.
fn every_offered() -> BTreeSet<Permission> {
    Permission::ALL
        .into_iter()
        .filter(|permission| permission.offered())
        .collect()
}

fn billing() -> BTreeSet<Permission> {
    use Permission::*;
    [
        ServiceRead,
        CustomersRead,
        PlansManage,
        BillingRead,
        BillingManage,
        InsightsRead,
    ]
    .into()
}

/// Support helps customers, and the site's visitors who ask for help (`requests:*`).
fn support() -> BTreeSet<Permission> {
    use Permission::*;
    [
        ServiceRead,
        CustomersRead,
        StaffRead,
        AuditRead,
        SupportAccess,
        RequestsRead,
        RequestsAnswer,
    ]
    .into()
}

/// Operations runs the service, who may sign up included (`service:manage`): it sees the customers
/// (`customers:read`) so it opens Cloud Admin › Sign-ups, the one screen that sets that rule, and
/// lets nobody in (`customers:manage` stays Admin's).
fn operations() -> BTreeSet<Permission> {
    use Permission::*;
    [
        ServiceRead,
        ServiceManage,
        CustomersRead,
        ProvidersRead,
        ProvidersManage,
        SettingsManage,
        InsightsRead,
        AuditRead,
    ]
    .into()
}

fn read_only() -> BTreeSet<Permission> {
    Permission::ALL
        .into_iter()
        .filter(|permission| permission.reads())
        .collect()
}

/// The hub's built-in staff roles (D5). The owner is not one: it holds every permission
/// without a grant.
pub const BUILTIN: [BuiltinRole; 5] = [
    BuiltinRole {
        id: "admin",
        name: "Admin",
        description: "Runs the service: every permission a role can hold.",
        permissions: every_offered,
    },
    BuiltinRole {
        id: "billing",
        name: "Billing",
        description: "Plans, prices, payments and the customers they concern.",
        permissions: billing,
    },
    BuiltinRole {
        id: "support",
        name: "Support",
        description: "Helps customers and the site's visitors: sees their accounts, opens a space only with their consent, answers what visitors ask for.",
        permissions: support,
    },
    BuiltinRole {
        id: "operations",
        name: "Operations",
        description: "Keeps the service running: its providers, settings, measurements and who may sign up.",
        permissions: operations,
    },
    BuiltinRole {
        id: "read-only",
        name: "Read-only",
        description: "Sees everything staff can see and changes nothing.",
        permissions: read_only,
    },
];

pub fn builtin(id: &str) -> Option<&'static BuiltinRole> {
    BUILTIN.iter().find(|role| role.id == id)
}

/// One role a staff member holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct GrantView {
    pub role: String,
    pub role_name: String,
    /// Who gave it: an account's name, or `server` for the server's link.
    pub granted_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub granted_at: u64,
    /// When it ends (seconds), if it does.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub expires_at: Option<u64>,
    /// It ran out: it allows nothing now, and is kept until it is given again or taken away.
    pub expired: bool,
}

/// One person on the staff: every role they hold or held until it ran out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StaffPerson {
    pub account: String,
    /// Its name, or its id when it gave none.
    pub name: String,
    /// Whether this is the person reading.
    pub you: bool,
    pub grants: Vec<GrantView>,
}

/// A role that can be given, for the grant form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RoleChoice {
    pub id: String,
    pub name: String,
    /// Whether the reader may give it: they hold every permission it does.
    pub yours: bool,
}

/// `GET /api/v1/authz/staff`: everyone who holds a role, and the roles that can be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StaffAnswer {
    pub people: Vec<StaffPerson>,
    pub roles: Vec<RoleChoice>,
    /// Whether the reader gives and takes roles (`staff:manage`).
    pub can_change: bool,
}

/// `POST /api/v1/authz/grant`: give `role` to `account`, for good or until `until` (seconds).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct GrantIn {
    pub account: String,
    pub role: String,
    #[serde(default)]
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub until: Option<u64>,
}

/// `POST /api/v1/authz/revoke`: take `role` from `account`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RevokeIn {
    pub account: String,
    pub role: String,
}
