//! What a tenant used (increment 362, `.ai/archive/hub-tenancy/comped-plans-and-usage.md`): its MCP
//! calls a UTC day and a tool at a time, counted from the cost every call already has
//! (`devagotchi_contracts::CallCost`). A call refused before its tool runs (a scope, an API
//! key's limits, early access) is not one. Counts, bytes and time only, never what a call said.
//! Summed in a batch by the writer and added to the day's row (`store.rs`, `analytics_usage`).

use serde::Deserialize;

use crate::flags::model::{Flag, release};

/// Cloud Admin's Activity dashboards, off on the hosted service until they show real figures
/// (POA&M 110): `ops_insights_get` answers `not_available`, and the page says so.
pub const DASHBOARDS: Flag = release(
    "analytics.dashboards",
    "Cloud Admin's Activity dashboards: visitors, sign-ups and what customers use.",
    "Activity's dashboards are not available on this hub yet.",
);

/// The flags analytics declares (`crate::flags`).
pub const FLAGS: &[Flag] = &[DASHBOARDS];

/// One tenant's use of one tool on one day, or what several calls of it came to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Usage {
    /// The UTC day, as Unix seconds at its midnight.
    pub day: i64,
    pub tenant: String,
    pub tool: String,
    pub calls: u64,
    pub errors: u64,
    pub argument_bytes: u64,
    pub answer_bytes: u64,
    /// The answers' estimated text tokens and exact visual tokens.
    pub tokens: u64,
    pub duration_ms: u64,
}

impl Usage {
    /// One call of `tool` by `tenant` at `at`, `failed` or not, costing `cost`.
    pub fn call(
        tenant: &str,
        tool: &str,
        failed: bool,
        cost: &devagotchi_contracts::CallCost,
        at: u64,
    ) -> Self {
        Self {
            day: super::day_of(at),
            tenant: tenant.to_string(),
            tool: tool.to_string(),
            calls: 1,
            errors: u64::from(failed),
            argument_bytes: cost.argument_bytes,
            answer_bytes: cost.answer_bytes,
            tokens: cost.text_tokens + cost.visual_tokens,
            duration_ms: cost.duration_ms,
        }
    }

    /// The row it adds to: its day, tenant and tool.
    pub fn key(&self) -> (i64, String, String) {
        (self.day, self.tenant.clone(), self.tool.clone())
    }

    /// `other`'s counts added to these.
    pub fn add(&mut self, other: &Usage) {
        self.calls += other.calls;
        self.errors += other.errors;
        self.argument_bytes += other.argument_bytes;
        self.answer_bytes += other.answer_bytes;
        self.tokens += other.tokens;
        self.duration_ms += other.duration_ms;
    }
}

/// The usage page's words (`content/messages.json` `usage`, `ops/web/usage.rs`). Inline
/// markup where it says so; `{n}` is a number of days.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageCopy {
    pub title: String,
    /// On the operator page, the way here (inline markup).
    pub operator_link: String,
    /// Over the page: what is counted and what never is (inline markup).
    pub intro: String,
    /// When the hub counts nothing (inline markup).
    pub off: String,
    pub range: String,
    /// `{n}` days.
    pub range_days: String,
    pub groups_title: String,
    pub tenants_title: String,
    pub tools_title: String,
    pub empty: String,
    /// A tenant in no cohort, or with no plan on file (the home tenant).
    pub none: String,
    pub columns: UsageColumns,
}

/// The usage page's column headings.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageColumns {
    pub plan: String,
    pub basis: String,
    pub cohort: String,
    pub tenants: String,
    pub tenant: String,
    pub tool: String,
    pub calls: String,
    pub errors: String,
    pub data_in: String,
    pub data_out: String,
    pub tokens: String,
    pub time: String,
    pub top_tools: String,
    pub last_day: String,
}

/// One message to check: where it is, its text, its placeholders, whether it is inline markup.
pub type Check<'a> = (
    &'static str,
    &'a str,
    Vec<(&'static str, &'static str)>,
    bool,
);

impl UsageCopy {
    /// Every message with what fills it where it is drawn, for `Site::check`.
    pub fn checks(&self) -> Vec<Check<'_>> {
        let c = &self.columns;
        let mut checks = vec![
            ("usage.title", self.title.as_str(), vec![], false),
            ("usage.operator_link", &self.operator_link, vec![], true),
            ("usage.intro", &self.intro, vec![], true),
            ("usage.off", &self.off, vec![], true),
            ("usage.range", &self.range, vec![], false),
            (
                "usage.range_days",
                &self.range_days,
                vec![("n", "30")],
                false,
            ),
            ("usage.groups_title", &self.groups_title, vec![], false),
            ("usage.tenants_title", &self.tenants_title, vec![], false),
            ("usage.tools_title", &self.tools_title, vec![], false),
            ("usage.empty", &self.empty, vec![], false),
            ("usage.none", &self.none, vec![], false),
        ];
        for (what, text) in [
            ("usage.columns.plan", &c.plan),
            ("usage.columns.basis", &c.basis),
            ("usage.columns.cohort", &c.cohort),
            ("usage.columns.tenants", &c.tenants),
            ("usage.columns.tenant", &c.tenant),
            ("usage.columns.tool", &c.tool),
            ("usage.columns.calls", &c.calls),
            ("usage.columns.errors", &c.errors),
            ("usage.columns.data_in", &c.data_in),
            ("usage.columns.data_out", &c.data_out),
            ("usage.columns.tokens", &c.tokens),
            ("usage.columns.time", &c.time),
            ("usage.columns.top_tools", &c.top_tools),
            ("usage.columns.last_day", &c.last_day),
        ] {
            checks.push((what, text.as_str(), vec![], false));
        }
        checks
    }
}
