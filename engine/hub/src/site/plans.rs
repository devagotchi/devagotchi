//! The site's plans and early access as the hub enforces them (`tenancy/access/`), and
//! the words it says about them (`content/messages.json` `access`).

use serde::Deserialize;

use super::{
    Ctx, Site,
    model::{Action, Limit, Plan},
};

/// Whether anyone may sign up now, or people join an early-access list first.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarlyAccess {
    pub mode: SignUp,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub cta: Option<Action>,
}

/// The sign-up buttons' label on the landing (`{sign_up}`) by who may sign up
/// (`tenancy::access::Admission`): anyone, anyone to a waiting list, or only with an invite.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignUpLabels {
    pub open: String,
    pub early_access: String,
    pub closed: String,
}

impl Default for EarlyAccess {
    fn default() -> Self {
        Self {
            mode: SignUp::Open,
            note: String::new(),
            cta: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignUp {
    Open,
    EarlyAccess,
    /// Only an invite code makes an account: how a commercial install starts (ADR 0020).
    Closed,
}

/// What a plan says about one limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    /// The plan leaves it to the hub's config.
    Unset,
    Unlimited,
    AtMost(u32),
}

impl Plan {
    /// What this plan says about limit `key` (one of `model::LIMIT_KEYS`).
    pub fn cap(&self, key: &str) -> Cap {
        match self.limits.get(key) {
            None => Cap::Unset,
            Some(Limit::Word(_)) => Cap::Unlimited,
            Some(Limit::Count(n)) => Cap::AtMost(*n),
        }
    }
}

impl Site {
    /// Whether a new tenant on a hosted hub is let in at once, or waits for an operator.
    pub fn sign_up(&self) -> SignUp {
        self.info.early_access.mode
    }

    /// The plan a new tenant starts on: the one marked `default`, else the first. `None`
    /// when the site lists no plans (nothing is then limited by a plan).
    pub fn default_plan(&self) -> Option<&Plan> {
        let plans = &self.info.plans;
        plans
            .iter()
            .find(|plan| plan.default)
            .or_else(|| plans.first())
    }

    /// The plan `id` names, if the site has it.
    pub fn plan(&self, id: &str) -> Option<&Plan> {
        self.info.plans.iter().find(|plan| plan.id == id)
    }

    /// The plan a tenant kept as `id` is on: that plan, else the default plan. The flag is
    /// true when `id` names a plan the site no longer has (the caller logs it).
    pub fn plan_for(&self, id: Option<&str>) -> (Option<&Plan>, bool) {
        match id.map(|id| self.plan(id)) {
            Some(Some(plan)) => (Some(plan), false),
            Some(None) => (self.default_plan(), true),
            None => (self.default_plan(), false),
        }
    }

    /// Where a limit message sends people for the plans: `links.plans`, else this hub's
    /// landing page at its Plans section.
    pub fn plans_url(&self, public_url: &str) -> String {
        match self.info.links.get("plans") {
            Some(url) => url.clone(),
            None => format!("{}/#plans", public_url.trim_end_matches('/')),
        }
    }

    /// `n` of limit `key`, worded as the Plans section words it.
    pub fn limit_words(&self, key: &str, n: usize) -> String {
        match self.landing.plans.limits.get(key) {
            Some(words) if n == 1 => words.one.replace("{n}", "1"),
            Some(words) => words.other.replace("{n}", &n.to_string()),
            None => format!("{n} {key}"),
        }
    }

    /// What every tool call but `whoami` answers while the caller's tenant waits.
    pub fn waiting_message(&self, since: &str, account_url: &str) -> String {
        Ctx::new(self)
            .with("since", since)
            .with("account", account_url)
            .plain(&self.messages.access.waiting)
    }

    /// A plan's limit reached: plan `plan`, limit `key` at `most`, `count` held now.
    pub fn limit_message(
        &self,
        plan: &Plan,
        key: &str,
        most: u32,
        count: usize,
        public_url: &str,
    ) -> String {
        let ctx = Ctx::new(self);
        Ctx::new(self)
            .with("plan", ctx.plain(&plan.name))
            .with("limit", ctx.plain(&self.limit_words(key, most as usize)))
            .with("count", ctx.plain(&self.limit_words(key, count)))
            .with("plans", self.plans_url(public_url))
            .plain(&self.messages.access.limit)
    }

    /// The email that says a tenant is in: subject and body.
    pub fn admitted_email(&self, account_url: &str) -> (String, String) {
        let ctx = Ctx::new(self).with("account", account_url);
        let email = &self.messages.access.admitted_email;
        (ctx.plain(&email.subject), ctx.plain(&email.body))
    }

    /// Each early-access, plan and operator message with what fills it where it is drawn,
    /// for `Site::check`.
    pub(super) fn message_checks(
        &self,
    ) -> Vec<(&'static str, &str, Vec<(&'static str, &'static str)>, bool)> {
        let access = &self.messages.access;
        let since = ("since", "1 January 2026");
        let account = ("account", "https://hub.example.org/account");
        let mut checks = vec![
            (
                "access.waiting",
                access.waiting.as_str(),
                vec![since, account],
                false,
            ),
            (
                "access.waiting_title",
                access.waiting_title.as_str(),
                vec![],
                false,
            ),
            (
                "access.account_waiting",
                access.account_waiting.as_str(),
                vec![since],
                true,
            ),
            (
                "access.account_admitted",
                access.account_admitted.as_str(),
                vec![since, ("plan", "Free")],
                true,
            ),
            (
                "access.limit",
                access.limit.as_str(),
                vec![
                    ("plan", "Free"),
                    ("limit", "1 project"),
                    ("count", "1 project"),
                    ("plans", "https://hub.example.org/#plans"),
                ],
                false,
            ),
            (
                "access.limit_title",
                access.limit_title.as_str(),
                vec![],
                false,
            ),
            (
                "access.admitted_email.subject",
                access.admitted_email.subject.as_str(),
                vec![account],
                false,
            ),
            (
                "access.admitted_email.body",
                access.admitted_email.body.as_str(),
                vec![account],
                false,
            ),
        ];
        let address = &self.messages.address;
        let plans = ("plans", "https://hub.example.org/#plans");
        checks.extend([
            ("address.title", address.title.as_str(), vec![], false),
            ("address.intro", address.intro.as_str(), vec![], true),
            (
                "address.username_title",
                address.username_title.as_str(),
                vec![],
                false,
            ),
            (
                "address.username_intro",
                address.username_intro.as_str(),
                vec![],
                true,
            ),
            (
                "address.username_label",
                address.username_label.as_str(),
                vec![],
                false,
            ),
            (
                "address.username_suffix",
                address.username_suffix.as_str(),
                vec![],
                false,
            ),
            (
                "address.username_button",
                address.username_button.as_str(),
                vec![],
                false,
            ),
            ("address.paid", address.paid.as_str(), vec![plans], true),
            (
                "address.refused_title",
                address.refused_title.as_str(),
                vec![],
                false,
            ),
            (
                "address.not_from_here",
                address.not_from_here.as_str(),
                vec![],
                false,
            ),
        ]);
        let operator = &self.messages.operator;
        let tenant = ("tenant", "t-00000000-0000-4000-8000-000000000000");
        let columns = &operator.columns;
        for (what, text, vars, inline) in [
            ("operator.title", &operator.title, vec![], false),
            (
                "operator.account_link",
                &operator.account_link,
                vec![],
                true,
            ),
            ("operator.status_open", &operator.status_open, vec![], true),
            (
                "operator.status_early_access",
                &operator.status_early_access,
                vec![],
                true,
            ),
            (
                "operator.status_closed",
                &operator.status_closed,
                vec![],
                true,
            ),
            (
                "operator.how_to_change",
                &operator.how_to_change,
                vec![],
                true,
            ),
            (
                "operator.done_admitted",
                &operator.done_admitted,
                vec![("n", "2")],
                true,
            ),
            ("operator.done_plan", &operator.done_plan, vec![], true),
            ("operator.none_picked", &operator.none_picked, vec![], true),
            (
                "operator.not_from_here",
                &operator.not_from_here,
                vec![],
                false,
            ),
            (
                "operator.waiting_title",
                &operator.waiting_title,
                vec![],
                false,
            ),
            (
                "operator.waiting_empty",
                &operator.waiting_empty,
                vec![],
                false,
            ),
            (
                "operator.admitted_title",
                &operator.admitted_title,
                vec![],
                false,
            ),
            (
                "operator.admitted_empty",
                &operator.admitted_empty,
                vec![],
                false,
            ),
            ("operator.columns.tenant", &columns.tenant, vec![], false),
            ("operator.columns.joined", &columns.joined, vec![], false),
            (
                "operator.columns.sign_ins",
                &columns.sign_ins,
                vec![],
                false,
            ),
            ("operator.columns.secured", &columns.secured, vec![], false),
            ("operator.columns.made_by", &columns.made_by, vec![], false),
            ("operator.columns.active", &columns.active, vec![], false),
            ("operator.columns.plan", &columns.plan, vec![], false),
            (
                "operator.columns.admitted",
                &columns.admitted,
                vec![],
                false,
            ),
            ("operator.columns.usage", &columns.usage, vec![], false),
            ("operator.secured", &operator.secured, vec![], false),
            ("operator.not_secured", &operator.not_secured, vec![], false),
            ("operator.no_sign_ins", &operator.no_sign_ins, vec![], false),
            ("operator.never", &operator.never, vec![], false),
            ("operator.pick", &operator.pick, vec![tenant], false),
            ("operator.plan_for", &operator.plan_for, vec![tenant], false),
            ("operator.admit", &operator.admit, vec![], false),
            ("operator.change_plan", &operator.change_plan, vec![], false),
            (
                "operator.admitted_line",
                &operator.admitted_line,
                vec![("when", "x"), ("by", "y")],
                false,
            ),
            (
                "operator.usage_of",
                &operator.usage_of,
                vec![("count", "1"), ("limit", "2")],
                false,
            ),
            (
                "operator.usage_unlimited",
                &operator.usage_unlimited,
                vec![("count", "1")],
                false,
            ),
        ] {
            checks.push((what, text.as_str(), vars, inline));
        }
        let grant = &operator.grant;
        let (cohort, ends) = (("cohort", "friends-and-family"), ("ends", "2027-03-01"));
        for (what, text, vars) in [
            ("operator.grant.basis", &grant.basis, vec![]),
            ("operator.grant.standard", &grant.standard, vec![]),
            ("operator.grant.comped", &grant.comped, vec![]),
            ("operator.grant.paid", &grant.paid, vec![]),
            ("operator.grant.cohort", &grant.cohort, vec![]),
            ("operator.grant.ends", &grant.ends, vec![]),
            ("operator.grant.note", &grant.note, vec![]),
            (
                "operator.grant.comped_until",
                &grant.comped_until,
                vec![cohort, ends],
            ),
            (
                "operator.grant.comped_open",
                &grant.comped_open,
                vec![cohort],
            ),
            (
                "operator.grant.comped_ended",
                &grant.comped_ended,
                vec![ends],
            ),
            ("operator.grant.bad_date", &grant.bad_date, vec![ends]),
        ] {
            checks.push((what, text.as_str(), vars, false));
        }
        checks.extend(self.analytics_checks());
        checks.extend(self.messages.usage.checks());
        checks
    }
}

/// The rules every plan list meets, the site file's and the one an operator saves on the
/// console (`tenancy_plans_set`, kept in Postgres): unique ids, a name and a price each, at most
/// one default, only limits the hub counts.
pub fn check_plans(plans: &[Plan]) -> Result<(), String> {
    let bad = |what: &str, why: &str| Err(format!("site.json {what}: {why}"));
    let mut ids = std::collections::BTreeSet::new();
    if plans.iter().filter(|plan| plan.default).count() > 1 {
        return bad("plans", "at most one plan is marked \"default\": true");
    }
    for plan in plans {
        if !super::model::valid_key(&plan.id) || !ids.insert(plan.id.as_str()) {
            return bad(&format!("plans {}", plan.id), "ids are unique, [a-z0-9_-]");
        }
        if plan.name.trim().is_empty() || plan.price.trim().is_empty() {
            return bad(&format!("plans {}", plan.id), "a name and a price");
        }
        for key in plan.limits.keys() {
            if !super::model::LIMIT_KEYS.contains(&key.as_str()) {
                return bad(
                    &format!("plans {}.limits.{key}", plan.id),
                    &format!(
                        "the hub enforces only {}; a plan names no limit it does not count",
                        super::model::LIMIT_KEYS.join(", ")
                    ),
                );
            }
        }
        if let Some(cta) = &plan.cta {
            cta.check(&format!("site.json plans {}.cta", plan.id))?;
        }
    }
    Ok(())
}

impl SignUp {
    /// As the API and the hub's settings say it.
    pub fn as_str(self) -> &'static str {
        match self {
            SignUp::Open => "open",
            SignUp::EarlyAccess => "early_access",
            SignUp::Closed => "closed",
        }
    }

    /// The mode `text` names, as [`Self::as_str`] says it.
    pub fn parse(text: &str) -> Option<Self> {
        [SignUp::Open, SignUp::EarlyAccess, SignUp::Closed]
            .into_iter()
            .find(|mode| mode.as_str() == text)
    }
}
