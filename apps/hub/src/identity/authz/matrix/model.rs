//! The access matrix's decisions (platform-foundations R3, R4): who may call each of the hub's
//! typed endpoints, as data for a person to review, with the gates after that (ADR 0027 point
//! 1). No IO here.
//!
//! - `Anyone`: answered signed out too (the public catalog and knowledge, "who is this browser",
//!   the connect screen on a hub that takes strangers).
//! - `Account`: any signed-in account, on its own things: a customer, and staff and the owner as
//!   the customers they also are. Signed out, it is refused.
//! - `Staff(p)`: the owner, and staff whose roles hold `p`. A customer finds nothing there (the
//!   same `not_found` as an unknown path); staff without `p` are told which permission it needs.
//! - `Key`: an app's server code with an API key that names the connection; a browser's session
//!   is never a credential there, whoever it belongs to.

use crate::identity::authz::model::Permission;

/// Who may call an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Anyone,
    Account,
    Staff(Permission),
    Key,
}

use Permission::*;
use Who::{Account, Anyone, Key, Staff};

/// One endpoint's decision: who may call it, and the gates after that.
pub struct Row {
    pub endpoint: &'static str,
    pub who: Who,
    /// The feature flag it is behind.
    pub flag: Option<&'static str>,
    /// The entitlement it needs (none yet: the `entitlements` domain is 0027-e).
    pub entitlement: Option<&'static str>,
}

pub const fn row(endpoint: &'static str, who: Who) -> Row {
    Row {
        endpoint,
        who,
        flag: None,
        entitlement: None,
    }
}

impl Row {
    /// The same decision, behind the flag `key`.
    pub const fn flag(self, key: &'static str) -> Row {
        Row {
            flag: Some(key),
            ..self
        }
    }
}

const PUSH: &str = crate::clients::notify::model::PUSH.key;
const CONNECTIONS: &str = crate::connections::model::ON.key;
const OWN_DOMAINS: &str = crate::commercial::tenancy::address::model::OWN_DOMAINS.key;

