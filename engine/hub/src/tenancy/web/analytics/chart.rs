//! The traffic chart: visitors and page views a day, as an inline SVG, with its legend.

use super::*;

/// A step of `max` that a few round lines divide, and the top of the scale.
pub(super) fn scale(max: i64) -> (i64, i64) {
    if max <= 0 {
        return (1, 4);
    }
    let raw = max as f64 / 4.0;
    let magnitude = 10f64.powf(raw.log10().floor());
    let nice = match raw / magnitude {
        n if n <= 1.0 => 1.0,
        n if n <= 2.0 => 2.0,
        n if n <= 5.0 => 5.0,
        _ => 10.0,
    };
    let step = ((nice * magnitude).round() as i64).max(1);
    (step, (max + step - 1) / step * step)
}

/// A bar from `base` up to `top`, its upper corners rounded.
pub(super) fn bar(x: f64, width: f64, top: f64, base: f64) -> String {
    let r = 2f64.min(width / 2.0).min(base - top);
    format!(
        "M{x:.1} {base:.1}V{:.1}Q{x:.1} {top:.1} {:.1} {top:.1}H{:.1}Q{:.1} {top:.1} {:.1} {:.1}V{base:.1}Z",
        top + r,
        x + r,
        x + width - r,
        x + width,
        x + width,
        top + r,
    )
}

/// Visitors and page views per day: page views as pale bars, the day's visitors as the
/// solid part of each (a visitor views at least one page), one scale, a tooltip per day.
pub(super) fn chart(site: &Site, report: &Report, days: i64) -> String {
    const W: f64 = 720.0;
    const H: f64 = 220.0;
    const LEFT: f64 = 44.0;
    const RIGHT: f64 = 8.0;
    const TOP: f64 = 10.0;
    const BOTTOM: f64 = 26.0;
    let copy = &site.messages.analytics;
    let max = report
        .days
        .iter()
        .map(|(_, views, _)| *views)
        .max()
        .unwrap_or(0);
    let (step, top) = scale(max);
    let plot_w = W - LEFT - RIGHT;
    let plot_h = H - TOP - BOTTOM;
    let base = TOP + plot_h;
    let y = |value: i64| base - value as f64 / top as f64 * plot_h;
    let slot = plot_w / report.days.len().max(1) as f64;
    let gap = if slot > 6.0 { 2.0 } else { 1.0 };
    let width = (slot - gap).max(1.0);
    let mut grid = String::new();
    let mut value = 0;
    while value <= top {
        grid.push_str(&format!(
            "<line class=\"grid\" x1=\"{LEFT}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\"/>\
<text class=\"tick\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{value}</text>",
            W - RIGHT,
            LEFT - 6.0,
            y(value) + 4.0,
            y = y(value),
        ));
        value += step;
    }
    let mut marks = String::new();
    for (i, (day, views, visitors)) in report.days.iter().enumerate() {
        let x = LEFT + i as f64 * slot + gap / 2.0;
        let tip = Ctx::new(site)
            .with("day", iso_day(*day))
            .with("views", views.to_string())
            .with("visitors", visitors.to_string())
            .plain(&copy.chart_day);
        let mut shapes = String::new();
        if *views > 0 {
            shapes.push_str(&format!(
                "<path class=\"views\" d=\"{}\"/>",
                bar(x, width, y(*views), base)
            ));
        }
        if *visitors > 0 {
            shapes.push_str(&format!(
                "<path class=\"visitors\" d=\"{}\"/>",
                bar(x, width, y(*visitors), base)
            ));
        }
        marks.push_str(&format!(
            "<g class=\"day\"><title>{}</title>{shapes}<rect class=\"hit\" x=\"{:.1}\" y=\"{TOP}\" width=\"{slot:.1}\" height=\"{plot_h:.1}\"/></g>",
            escape(&tip),
            x - gap / 2.0,
        ));
    }
    let (first, last) = (
        report
            .days
            .first()
            .map(|d| iso_day(d.0))
            .unwrap_or_default(),
        report.days.last().map(|d| iso_day(d.0)).unwrap_or_default(),
    );
    let (views, visitors): (i64, i64) = report
        .days
        .iter()
        .fold((0, 0), |(a, b), (_, v, u)| (a + v, b + u));
    let summary = Ctx::new(site)
        .with("views", views.to_string())
        .with("visitors", visitors.to_string())
        .with("n", days.to_string())
        .plain(&copy.chart_summary);
    format!(
        "<figure class=\"chart\"><svg viewBox=\"0 0 {W} {H}\" role=\"img\" aria-labelledby=\"chart-title chart-desc\">\
<title id=\"chart-title\">{}</title><desc id=\"chart-desc\">{}</desc>{grid}\
<line class=\"axis\" x1=\"{LEFT}\" x2=\"{:.1}\" y1=\"{base:.1}\" y2=\"{base:.1}\"/>{marks}\
<text class=\"tick\" x=\"{LEFT}\" y=\"{:.1}\">{first}</text>\
<text class=\"tick\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{last}</text></svg>\
<figcaption class=\"legend\">{} {}</figcaption></figure>",
        escape(&copy.chart_title),
        escape(&summary),
        W - RIGHT,
        H - 8.0,
        W - RIGHT,
        H - 8.0,
        key("views", &copy.columns.views),
        key("visitors", &copy.columns.visitors),
    )
}

/// A legend entry: the series' swatch and its name.
fn key(class: &str, name: &str) -> String {
    format!(
        "<span class=\"key\"><svg class=\"swatch\" viewBox=\"0 0 12 12\" aria-hidden=\"true\">\
<rect class=\"{class}\" width=\"12\" height=\"12\" rx=\"2\"/></svg>{}</span>",
        escape(name)
    )
}
