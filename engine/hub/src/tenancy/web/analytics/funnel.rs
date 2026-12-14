//! The funnel: visitors, then the accounts made and how far they got, step to step.

use super::*;

pub(super) fn funnel(site: &Site, funnel: &Funnel, days: i64) -> String {
    let copy = &site.messages.analytics;
    let steps = &copy.steps;
    let columns = &copy.columns;
    let never = &site.messages.operator.never;
    let counts = [
        (&steps.visitors, funnel.visitors),
        (&steps.made, funnel.made),
        (&steps.secured, funnel.secured),
        (&steps.admitted, funnel.admitted),
        (&steps.machine, funnel.machine),
        (&steps.operation, funnel.operation),
    ];
    let most = counts.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1);
    let mut before: Option<i64> = None;
    let rows: String = counts
        .iter()
        .map(|(name, count)| {
            let rate = match before {
                Some(before) if before > 0 => share(*count, before),
                _ => never.clone(),
            };
            before = Some(*count);
            format!(
                "<tr><th scope=\"row\">{}</th><td class=\"n\">{count}</td><td class=\"n\">{}</td>\
<td><svg class=\"meter\" viewBox=\"0 0 100 10\" preserveAspectRatio=\"none\" aria-hidden=\"true\">\
<rect class=\"track\" width=\"100\" height=\"10\"/><rect class=\"fill\" width=\"{:.1}\" height=\"10\"/></svg></td></tr>",
                escape(name),
                escape(&rate),
                *count as f64 * 100.0 / most as f64,
            )
        })
        .collect();
    format!(
        "<section id=\"funnel\" aria-labelledby=\"funnel-title\"><h2 id=\"funnel-title\">{}</h2>\
<p class=\"meta\">{}</p><table class=\"funnel\"><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th>\
<th scope=\"col\">{}</th><th scope=\"col\"><span class=\"visually-hidden\">{}</span></th></tr></thead>\
<tbody>{rows}</tbody></table></section>",
        escape(&copy.funnel_title),
        Ctx::new(site)
            .with("n", days.to_string())
            .inline(&copy.funnel_intro),
        escape(&columns.step),
        escape(&columns.count),
        escape(&columns.conversion),
        escape(&columns.count),
    )
}
