//! The Plans tab's wire types: a plan as the console edits it, and what the tab reads.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::site::{Limit, Plan, Unlimited};

/// One plan as the console shows and edits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct PlanRow {
    /// `[a-z0-9_-]`, unique: what a customer's plan is kept as.
    pub id: String,
    pub name: String,
    /// The price as it reads: "Free", "$12 a month".
    pub price: String,
    /// The plan a new customer starts on.
    pub default: bool,
    /// Per limit the hub counts (`limit_keys`): a number, or `null` for unlimited. A limit left
    /// out is the hub's own.
    pub limits: BTreeMap<String, Option<u32>>,
    /// What the plan gives, a line each, as the landing page lists it.
    pub features: Vec<String>,
}

/// `GET /api/v1/tenancy/plans`: the plans in force, and whether an operator saved them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PlansAnswer {
    pub plans: Vec<PlanRow>,
    /// The limits a plan may set.
    pub limit_keys: Vec<String>,
    /// The operator's plans (Postgres), not the site file's.
    pub saved: bool,
    /// Whether the person reading may change them (an operator).
    pub can_change: bool,
}

/// `POST /api/v1/tenancy/plans`: the whole list, in order. An operator only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct PlansSet {
    pub plans: Vec<PlanRow>,
}

impl From<&Plan> for PlanRow {
    fn from(plan: &Plan) -> Self {
        Self {
            id: plan.id.clone(),
            name: plan.name.clone(),
            price: plan.price.clone(),
            default: plan.default,
            limits: plan
                .limits
                .iter()
                .map(|(key, limit)| {
                    let at_most = match limit {
                        Limit::Count(n) => Some(*n),
                        Limit::Word(Unlimited::Unlimited) => None,
                    };
                    (key.clone(), at_most)
                })
                .collect(),
            features: plan.features.clone(),
        }
    }
}

impl PlanRow {
    /// As the site keeps a plan, keeping the button `kept` had (a plan's call to action is the
    /// site file's).
    pub fn plan(&self, kept: Option<&Plan>) -> Plan {
        Plan {
            id: self.id.trim().to_string(),
            name: self.name.trim().to_string(),
            price: self.price.trim().to_string(),
            default: self.default,
            // Which plan is the free tier (16 may sign up to it) stays the site file's.
            free: kept.is_some_and(|plan| plan.free),
            limits: self
                .limits
                .iter()
                .map(|(key, at_most)| {
                    let limit = at_most.map_or(Limit::Word(Unlimited::Unlimited), Limit::Count);
                    (key.clone(), limit)
                })
                .collect(),
            features: self
                .features
                .iter()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect(),
            cta: kept.and_then(|plan| plan.cta.clone()),
        }
    }
}
