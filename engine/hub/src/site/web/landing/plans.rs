//! The plans band: the plans `site.json` lists, each with its price, its limits in the words of
//! `landing.json` and its features, and the early-access note when sign-up waits.

use super::{actions, intro};
use crate::site::{Ctx, Limit, SignUp};

/// The plans `site.json` lists, with their limits in the words of `landing.json`.
pub(super) fn section(ctx: &Ctx) -> String {
    let site = ctx.site;
    let copy = &site.landing.plans;
    let cards: String = site
        .info
        .plans
        .iter()
        .map(|plan| {
            let limits: String = plan
                .limits
                .iter()
                .filter_map(|(key, limit)| {
                    let words = copy.limits.get(key).or_else(|| {
                        ctx.problem(format!("plans: content/landing.json plans.limits has no words for {key}"));
                        None
                    })?;
                    let text = match limit {
                        // A card says what a plan has: none of a thing is not listed.
                        Limit::Count(0) => return None,
                        Limit::Count(1) => words.one.replace("{n}", "1"),
                        Limit::Count(n) => words.other.replace("{n}", &n.to_string()),
                        Limit::Word(_) => words.unlimited.clone(),
                    };
                    Some(format!("<li>{}</li>", ctx.inline(&text)))
                })
                .collect();
            let limits = if limits.is_empty() {
                limits
            } else {
                format!("<ul class=\"limits\">{limits}</ul>")
            };
            let features: String = plan
                .features
                .iter()
                .map(|f| format!("<li>{}</li>", ctx.inline(f)))
                .collect();
            let features = if features.is_empty() {
                features
            } else {
                format!("<ul class=\"features\">{features}</ul>")
            };
            let cta = plan
                .cta
                .as_ref()
                .map(|cta| format!("<p class=\"cta\">{}</p>", actions(ctx, std::slice::from_ref(cta))))
                .unwrap_or_default();
            format!(
                "<li class=\"plan\"><h3>{}</h3><p class=\"price\">{}</p>{limits}{features}{cta}</li>",
                ctx.inline(&plan.name),
                ctx.inline(&plan.price)
            )
        })
        .collect();
    let early = &site.info.early_access;
    let early = if early.mode == SignUp::EarlyAccess {
        let cta = early
            .cta
            .as_ref()
            .map(|cta| actions(ctx, std::slice::from_ref(cta)))
            .unwrap_or_default();
        format!("<p class=\"early\">{} {cta}</p>", ctx.inline(&early.note))
    } else {
        String::new()
    };
    format!(
        "<section class=\"band plans\" id=\"plans\" aria-labelledby=\"plans-title\">\
<h2 id=\"plans-title\">{}</h2>{}<ul class=\"plan-list\">{cards}</ul>{early}</section>",
        ctx.inline(&copy.title),
        intro(ctx, &copy.intro),
    )
}
