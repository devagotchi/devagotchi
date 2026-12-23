//! The access matrix (platform-foundations R3, R4): who may call each of the hub's typed
//! endpoints, declared here as data for a person to review. It is the decision; `proof.rs` holds
//! the running hub to it, over HTTP for every built-in role, the owner, a customer and a
//! signed-out caller, and in Postgres (`devagotchi.authz_can`), and writes it out as
//! `docs/roles-and-permissions.md`. An endpoint missing here fails the proof, so none ships
//! without a decision; a row whose endpoint is gone fails it too.
//!
//! - `Anyone`: answered signed out too (the public catalog and knowledge, "who is this browser",
//!   the connect screen on a hub that takes strangers).
//! - `Account`: any signed-in account, on its own things: a customer, and staff and the owner as
//!   the customers they also are. Signed out, it is refused.
//! - `Staff(p)`: the owner, and staff whose roles hold `p`. A customer finds nothing there (the
//!   same `not_found` as an unknown path); staff without `p` are told which permission it needs.
//! - `Key`: an app's server code with an API key that names the connection; a browser's session
//!   is never a credential there, whoever it belongs to.
//!
//! Beside who may, each row says the gates after the permission (ADR 0027 point 1): the feature
//! flag it is behind and the entitlement it needs, as its endpoint declares them
//! (`Endpoint::flag`, `Endpoint::entitlement`). The proof holds the declarations to the rows, and
//! calls every flagged endpoint with its flag off too: whoever the permission lets in is answered
//! the flag's refusal (`not_available`, `turned_off`), everyone else the permission's.

use crate::authz::model::{Area, BUILTIN, BuiltinRole, Permission};
use crate::flags::model::{Context, Kind};
use devagotchi_contracts::Edition;

/// Who may call an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Who {
    Anyone,
    Account,
    Staff(Permission),
    Key,
}

use Permission::*;
use Who::{Account, Anyone, Key, Staff};

/// One endpoint's decision: who may call it, and the gates after that.
pub(super) struct Row {
    pub endpoint: &'static str,
    pub who: Who,
    /// The feature flag it is behind.
    pub flag: Option<&'static str>,
    /// The entitlement it needs (none yet: the `entitlements` domain is 0027-e).
    pub entitlement: Option<&'static str>,
}

const fn row(endpoint: &'static str, who: Who) -> Row {
    Row {
        endpoint,
        who,
        flag: None,
        entitlement: None,
    }
}

impl Row {
    /// The same decision, behind the flag `key`.
    const fn flag(self, key: &'static str) -> Row {
        Row {
            flag: Some(key),
            ..self
        }
    }
}

const PUSH: &str = crate::notify::model::PUSH.key;
const DASHBOARDS: &str = crate::ops::analytics::model::DASHBOARDS.key;
const OWN_DOMAINS: &str = crate::tenancy::address::model::OWN_DOMAINS.key;

