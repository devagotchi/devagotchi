//! Errors recorded where they happen ([`record`]: the request layer for a refused or failed HTTP
//! request, the MCP dispatcher for a tool call that answered an error), written by one task
//! ([`run`]), and read back over a range ([`answer`]) with each row's request id shown only where
//! the reader may open its account's requests.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use devagotchi_contracts::BridgeResult;
use tokio::sync::mpsc;

use super::model::{
    CodeCount, ErrorPoint, ErrorRecord, ErrorRow, ErrorsAnswer, KEPT_FOR_MS, MOST_KEPT, MOST_ROWS,
    MOST_SERIES, OTHER,
};
use super::store::{self, Kept};
use crate::engine::store::Store;

static QUEUE: OnceLock<mpsc::Sender<ErrorRecord>> = OnceLock::new();
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Keep `error` (written within a second, by [`run`]); dropped and counted when the queue is full.
pub fn record(error: ErrorRecord) {
    if let Some(queue) = QUEUE.get()
        && queue.try_send(error).is_err()
    {
        DROPPED.fetch_add(1, Ordering::Relaxed);
    }
}

/// Errors dropped since start because the queue was full.
pub fn dropped() -> u64 {
    DROPPED.load(Ordering::Relaxed)
}

/// Write recorded errors to `store` in batches, and every 10 minutes prune those past 14 days and
/// the oldest past 200,000, for as long as the hub runs.
pub async fn run(store: Store) {
    let (queue, mut received) = mpsc::channel(4096);
    if QUEUE.set(queue).is_err() {
        return;
    }
    let mut every = tokio::time::interval(Duration::from_secs(600));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            first = received.recv() => {
                let Some(first) = first else { break };
                let mut batch = vec![first];
                let until = tokio::time::Instant::now() + Duration::from_millis(500);
                while batch.len() < 500 {
                    match tokio::time::timeout_at(until, received.recv()).await {
                        Ok(Some(error)) => batch.push(error),
                        _ => break,
                    }
                }
                if let Err(error) = store::put(&store, &batch).await {
                    tracing::warn!(target: "hub", code = %error.code, "errors: {} not kept: {}", batch.len(), error.message);
                }
            }
            _ = every.tick() => {
                let now = crate::engine::system::now_secs() * 1000;
                if let Err(error) = store::prune(&store, now.saturating_sub(KEPT_FOR_MS), MOST_KEPT).await {
                    tracing::warn!(target: "hub", code = %error.code, "errors: pruning: {}", error.message);
                }
            }
        }
    }
}

fn utc_ms(at_ms: u64) -> String {
    devagotchi_contracts::utc_rfc3339(std::time::UNIX_EPOCH + Duration::from_millis(at_ms))
}

fn number(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// The errors of the `hours` before `now_ms` in steps of `step_ms`, or (with `request`) every error
/// of that request; `opens` says whether the reader may open an account's requests.
pub async fn answer(
    store_of: &Store,
    hours: u32,
    step_ms: u64,
    now_ms: u64,
    request: Option<&str>,
    opens: impl Fn(Option<&str>) -> bool,
) -> BridgeResult<ErrorsAnswer> {
    let count = (u64::from(hours) * 3_600_000 / step_ms).max(1);
    let last = now_ms - now_ms % step_ms;
    let first = last - (count - 1) * step_ms;
    let codes = store::codes(store_of, first).await?;
    let mut by_code: BTreeMap<String, u64> = BTreeMap::new();
    let mut codes: Vec<CodeCount> = codes
        .into_iter()
        .map(|(code, domain, surface, n, last)| {
            *by_code.entry(code.clone()).or_default() += n;
            CodeCount {
                code,
                domain,
                surface,
                count: number(n),
                last_at: utc_ms(last),
            }
        })
        .collect();
    codes.sort_by(|a, b| b.count.cmp(&a.count).then(a.code.cmp(&b.code)));
    let mut ranked: Vec<(String, u64)> = by_code.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let total: u64 = ranked.iter().map(|(_, n)| n).sum();
    let mut series: Vec<String> = ranked
        .iter()
        .take(MOST_SERIES)
        .map(|(code, _)| code.clone())
        .collect();
    if ranked.len() > MOST_SERIES {
        series.push(OTHER.into());
    }
    let mut points: Vec<ErrorPoint> = (0..count)
        .map(|index| ErrorPoint {
            at: utc_ms(first + index * step_ms),
            counts: vec![0; series.len()],
        })
        .collect();
    for (step, code, n) in store::steps(store_of, first, step_ms).await? {
        let Some(point) = usize::try_from(step).ok().and_then(|at| points.get_mut(at)) else {
            continue;
        };
        let at = series
            .iter()
            .position(|named| *named == code)
            .or_else(|| series.iter().position(|named| named == OTHER));
        if let Some(at) = at {
            point.counts[at] += number(n);
        }
    }
    let rows = store::newest(store_of, first, request, MOST_ROWS).await?;
    let failures = number(store::failures(store_of, first).await?);
    let mut withheld = 0;
    let rows = rows
        .into_iter()
        .filter_map(|kept: Kept| {
            let open = opens(kept.account.as_deref());
            if !open {
                withheld += 1;
                // A search by request id finds only what the reader may open.
                if request.is_some() {
                    return None;
                }
            }
            Some(ErrorRow {
                at: utc_ms(kept.at_ms),
                request_id: open.then_some(kept.request_id),
                surface: kept.surface,
                place: kept.place,
                code: kept.code,
                domain: kept.domain,
                status: kept.status,
                account: kept.account.filter(|_| open),
                opens: open,
            })
        })
        .collect();
    Ok(ErrorsAnswer {
        hours,
        step_seconds: u32::try_from(step_ms / 1000).unwrap_or(u32::MAX),
        total: number(total),
        failures,
        codes,
        series,
        points,
        rows,
        withheld: if request.is_some() { 0 } else { withheld },
        request: request.map(str::to_string),
        kept_days: u32::try_from(KEPT_FOR_MS / 86_400_000).unwrap_or(14),
    })
}
