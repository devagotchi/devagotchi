//! The plans band: the plans `site.json` lists, each with its price, its limits in the words of
//! `landing.json` and its features, and the early-access note when sign-up waits; and the
//! sign-up buttons' address and label, which say what who may sign up says
//! (`tenancy::access::Admission`), so the page never offers a sign-up the hub then refuses.

use super::{actions, intro};
use crate::commercial::tenancy::access::Admission;
use crate::site::{Action, Ctx, Limit, Site};

/// Where the sign-up buttons go: the sign-in page's sign-up tab, which sends the browser on to
/// the app's sign-up page where only that page can take the sign-up (an invite's, ADR 0020).
pub(super) const SIGN_UP: &str = "/auth/login?tab=up";

/// The sign-up buttons' label (`{sign_up}`): anyone, anyone to a waiting list, or only with an
/// invite. Where nobody may sign up there is no sign-up button: a hub that takes no strangers is
/// not `hosted`, and a hosted one whose rule is nobody draws `hosted.none`'s buttons, which name
/// none; nor do its plans offer one ([`section`]).
pub(super) fn sign_up_label(site: &Site, admission: Admission) -> &str {
    let words = &site.landing.sign_up;
    match admission {
        Admission::InviteOnly | Admission::Nobody => &words.closed,
        Admission::WaitingList => &words.early_access,
        Admission::Open => &words.open,
    }
}

/// The plans `site.json` lists, with their limits in the words of `landing.json`. Where only an
/// invite lets anyone in, each plan's button is the sign-up button ("Have an invite?").
pub(super) fn section(ctx: &Ctx, admission: Admission) -> String {
    let invite = Action {
        label: "{sign_up}".into(),
        href: "{sign_up_url}".into(),
        primary: true,
    };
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
            let cta = (if admission.needs_invite() { Some(&invite) } else { plan.cta.as_ref() })
                .filter(|_| admission.takes_sign_ups())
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
    let early = if admission == Admission::WaitingList {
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
