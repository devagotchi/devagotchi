//! The questions band: each question of `landing.json` `faq` opens on its answer, with the
//! band's note under them.

use super::{Front, pick};
use crate::site::Ctx;

/// The questions `landing.json` asks and answers, each one a disclosure, its answer the one for
/// this front and how a stranger gets in.
pub(super) fn section(ctx: &Ctx, front: Front) -> String {
    let copy = &ctx.site.landing.faq;
    let questions: String = copy
        .questions
        .iter()
        .map(|q| {
            format!(
                "<details><summary>{}</summary><p>{}</p></details>",
                ctx.inline(&q.q),
                pick(ctx, &q.a, front)
                    .map(|a| ctx.inline(a))
                    .unwrap_or_default()
            )
        })
        .collect();
    let meta = if copy.meta.is_empty() {
        String::new()
    } else {
        format!("<p class=\"meta\">{}</p>", ctx.inline(&copy.meta))
    };
    format!(
        "<section class=\"band faq\" id=\"faq\" aria-labelledby=\"faq-title\">\
<h2 id=\"faq-title\">{}</h2>{questions}{meta}</section>",
        ctx.inline(&copy.title)
    )
}
