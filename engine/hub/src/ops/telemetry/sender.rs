//! The hourly pass: fold what was counted, make yesterday's report, send what waits, prune.
//! Nothing here is on a request's path; a failure is said in the log and tried at the next pass.
//!
//! - Off (the deploy turned it off, a development build, CI): no report waits, no count is
//!   kept, and nothing is sent, not even to say it is off.
//! - Nothing is sent until [`FIRST_SEND_AFTER`] past the hub's first start.
//! - Only yesterday's report is made: a day the hub was off, or telemetry was, is never made
//!   later. A report not sent within [`WINDOW_DAYS`] is marked too old and never sent.

use std::collections::BTreeSet;
use std::sync::Arc;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::{
    DAY, FIRST_SEND_AFTER, KEEP_REPORTS_DAYS, PASS_EVERY, SEND_TIMEOUT, Status, WINDOW_DAYS,
    day_of, report, store,
};
use crate::{config::HubConfig, ops::audit::Audit, store::Store};

/// What one pass did, for the log and the tests.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Passed {
    pub folded: u64,
    pub made: Option<String>,
    pub sent: Vec<String>,
    pub failed: Vec<String>,
}

/// The client every send uses: no redirect (a report goes where the deploy said, nowhere
/// else), a short timeout, no cookies.
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(SEND_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| error.to_string())
}

/// Start the pass, once a minute after start and then every [`PASS_EVERY`].
pub fn start(config: Arc<HubConfig>, audit: Arc<Audit>) {
    let http = match client() {
        Ok(http) => http,
        Err(why) => {
            eprintln!("devagotchi hub: telemetry: no HTTP client, nothing will be sent: {why}");
            return;
        }
    };
    tokio::spawn(async move {
        let first = tokio::time::Instant::now() + std::time::Duration::from_secs(60);
        let mut ticks = tokio::time::interval_at(first, PASS_EVERY);
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            if let Err(error) = pass(&config, &audit, &http, crate::machines::now_secs()).await {
                eprintln!("devagotchi hub: telemetry: {}", error.message);
            }
        }
    });
}

/// One pass at `now`, as this hub's status says.
pub async fn pass(
    config: &HubConfig,
    audit: &Audit,
    http: &reqwest::Client,
    now: u64,
) -> BridgeResult<Passed> {
    pass_with(super::status(config), config, audit, http, now).await
}

/// One pass at `now` with `status` (a test runs it on, which a development build is not).
pub async fn pass_with(
    status: Status,
    config: &HubConfig,
    audit: &Audit,
    http: &reqwest::Client,
    now: u64,
) -> BridgeResult<Passed> {
    let store = audit.store();
    if status != Status::On {
        audit.telemetry.take();
        store::idle(store).await?;
        return Ok(Passed::default());
    }
    let started = store::started_at(store, now).await?;
    let taken = audit.telemetry.take();
    let folded = match store::fold(store, &taken).await {
        Ok(folded) => folded,
        Err(error) => {
            audit.telemetry.put_back(taken);
            return Err(error);
        }
    };
    let mut passed = Passed {
        folded,
        ..Passed::default()
    };
    let today_start = now - now % DAY;
    let yesterday = day_of(today_start - 1);
    if started < today_start && !store::made(store, &yesterday).await? {
        let report = make(config, store, &yesterday, started, now).await?;
        let body = serde_json::to_string(&report)
            .map_err(|error| BridgeError::new("telemetry", error.to_string()))?;
        if store::keep(store, &yesterday, &report.id, &body, now).await? {
            passed.made = Some(yesterday);
        }
    }
    let oldest = day_of(today_start.saturating_sub(WINDOW_DAYS * DAY));
    let endpoint = super::endpoint(config);
    if let Some(endpoint) = endpoint.as_deref()
        && now >= started + FIRST_SEND_AFTER
    {
        for waiting in store::waiting(store, &oldest).await? {
            let (sent, answer) = send(http, endpoint, &waiting.body).await;
            store::tried(store, &waiting.day, sent, endpoint, &answer, now).await?;
            if sent {
                passed.sent.push(waiting.day);
            } else {
                eprintln!(
                    "devagotchi hub: telemetry: the report of {} was not taken: {answer}",
                    waiting.day
                );
                passed.failed.push(waiting.day);
            }
        }
    }
    store::prune(
        store,
        &day_of(today_start.saturating_sub((WINDOW_DAYS + 1) * DAY)),
        &day_of(today_start.saturating_sub(KEEP_REPORTS_DAYS * DAY)),
    )
    .await?;
    Ok(passed)
}

/// `day`'s report from what is counted, with a new random id.
pub async fn make(
    config: &HubConfig,
    store: &Store,
    day: &str,
    started: u64,
    now: u64,
) -> BridgeResult<report::Report> {
    let made = report::Made {
        counts: store::counts(store, day).await?,
        machines: crate::machines::devices::Devices::new(store.clone())
            .platforms()
            .await?,
    };
    let tools: BTreeSet<String> = report::declared_tools();
    let hub = report::this_hub(config.multi_tenant(), started, now);
    let id = hex::encode(crate::machines::random::<16>());
    Ok(report::make(id, day, hub, &made, &tools))
}

/// Post `body` to `endpoint`: whether it was taken (a 2xx answer), and what was answered.
async fn send(http: &reqwest::Client, endpoint: &str, body: &str) -> (bool, String) {
    let sent = http
        .post(endpoint)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await;
    match sent {
        Ok(answer) => {
            let status = answer.status();
            (status.is_success(), status.to_string())
        }
        Err(error) => (false, without_query(&error.to_string())),
    }
}

/// An error's words without any URL query string it quoted.
fn without_query(text: &str) -> String {
    text.split_whitespace()
        .map(|word| word.split('?').next().unwrap_or(word))
        .collect::<Vec<_>>()
        .join(" ")
}
