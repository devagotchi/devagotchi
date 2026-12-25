//! The access matrix's proof side (platform-foundations R3, R4): the callers it is proven for and
//! the published page. The decisions themselves are `crate::identity::authz::matrix` (`model::TABLE`), data
//! for a person to review; `proof.rs` holds the running hub to them, over HTTP for every built-in
//! role, the owner, a customer and a signed-out caller, and in Postgres
//! (`devagotchi.authz_can`), and writes them out as `docs/roles-and-permissions.md`. An endpoint
//! missing there fails the proof, so none ships without a decision; a row whose endpoint is gone
//! fails it too. Each row also says the gates after the permission (ADR 0027 point 1); the proof
//! calls every flagged endpoint with its flag off too.

use crate::identity::authz::matrix::model::{TABLE, Who};
use crate::identity::authz::model::{Area, BUILTIN, BuiltinRole, Permission};
use crate::ops::flags::model::{Context, Kind};
use Who::{Account, Anyone, Key, Staff};
use devagotchi_contracts::Edition;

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
Generated from the access matrix (`apps/hub/src/identity/authz/matrix/model.rs`), which a person \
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
        let endpoint = crate::engine::api::endpoints()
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
    let mut flags: Vec<_> = crate::ops::flags::model::registry().collect();
    flags.sort_by_key(|flag| flag.key);
    let mut out = String::from(
        "\n## Feature flags\n\nWhether something is on, beside who may (ADR 0027): each flag is \
declared by the domain that owns it (`apps/hub/src/ops/flags/`). A release flag hides unfinished \
work from the hosted service's customers and fails a test after its last day; an ops flag is a \
switch the service keeps. Staff with `settings:manage` set rules on top (`flags_set`), each \
change on the audit chain. The columns say what each answers with no rule set (a switch on or \
off, a flag of words its word): on the hosted service's own builds (`main`, `release`), on a \
self-hosted hub, and in a development or CI build.\n\n| Flag | Kind | Last day | What it decides | Hosted | Self-hosted | Development and CI |\n\
|---|---|---|---|---|---|---|\n",
    );
    // A switch says yes or no; a flag of words says its word.
    let on = |flag: &crate::ops::flags::model::Flag, edition: Edition, channel: &str| {
        let context = Context::hub(edition, channel, channel);
        let answer = crate::ops::flags::service::evaluate(flag, &[], &context);
        match answer.value {
            crate::ops::flags::model::Value::Bool(on) => mark(on).to_string(),
            crate::ops::flags::model::Value::Text(word) => format!("`{word}`"),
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