/// Every typed endpoint (`crate::api::endpoints()`), by domain, and who may call it.
pub(super) const TABLE: &[Row] = &[
    // The AI clients' catalog: public.
    row("connectors_list", Anyone),
    // Identity: who the browser is, and each person's own account.
    // The connect screen: on a hub that takes strangers it shows the app to someone signed out,
    // and Connect makes their account.
    row("identity_consent_get", Anyone),
    row("identity_session_get", Anyone),
    row("identity_move_guest_preview", Account),
    row("identity_move_guest_confirm", Account),
    row("identity_profile_get", Account),
    row("identity_username_check", Account),
    row("identity_profile_set", Account),
    row("identity_security_get", Account),
    row("identity_session_end", Account),
    row("identity_sessions_end_others", Account),
    row("identity_password_change", Account),
    // The first accounts (ADR 0020): the claim page and the sign-up page answer someone signed
    // out; the master account is made by the built-in account's session alone (any other account
    // is refused `not_builtin` past the gate); the offer to make the same login elsewhere is each
    // person's own.
    row("identity_claim_get", Anyone),
    row("identity_claim", Anyone),
    row("identity_master_make", Account),
    row("identity_sign_up_get", Anyone),
    row("identity_invite_check", Anyone),
    row("identity_sign_up", Anyone),
    row("identity_propagation_get", Account),
    row("identity_propagation_set", Account),
    // Password reset by email: asked and spent signed out, the answer the same for anyone.
    row("identity_password_reset_get", Anyone),
    row("identity_password_reset_ask", Anyone),
    row("identity_password_reset", Anyone),
    // The built-in account's sign-ins, for whoever sees the service's overview.
    row("identity_builtin_get", Staff(ServiceRead)),
    row("identity_apps_list", Account),
    row("identity_app_scopes_set", Account),
    row("identity_app_end", Account),
    // Ops: a person's own tokens and calls; the service's measurements are staff's.
    row("ops_tokens_get", Account),
    row("ops_tool_lists_get", Account),
    row("ops_call_get", Account),
    // Activity's dashboards: unfinished on the hosted service (POA&M 110).
    row("ops_insights_get", Staff(InsightsRead)).flag(DASHBOARDS),
    // What the self-managed installs report, added up: the service's own figures (POA&M 62).
    row("ops_installs_get", Staff(ServiceRead)),
    // A new random install id for the daily report: who runs the hub's settings.
    row("ops_telemetry_install_reset", Staff(SettingsManage)),
    row("ops_dev_stats_get", Account),
    row("ops_dev_stats_set", Account),
    row("ops_diagnostics_export", Account),
    // A customer's own machines, connections, notifications, boards, questions and words.
    row("machines_add", Account),
    row("machines_ready_get", Account),
    row("machines_list", Account),
    row("machines_waiting_get", Account),
    row("machines_approve", Account),
    row("connections_list", Account),
    row("connections_add", Account),
    row("connections_remove", Account),
    row("connections_call", Key),
    // Phone notifications: unfinished on the hosted service (POA&M 14).
    row("notify_push_get", Account).flag(PUSH),
    row("notify_push_subscribe", Account).flag(PUSH),
    row("notify_push_unsubscribe", Account).flag(PUSH),
    row("notify_push_test", Account).flag(PUSH),
    row("agenticff_boards_list", Account),
    row("agenticff_board_get", Account),
    row("agenticff_ticket_get", Account),
    row("agenticff_ticket_note", Account),
    row("agenticff_ticket_change", Account),
    row("agenticff_approvals_list", Account),
    row("agenticff_approval_decide", Account),
    row("agenticff_standing_revoke", Account),
    // The site's own knowledge: public, as the site is.
    row("knowledge_list", Anyone),
    row("input_get", Account),
    row("input_submit", Account),
    row("asks_list", Account),
    row("feedback_get", Account),
    row("events_list", Account),
    // A customer's own address and domains; a domain of their own is unfinished on the hosted
    // service (C15).
    row("tenancy_address_get", Account),
    row("tenancy_username_take", Account),
    row("tenancy_domain_add", Account).flag(OWN_DOMAINS),
    row("tenancy_domain_check", Account).flag(OWN_DOMAINS),
    row("tenancy_domain_set", Account).flag(OWN_DOMAINS),
    row("tenancy_domain_remove", Account).flag(OWN_DOMAINS),
    // Cloud Admin: the service, by permission.
    row("providers_list", Staff(ProvidersRead)),
    row("providers_connect", Staff(ProvidersManage)),
    row("providers_check", Staff(ProvidersManage)),
    row("providers_use", Staff(ProvidersManage)),
    row("providers_disconnect", Staff(ProvidersManage)),
    row("settings_list", Staff(ServiceRead)),
    row("settings_save", Staff(SettingsManage)),
    row("updates_get", Staff(ServiceRead)),
    row("updates_set", Staff(ServiceManage)),
    row("updates_act", Staff(ServiceManage)),
    row("dns_get", Staff(ServiceRead)),
    row("dns_fix", Staff(ServiceManage)),
    // The service's own names (ADR 0011): Settings › Domains.
    row("hosts_list", Staff(ServiceRead)),
    row("hosts_add", Staff(ServiceManage)),
    row("hosts_check", Staff(ServiceManage)),
    row("hosts_remove", Staff(ServiceManage)),
    row("tenancy_usage_get", Staff(InsightsRead)),
    row("tenancy_console_get", Staff(CustomersRead)),
    row("tenancy_admit", Staff(CustomersManage)),
    row("tenancy_plan_set", Staff(CustomersManage)),
    row("tenancy_sign_up_set", Staff(ServiceManage)),
    // Invite codes: seen with the customers, made and revoked by `invites:manage`.
    row("tenancy_invites_list", Staff(CustomersRead)),
    row("tenancy_invite_make", Staff(InvitesManage)),
    row("tenancy_invite_revoke", Staff(InvitesManage)),
    row("tenancy_plans_get", Staff(BillingRead)),
    row("tenancy_plans_set", Staff(PlansManage)),
    row("tenancy_service_get", Staff(ServiceRead)),
    row("tenancy_role_link_make", Staff(StaffManage)),
    // Cloud Admin › Customers › Staff and Roles.
    row("authz_roles_get", Staff(StaffRead)),
    row("authz_role_make", Staff(RolesManage)),
    row("authz_role_edit", Staff(RolesManage)),
    row("authz_role_delete", Staff(RolesManage)),
    row("authz_staff_get", Staff(StaffRead)),
    row("authz_grant", Staff(StaffManage)),
    row("authz_revoke", Staff(StaffManage)),
    // Cloud Admin › Content: the site's posts, guides, help and videos.
    row("content_list", Staff(ContentRead)),
    row("content_save", Staff(ContentManage)),
    row("content_publish", Staff(ContentManage)),
    row("content_unpublish", Staff(ContentManage)),
    row("content_delete", Staff(ContentManage)),
    row("content_restore", Staff(ContentManage)),
    row("content_preview", Staff(ContentRead)),
    row("content_video_props", Staff(ContentRead)),
    // The hub's feature flags: read as its settings are, changed as they are saved.
    row("flags_list", Staff(ServiceRead)),
    row("flags_set", Staff(SettingsManage)),
];

