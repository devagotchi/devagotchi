//! Traffic: the chart, then the top pages, referrers, campaigns and devices.

use super::chart::chart;
use super::*;

pub(super) fn traffic(site: &Site, report: &Report, days: i64) -> String {
    let copy = &site.messages.analytics;
    let columns = &copy.columns;
    let none = &copy.none;
    let daily: Vec<Vec<String>> = report
        .days
        .iter()
        .rev()
        .map(|(day, views, visitors)| vec![iso_day(*day), views.to_string(), visitors.to_string()])
        .collect();
    let numbers = format!(
        "<details><summary>{}</summary>{}</details>",
        escape(&copy.table_summary),
        table(&[&columns.day, &columns.views, &columns.visitors], &daily)
    );
    let head = [&columns.page[..], &columns.views, &columns.visitors];
    let pages = (!report.pages.is_empty()).then(|| {
        table(
            &head,
            &counted(&report.pages, |path| {
                format!("<code>{}</code>", escape(path))
            }),
        )
    });
    let head = [&columns.referrer[..], &columns.views, &columns.visitors];
    let referrers =
        (!report.referrers.is_empty()).then(|| table(&head, &counted(&report.referrers, escape)));
    let campaigns = (!report.campaigns.is_empty()).then(|| {
        let rows: Vec<Vec<String>> = report
            .campaigns
            .iter()
            .map(|row| {
                let mut parts = row.item.splitn(3, '|').map(escape);
                vec![
                    parts.next().unwrap_or_default(),
                    parts.next().unwrap_or_default(),
                    parts.next().unwrap_or_default(),
                    row.views.to_string(),
                    row.visitors.to_string(),
                ]
            })
            .collect();
        format!(
            "<div class=\"wide\">{}</div>",
            table(
                &[
                    &columns.source,
                    &columns.medium,
                    &columns.campaign,
                    &columns.views,
                    &columns.visitors
                ],
                &rows
            )
        )
    });
    let total: i64 = report.devices.iter().map(|row| row.views).sum();
    let devices = (!report.devices.is_empty()).then(|| {
        let names = &copy.devices;
        let rows: Vec<Vec<String>> = DEVICES
            .iter()
            .map(|device| {
                let views = report
                    .devices
                    .iter()
                    .find(|row| row.item == *device)
                    .map(|row| row.views)
                    .unwrap_or(0);
                let name = match *device {
                    "mobile" => &names.mobile,
                    "tablet" => &names.tablet,
                    _ => &names.desktop,
                };
                vec![escape(name), views.to_string(), share(views, total)]
            })
            .collect();
        table(&[&columns.device, &columns.views, &columns.share], &rows)
    });
    format!(
        "<section id=\"traffic\" aria-labelledby=\"traffic-title\"><h2 id=\"traffic-title\">{}</h2>{}{numbers}{}{}{}{}</section>",
        escape(&copy.traffic_title),
        chart(site, report, days),
        part("pages", &copy.pages_title, pages, none),
        part("referrers", &copy.referrers_title, referrers, none),
        part("campaigns", &copy.campaigns_title, campaigns, none),
        part("devices", &copy.devices_title, devices, none),
    )
}