/// Every typed endpoint (`crate::engine::api::endpoints()`), by domain, and who may call it.
pub const TABLE: &[Row] = &[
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
    // A fresh claim link by email: asked signed out, mailed only to the install's owner address.
    row("identity_claim_mail", Anyone),
    row("identity_master_make", Account),
    row("identity_sign_up_get", Anyone),
    row("identity_invite_check", Anyone),
    // An invite taken into the account signed in: its own space (POA&M 316).
    row("identity_invite_accept", Account),
    row("identity_sign_up", Anyone),
    row("identity_propagation_get", Account),
    row("identity_propagation_set", Account),
    // Password reset by email: asked and spent signed out, the answer the same for anyone.
    row("identity_password_reset_get", Anyone),
    row("identity_password_reset_ask", Anyone),
    row("identity_password_reset", Anyone),
    // The welcome link of a customer staff added (POA&M 325): opened signed out, its token the
    // authority, the answer the same `invalid_link` for any link that does not work.
    row("identity_welcome_check", Anyone),
    row("identity_welcome_set", Anyone),
    // The built-in account's sign-ins, for whoever sees the service's overview.
    row("identity_builtin_get", Staff(ServiceRead)),
    // Which fields each kind of account is asked (POA&M 325): Settings › Sign-up fields, read as
    // the service's settings are, changed by who saves them.
    row("identity_fields_get", Staff(ServiceRead)),
    row("identity_fields_set", Staff(SettingsManage)),
    row("identity_apps_list", Account),
    row("identity_app_scopes_set", Account),
    row("identity_app_end", Account),
    // Ops: a person's own tokens and calls; the service's measurements are staff's.
    row("ops_tokens_get", Account),
    row("ops_tool_lists_get", Account),
    row("ops_call_get", Account),
    // Activity's dashboards: unfinished on the hosted service (POA&M 110).
    row("ops_insights_get", Staff(InsightsRead)),
    // What the self-managed installs report, added up: the service's own figures (POA&M 62).
    row("ops_installs_get", Staff(ServiceRead)),
    // A new random install id for the daily report: who runs the hub's settings.
    row("ops_telemetry_install_reset", Staff(SettingsManage)),
    // Cloud Admin › Service: the service's health and errors, one request's trace (a customer's
    // only for whoever may open their requests, past the gate), the diagnostic levels; level 2 for
    // a customer by Support, level 3 by whoever runs the service. Unfinished on the hosted service.
    row("observe_health_get", Staff(ServiceRead)),
    row("observe_errors_get", Staff(ServiceRead)),
    row("observe_request_get", Staff(ServiceRead)),
    row("observe_levels_get", Staff(ServiceRead)),
    // What the service is made of; turning a module off is `flags_set`, by who saves the settings.
    row("modules_list", Staff(ServiceRead)),
    row("observe_advanced_set", Staff(SupportAccess)),
    row("observe_debug_set", Staff(ServiceManage)),
    // A person's own level 2 (`/ops/calls`' switch).
    row("ops_dev_stats_get", Account),
    row("ops_dev_stats_set", Account),
    row("ops_diagnostics_export", Account),
    // A customer's own machines, connections, notifications, boards, questions and words.
    row("machines_add", Account),
    row("machines_ready_get", Account),
    row("machines_list", Account),
    row("machines_waiting_get", Account),
    row("machines_approve", Account),
    row("connections_list", Account).flag(CONNECTIONS),
    row("connections_add", Account).flag(CONNECTIONS),
    row("connections_remove", Account).flag(CONNECTIONS),
    row("connections_call", Key).flag(CONNECTIONS),
    // Phone notifications: unfinished on the hosted service (POA&M 14).
    row("notify_push_get", Account).flag(PUSH),
    row("notify_push_subscribe", Account).flag(PUSH),
    row("notify_push_unsubscribe", Account).flag(PUSH),
    row("notify_push_test", Account).flag(PUSH),
    // The service's mail (Cloud Admin › Settings › Email): seen as its settings are, chosen and
    // tested by who saves them; its domain's DNS records set as every DNS change is.
    row("notify_mail_get", Staff(ServiceRead)),
    row("notify_mail_save", Staff(SettingsManage)),
    row("notify_mail_test", Staff(SettingsManage)),
    row("notify_mail_records_get", Staff(ServiceRead)),
    row("notify_mail_records_set", Staff(ServiceManage)),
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
    // Cloud Admin › Requests: what the site's visitors asked for on its Talk to an expert page,
    // read by `requests:read`, answered and closed by `requests:answer`.
    row("feedback_requests_list", Staff(RequestsRead)),
    row("feedback_request_answer", Staff(RequestsAnswer)),
    row("feedback_request_close", Staff(RequestsAnswer)),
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
    // The service's domain understood: who answers its DNS, where it is registered.
    row("dns_domain_get", Staff(ServiceRead)),
    // The database, and what its vault keeps (never a value): Settings › Database.
    row("database_get", Staff(ServiceRead)),
    row("database_vault_get", Staff(ServiceRead)),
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
    // What an invite to a person would say (POA&M 316): drafted by whoever makes invites.
    row("tenancy_invite_preview", Staff(InvitesManage)),
    // The friendly address an invite proposes, checked as it is typed (POA&M 322): the same.
    row("tenancy_invite_address", Staff(InvitesManage)),
    // Adding a customer directly (POA&M 325): their account and space made at once, as an invite
    // taken on their behalf; whoever lets customers in and moves their plans.
    row("tenancy_customer_form", Staff(CustomersManage)),
    row("tenancy_customer_make", Staff(CustomersManage)),
    // A customer's page (POA&M 51 and 77): read with the customers; their space suspended and
    // resumed, their welcome sent again and the staff's notes written by whoever manages them.
    row("tenancy_customer_get", Staff(CustomersRead)),
    row("tenancy_suspend", Staff(CustomersManage)),
    row("tenancy_resume", Staff(CustomersManage)),
    row("tenancy_welcome_send", Staff(CustomersManage)),
    row("tenancy_note_add", Staff(CustomersManage)),
    row("tenancy_note_delete", Staff(CustomersManage)),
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
    // Cloud Admin › Site: the pages' search words and the search engines' codes, by the people who
    // edit the site's words.
    row("site_pages_list", Staff(ContentRead)),
    row("site_page_save", Staff(ContentManage)),
    row("site_page_restore", Staff(ContentManage)),
    row("site_search_get", Staff(ContentRead)),
    row("site_verification_set", Staff(ContentManage)),
    // The hub's feature flags: read as its settings are, changed as they are saved.
    row("flags_list", Staff(ServiceRead)),
    row("flags_set", Staff(SettingsManage)),
];

impl Who {
    /// Its name as the UI's generated client says it (`needs`): `anyone`, `account`, `key`, or the
    /// permission staff need (`customers:read`).
    pub fn as_str(self) -> &'static str {
        match self {
            Anyone => "anyone",
            Account => "account",
            Key => "key",
            Staff(permission) => permission.as_str(),
        }
    }
}

/// The decision for the endpoint named `endpoint`, if the matrix has one.
pub fn row_of(endpoint: &str) -> Option<&'static Row> {
    TABLE.iter().find(|row| row.endpoint == endpoint)
}
