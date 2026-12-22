//! The hosting seam (free-edition R4a, `.ai/archive/hub-tenancy/hosting-split.md`): every question core
//! asks about a hub that hosts many customers, by name, in one place. Core asks
//! `HubConfig::hosting()` instead of `multi_tenant()` where the answer matters (a bebop rule,
//! `boundary.hosting-through-the-seam`, holds that), so hosting is grouped in this domain and
//! the commercial build can compile it in or out here alone (R4c). Until then every answer
//! follows `tenancy.mode`.

/// What a hub that hosts many customers does differently, one question at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hosting {
    hosted: bool,
    counting: bool,
}

impl Hosting {
    /// A hub that is `hosted` (`tenancy.mode multi`) and, if so, `counting` for its operator
    /// (`analytics.enabled`).
    pub(crate) fn new(hosted: bool, counting: bool) -> Self {
        Self {
            hosted,
            counting: hosted && counting,
        }
    }

    /// Many customers on one hub, each with an account and a tenant of its own. What reports,
    /// the start-up log and the public pages name the hub by.
    pub fn is_hosted(self) -> bool {
        self.hosted
    }

    /// A stranger can get an account here: by signing up, by approving a device code, or by
    /// connecting an AI with no session (with `anonymous_connect`). A one-owner hub makes only
    /// the people its owner adds, and its owner claims it.
    pub fn takes_strangers(self) -> bool {
        self.hosted
    }

    /// The pages and the API for many customers exist: organisations and invites, the
    /// operator's pages, a tenant's plan on the account page.
    pub fn serves_customer_pages(self) -> bool {
        self.hosted
    }

    /// Its staff run it from a panel with a session of its own, apart from their sessions as
    /// customers (ADR 0011): a staff member's sign-in opens both, and the panel reads its own.
    pub fn keeps_staff_sessions(self) -> bool {
        self.hosted
    }

    /// The hub counts visits and its tenants' milestones for its operator.
    pub fn counts_for_operator(self) -> bool {
        self.counting
    }

    /// Whether the person who is the hub's `owner` is its operator: the owner of a hosted hub.
    pub fn is_operator(self, owner: bool) -> bool {
        self.hosted && owner
    }

    /// A machine's name carries its tenant's tag, so two tenants' machines never share a name.
    pub fn tags_machines(self) -> bool {
        self.hosted
    }

    /// The hub may start only when its queries run under row-level security.
    pub fn requires_row_security(self) -> bool {
        self.hosted
    }

    /// A board's wake may reach an address on a private network: only on a hub one owner runs
    /// on their own network, never on one that hosts others.
    pub fn wakes_private_networks(self) -> bool {
        !self.hosted
    }
}

/// The words of staff roles (`tenancy/web/roles.rs`): the Staff section of the operator page,
/// the one-time role link it makes, and the page that link opens. A site may say them its own
/// way (`content/messages.json` `roles`); these are the built-in ones.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RolesCopy {
    /// The operator page's Staff section.
    pub title: String,
    pub text: String,
    pub none: String,
    pub account: String,
    pub role: String,
    pub given_by: String,
    pub since: String,
    pub operator: String,
    pub staff: String,
    pub server: String,
    pub you: String,
    pub make_staff: String,
    pub make_operator: String,
    pub remove: String,
    /// At the top of the operator page for staff, and what a change they try says.
    pub staff_note: String,
    pub needs_operator: String,
    /// After a role was taken away.
    pub removed: String,
    /// The page that shows a new role link, once: `{role}`, and `{minutes}` it works.
    pub link_title: String,
    pub link_text: String,
    /// The page a role link opens: `{role}` where it names one.
    pub take_title: String,
    pub take_text: String,
    pub take_button: String,
    pub take_signed_out: String,
    pub take_sign_in: String,
    pub take_sign_up: String,
    pub take_missing: String,
    pub take_unsecured: String,
    pub account_page: String,
    pub not_hosted: String,
}

impl Default for RolesCopy {
    fn default() -> Self {
        let s = |text: &str| text.to_string();
        Self {
            title: s("Staff"),
            text: s(
                "Staff see this page; an operator also changes what it shows and the hub's settings. Each keeps their own space, as every customer does.",
            ),
            none: s("Nobody holds a role yet: the hub's owner runs it alone."),
            account: s("Account"),
            role: s("Role"),
            given_by: s("Given by"),
            since: s("Since"),
            operator: s("Operator"),
            staff: s("Staff"),
            server: s("the server"),
            you: s("you"),
            make_staff: s("Make a staff link"),
            make_operator: s("Make an operator link"),
            remove: s("Take away"),
            staff_note: s("You see this page as staff. Changing anything needs an operator."),
            needs_operator: s("Only an operator can change this. Nothing was changed."),
            removed: s("The role was taken away."),
            link_title: s("A one-time {role} link"),
            link_text: s(
                "Send it to one person. They open it signed in to their own account, and the role is theirs. It works once, for {minutes} minutes.",
            ),
            take_title: s("Take your role"),
            take_text: s(
                "This link gives your account a role on this hub's staff. You keep your own space, and your account page leads to the operator page.",
            ),
            take_button: s("Take the role"),
            take_signed_out: s(
                "Sign in or sign up first, with the account that should hold the role. You come back here after.",
            ),
            take_sign_in: s("Sign in"),
            take_sign_up: s("Sign up"),
            take_missing: s("This page has no role link in it. Open the whole link you were sent."),
            take_unsecured: s(
                "Secure your account first, with a password or a passkey, then open the link again.",
            ),
            account_page: s("Your account"),
            not_hosted: s("Roles are for a hub that hosts others."),
        }
    }
}
