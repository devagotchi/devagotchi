//! Accounts: by AI app and by sign-in, who waits, and who ran a command lately.

use super::*;

pub(super) fn accounts(site: &Site, report: &Report) -> String {
    let copy = &site.messages.analytics;
    let columns = &copy.columns;
    let names = &copy.clients;
    let made = |family: &str| -> i64 {
        report
            .clients
            .iter()
            .filter(|(detail, _)| {
                detail == family || (family == "other" && !FAMILIES.contains(&detail.as_str()))
            })
            .map(|(_, n)| n)
            .sum()
    };
    let clients: Vec<Vec<String>> = FAMILIES
        .iter()
        .map(|family| {
            let name = match *family {
                "claude" => &names.claude,
                "chatgpt" => &names.chatgpt,
                "grok" => &names.grok,
                "cursor" => &names.cursor,
                _ => &names.other,
            };
            vec![escape(name), made(family).to_string()]
        })
        .collect();
    let sign_ins = (!report.sign_ins.is_empty()).then(|| {
        let rows: Vec<Vec<String>> = report
            .sign_ins
            .iter()
            .map(|(how, n)| {
                let name = if how == "passkey" {
                    copy.passkey.as_str()
                } else {
                    site.label(how, how)
                };
                vec![escape(name), n.to_string()]
            })
            .collect();
        table(&[&columns.sign_in, &columns.accounts], &rows)
    });
    format!(
        "<section id=\"accounts\" aria-labelledby=\"accounts-title\"><h2 id=\"accounts-title\">{}</h2>\
<p id=\"waiting-now\">{}</p><p id=\"active\">{}</p>{}{}</section>",
        escape(&copy.accounts_title),
        Ctx::new(site)
            .with("n", report.waiting.to_string())
            .inline(&copy.waiting_now),
        Ctx::new(site)
            .with("week", report.active_week.to_string())
            .with("month", report.active_month.to_string())
            .inline(&copy.active),
        part(
            "clients",
            &copy.clients_title,
            Some(table(&[&columns.client, &columns.accounts], &clients)),
            &copy.none
        ),
        part("sign-ins", &copy.sign_ins_title, sign_ins, &copy.none),
    )
}
