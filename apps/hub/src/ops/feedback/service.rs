//! The one owner of what a feedback draft says: where it goes, and the summary a person reads
//! and edits. The summary is made of what the hub already keeps: its build, the platforms of the
//! person's own machines, and their own lines on the audit chain for the last [`DAYS`] days,
//! counted by tool. A tool the hub does not serve is left out, so nothing a caller typed reaches it.

use std::collections::BTreeMap;

use devagotchi_contracts::BridgeResult;
use sqlx::Row;

use super::model::{FeedbackDraft, FeedbackKind, PAGE_PATH, kind_of};
use crate::engine::config::HubConfig;
use crate::engine::store::{Store, transaction};

/// The days of the person's own calls the summary counts.
pub const DAYS: u64 = 7;

/// Where feedback goes: the address the owner set on `/admin`, else the site's issues page.
pub fn address(config: &HubConfig) -> Option<String> {
    let set = config.live().feedback_address;
    if !set.trim().is_empty() {
        return Some(set.trim().to_string());
    }
    config
        .site()
        .link("issues")
        .map(|issues| format!("{}/new", issues.trim_end_matches('/')))
}

/// The person's calls since `since` (RFC 3339), by tool: how many, and how many did not end ok.
pub async fn own_calls(
    store: &Store,
    subject: &str,
    since: &str,
) -> BridgeResult<BTreeMap<String, (u64, u64)>> {
    transaction!(store, |connection| {
        let rows = sqlx::query(
            "SELECT tool, COUNT(*) AS calls,
               COUNT(*) FILTER (WHERE outcome NOT IN ('ok', 'needs_input', 'answered')) AS failed
             FROM audit_entries WHERE subject = $1 AND at >= $2 GROUP BY tool",
        )
        .bind(subject)
        .bind(since)
        .fetch_all(&mut *connection)
        .await?;
        let mut calls = BTreeMap::new();
        for row in rows {
            let (all, failed): (i64, i64) = (row.try_get("calls")?, row.try_get("failed")?);
            calls.insert(
                row.try_get("tool")?,
                (all.max(0) as u64, failed.max(0) as u64),
            );
        }
        Ok(calls)
    })
}

/// The summary's text, from what the hub keeps.
pub fn summary(
    hub: &str,
    machines: &BTreeMap<String, u64>,
    calls: &BTreeMap<String, (u64, u64)>,
    served: &std::collections::BTreeSet<String>,
) -> String {
    let machines = if machines.is_empty() {
        "none".to_string()
    } else {
        machines
            .iter()
            .map(|(platform, count)| format!("{count} {platform}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut calls: Vec<_> = calls
        .iter()
        .filter(|(tool, _)| served.contains(tool.as_str()))
        .collect();
    calls.sort_by(|a, b| b.1.0.cmp(&a.1.0).then_with(|| a.0.cmp(b.0)));
    let calls = if calls.is_empty() {
        "none".to_string()
    } else {
        calls
            .iter()
            .map(|(tool, (all, failed))| match failed {
                0 => format!("{tool} {all}"),
                _ => format!("{tool} {all} ({failed} failed)"),
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!("Hub: {hub}\nMachines: {machines}\nMy calls in the last {DAYS} days: {calls}")
}

/// The draft for `subject`, at `now`.
pub async fn draft(
    config: &HubConfig,
    store: &Store,
    devices: &crate::machines::devices::Devices,
    subject: &str,
    now: std::time::SystemTime,
) -> BridgeResult<FeedbackDraft> {
    let since = devagotchi_contracts::utc_rfc3339(
        now - std::time::Duration::from_secs(DAYS * crate::ops::telemetry::DAY),
    );
    let calls = own_calls(store, subject, &since).await?;
    let machines = devices.platforms_of(subject).await?;
    let hub = format!(
        "{} on {}-{}, {}",
        crate::ops::diagnostics::BUILD,
        std::env::consts::OS,
        std::env::consts::ARCH,
        if config.hosting().is_hosted() {
            "hosted"
        } else {
            "self-hosted"
        }
    );
    let address = address(config);
    let kind = address.as_deref().map_or(FeedbackKind::Web, kind_of);
    Ok(FeedbackDraft {
        address,
        kind,
        title: format!("Feedback on {}", config.site().name()),
        summary: summary(
            &hub,
            &machines,
            &calls,
            &crate::ops::telemetry::model::declared_tools(),
        ),
        link: format!("{}{PAGE_PATH}", config.public_url.trim_end_matches('/')),
    })
}