/// One caller the proof calls every endpoint as.
#[derive(Debug, Clone, Copy)]
pub(super) enum Caller {
    SignedOut,
    Customer,
    Role(&'static BuiltinRole),
    Owner,
}

impl Caller {
    /// Signed out, a customer, each built-in role, the owner: the matrix's columns.
    pub fn all() -> Vec<Caller> {
        let mut callers = vec![Caller::SignedOut, Caller::Customer];
        callers.extend(BUILTIN.iter().map(Caller::Role));
        callers.push(Caller::Owner);
        callers
    }

    pub fn label(self) -> &'static str {
        match self {
            Caller::SignedOut => "Signed out",
            Caller::Customer => "Customer",
            Caller::Role(role) => role.name,
            Caller::Owner => "Owner",
        }
    }

    /// Whether it holds `permission`: the owner every one, a role its own, nobody else any.
    pub fn holds(self, permission: Permission) -> bool {
        match self {
            Caller::SignedOut | Caller::Customer => false,
            Caller::Role(role) => role.holds(permission),
            Caller::Owner => true,
        }
    }

    /// Whether the matrix lets it call an endpoint `who` may call.
    pub fn may(self, who: Who) -> bool {
        match who {
            Anyone => true,
            Account => !matches!(self, Caller::SignedOut),
            Staff(permission) => self.holds(permission),
            Key => false,
        }
    }
}

fn mark(yes: bool) -> &'static str {
    if yes { "yes" } else { "no" }
}

