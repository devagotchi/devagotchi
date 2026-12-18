//! Authorization's types and rules (platform-foundations D4, D5): every permission the hub
//! checks, as `domain:action`, and the built-in roles, each a set of them. This is the one list:
//! the built-in roles in Postgres are synced from it at every start, and a custom role may only
//! hold permissions named here. No IO here.

use std::collections::BTreeSet;

/// One thing an account may do, checked in the hub (`Authz::can`) and in Postgres
/// (`devagotchi.authz_can`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Permission {
    /// See Cloud Admin's overview: what is set up and how the service runs.
    ServiceRead,
    /// Change how the service runs: who may sign up, its domain, its hub settings.
    ServiceManage,
    /// See the customers and their accounts.
    CustomersRead,
    /// Let a customer in, move one to a plan, end an account.
    CustomersManage,
    /// Change the plans and prices customers choose from.
    PlansManage,
    /// See payments, subscriptions and invoices.
    BillingRead,
    /// Connect payment providers, refund, change a subscription.
    BillingManage,
    /// See the providers the service runs on.
    ProvidersRead,
    /// Connect, check, choose and disconnect providers.
    ProvidersManage,
    /// See who helps run the service and their roles.
    StaffRead,
    /// Invite staff, give and take roles.
    StaffManage,
    /// Make and change custom roles.
    RolesManage,
    /// See the service's measurements.
    InsightsRead,
    /// Read the audit chain.
    AuditRead,
    /// Open a customer's space with their consent, for a time (commercial-launch 3.4).
    SupportAccess,
    /// Change the hub's settings (`/admin`).
    SettingsManage,
}

impl Permission {
    /// Every permission, in the order a roles screen lists them.
    pub const ALL: [Permission; 16] = [
        Permission::ServiceRead,
        Permission::ServiceManage,
        Permission::CustomersRead,
        Permission::CustomersManage,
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
        Permission::SettingsManage,
    ];

    /// Its name, `domain:action`, as Postgres and the API keep it.
    pub fn as_str(self) -> &'static str {
        match self {
            Permission::ServiceRead => "service:read",
            Permission::ServiceManage => "service:manage",
            Permission::CustomersRead => "customers:read",
            Permission::CustomersManage => "customers:manage",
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
            Permission::SettingsManage => "settings:manage",
        }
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

fn every() -> BTreeSet<Permission> {
    Permission::ALL.into_iter().collect()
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

fn support() -> BTreeSet<Permission> {
    use Permission::*;
    [
        ServiceRead,
        CustomersRead,
        StaffRead,
        AuditRead,
        SupportAccess,
    ]
    .into()
}

fn operations() -> BTreeSet<Permission> {
    use Permission::*;
    [
        ServiceRead,
        ServiceManage,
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
        description: "Runs the service: every permission.",
        permissions: every,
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
        description: "Helps customers: sees their accounts, opens a space only with their consent.",
        permissions: support,
    },
    BuiltinRole {
        id: "operations",
        name: "Operations",
        description: "Keeps the service running: its providers, settings and measurements.",
        permissions: operations,
    },
    BuiltinRole {
        id: "read-only",
        name: "Read-only",
        description: "Sees everything staff can see and changes nothing.",
        permissions: read_only,
    },
];
