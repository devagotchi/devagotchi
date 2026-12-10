//! The hosting seam (free-edition R4a, `.ai/dev/plans/hosting-split.md`): every question core
//! asks about a hub that hosts many customers, by name, in one place. Core asks
//! `HubConfig::hosting()` instead of `multi_tenant()` where the answer matters (a bebop rule,
//! `boundary.hosting-through-the-seam`, holds that), so hosting is grouped in this domain. Every
//! answer follows `tenancy.mode multi`, which only the commercial build (the hub's `hosted`
//! feature, R4c) accepts: in any other build each answer is no
//! (`crate::config::TenancyConfig::multi`).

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