/// The matrix as Markdown: roles by permission, then every endpoint by caller.
pub(super) fn markdown() -> String {
    let callers = Caller::all();
    let mut out = String::from(
        "# Roles and permissions\n\n\
Generated from the access matrix (`engine/hub/src/authz/tests/matrix.rs`), which a person \
reviews; `authz::tests::proof` holds the running hub to it over HTTP for every caller below and \
in Postgres (`devagotchi.authz_can`), and fails when this page is not what the code makes. \
Rewrite it with `DEVAGOTCHI_WRITE_ACCESS_MATRIX=1 cargo test -p devagotchi-hub --lib \
authz::tests::proof::the_published`. Do not edit it by hand.\n\n\
The owner holds every permission without a role. A staff member holds roles beside their own \
account, so they are a customer too. `support:act-as` is defined for support acting as a \
customer (platform-foundations R5) and held by no role: R5 adds a ticket and a reason, read-only \
by default, a time limit, the customer told, and every step audited.\n\n\
## What each built-in role holds\n\n",
    );
    out.push_str("| Area | Permission | What it allows |");
    for role in BUILTIN {
        out.push_str(&format!(" {} |", role.name));
    }
    out.push_str("\n|---|---|---|");
    out.push_str(&"---|".repeat(BUILTIN.len()));
    out.push('\n');
    for area in Area::ALL {
        for permission in Permission::ALL
            .into_iter()
            .filter(|permission| permission.area() == area)
        {
            out.push_str(&format!(
                "| {} | `{}` | {} |",
                area.label(),
                permission.as_str(),
                permission.label()
            ));
            for role in BUILTIN {
                out.push_str(&format!(" {} |", mark(role.holds(permission))));
            }
            out.push('\n');
        }
    }
    out.push_str(&flags());
    let count = |wanted: fn(Who) -> bool| TABLE.iter().filter(|row| wanted(row.who)).count();
    out.push_str(&format!(
        "\n## Who may call each endpoint\n\n{} endpoints: {} answer anyone, {} any signed-in \
account on its own things, {} staff by permission, {} an app's API key alone (no browser session, \
so every caller below is refused). {} are behind a feature flag and {} need an entitlement: \
whoever may call one is answered the gate's refusal while it is off or not included, and a \
caller who may not is refused as before, so learns nothing of what is on.\n\n",
        TABLE.len(),
        count(|who| who == Anyone),
        count(|who| who == Account),
        count(|who| matches!(who, Staff(_))),
        count(|who| who == Key),
        TABLE.iter().filter(|row| row.flag.is_some()).count(),
        TABLE.iter().filter(|row| row.entitlement.is_some()).count(),
    ));
    out.push_str("| Endpoint | Method and path | Needs | Flag | Entitlement |");
    for caller in &callers {
        out.push_str(&format!(" {} |", caller.label()));
    }
    out.push_str("\n|---|---|---|---|---|");
    out.push_str(&"---|".repeat(callers.len()));
    out.push('\n');
    for row in TABLE {
        let endpoint = crate::api::endpoints()
            .find(|endpoint| endpoint.name == row.endpoint)
            .map(|endpoint| format!("`{} {}`", endpoint.method.as_str(), endpoint.path))
            .unwrap_or_default();
        let needs = match row.who {
            Anyone => "anyone".to_string(),
            Account => "an account".to_string(),
            Staff(permission) => format!("`{}`", permission.as_str()),
            Key => "an API key".to_string(),
        };
        let flag = row.flag.map_or("—".to_string(), |key| format!("`{key}`"));
        let entitlement = row
            .entitlement
            .map_or("—".to_string(), |key| format!("`{key}`"));
        out.push_str(&format!(
            "| `{}` | {endpoint} | {needs} | {flag} | {entitlement} |",
            row.endpoint
        ));
        for caller in &callers {
            out.push_str(&format!(" {} |", mark(caller.may(row.who))));
        }
        out.push('\n');
    }
    out
}

/// Every flag the hub declares: its kind, its last day, what it decides, and whether it is on by
/// default where the hub runs, as the evaluator answers with no rule set by staff.
fn flags() -> String {
    let mut flags: Vec<_> = crate::flags::model::registry().collect();
    flags.sort_by_key(|flag| flag.key);
    let mut out = String::from(
        "\n## Feature flags\n\nWhether something is on, beside who may (ADR 0027): each flag is \
declared by the domain that owns it (`engine/hub/src/flags/`). A release flag hides unfinished \
work from the hosted service's customers and fails a test after its last day; an ops flag is a \
switch the service keeps. Staff with `settings:manage` set rules on top (`flags_set`), each \
change on the audit chain. The columns say what each answers with no rule set (a switch on or \
off, a flag of words its word): on the hosted service's own builds (`main`, `release`), on a \
self-hosted hub, and in a development or CI build.\n\n| Flag | Kind | Last day | What it decides | Hosted | Self-hosted | Development and CI |\n\
|---|---|---|---|---|---|---|\n",
    );
    // A switch says yes or no; a flag of words says its word.
    let on = |flag: &crate::flags::model::Flag, edition: Edition, channel: &str| {
        let context = Context::hub(edition, channel, channel);
        let answer = crate::flags::service::evaluate(flag, &[], &context);
        match answer.value {
            crate::flags::model::Value::Bool(on) => mark(on).to_string(),
            crate::flags::model::Value::Text(word) => format!("`{word}`"),
        }
    };
    for flag in flags {
        let (kind, last) = match flag.kind {
            Kind::Release { remove_by } => ("release", remove_by),
            Kind::Ops => ("ops", "—"),
        };
        out.push_str(&format!(
            "| `{}` | {kind} | {last} | {} | {} | {} | {} |\n",
            flag.key,
            flag.label,
            on(flag, Edition::Hosted, "main"),
            on(flag, Edition::SelfHosted, "release"),
            on(flag, Edition::Hosted, "dev"),
        ));
    }
    out
}
