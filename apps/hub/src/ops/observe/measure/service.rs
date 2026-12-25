//! The hub's in-process reader of its own OpenTelemetry metrics ([`Rollups`], read by a periodic
//! reader every minute with delta temporality, whether or not anything is exported), the task that
//! keeps what it reads as minute rows ([`run`]), rolls each hour up once it is over and prunes both
//! by age ([`maintain`]), and the rows of a range as Health reads them ([`range`]).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use devagotchi_contracts::BridgeResult;
use opentelemetry::KeyValue;
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::metrics::Temporality;
use opentelemetry_sdk::metrics::data::{AggregatedMetrics, MetricData, ResourceMetrics};
use opentelemetry_sdk::metrics::exporter::PushMetricExporter;
use tokio::sync::mpsc;

use super::model::{HOURS_KEPT, Kind, MINUTES_KEPT, Row, SETTLE, series};
use super::store;
use crate::engine::store::{Store, transaction};

/// The batches waiting to be written: an hour's worth, past which a batch is dropped and counted.
pub const QUEUE: usize = 60;
/// How often the hours are rolled up and the old rows pruned.
pub const MAINTAIN_EVERY: Duration = Duration::from_secs(300);
/// The most hours one pass rolls up.
const MOST_HOURS: usize = 72;

/// The reader's end: each collection's rows, sent to [`run`]'s queue.
#[derive(Debug, Clone)]
pub struct Rollups {
    queue: mpsc::Sender<Vec<Row>>,
}

/// Minutes dropped since start because the queue was full (the store was slow or away).
static DROPPED: AtomicU64 = AtomicU64::new(0);

impl Rollups {
    /// A reader's end, and the queue [`run`] writes from.
    pub fn new() -> (Self, mpsc::Receiver<Vec<Row>>) {
        let (queue, received) = mpsc::channel(QUEUE);
        (Self { queue }, received)
    }
}

/// Minutes dropped since start because the queue was full.
pub fn dropped() -> u64 {
    DROPPED.load(Ordering::Relaxed)
}

impl PushMetricExporter for Rollups {
    async fn export(&self, metrics: &ResourceMetrics) -> OTelSdkResult {
        let rows = rows_of(metrics);
        if !rows.is_empty() && self.queue.try_send(rows).is_err() {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    fn force_flush(&self) -> OTelSdkResult {
        Ok(())
    }

    fn shutdown_with_timeout(&self, _timeout: Duration) -> OTelSdkResult {
        Ok(())
    }

    fn temporality(&self) -> Temporality {
        Temporality::Delta
    }
}

/// A number OpenTelemetry measured, as a row keeps it.
trait Number: Copy {
    fn float(self) -> f64;
}

impl Number for f64 {
    fn float(self) -> f64 {
        self
    }
}

impl Number for u64 {
    fn float(self) -> f64 {
        self as f64
    }
}

impl Number for i64 {
    fn float(self) -> f64 {
        self as f64
    }
}

fn minute_of(time: SystemTime) -> i64 {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or_default();
    crate::engine::store::secs(secs - secs % 60)
}

fn attributes<'a>(pairs: impl Iterator<Item = &'a KeyValue>) -> String {
    let attributes: BTreeMap<String, String> = pairs
        .map(|pair| {
            (
                pair.key.as_str().to_string(),
                pair.value.as_str().into_owned(),
            )
        })
        .collect();
    series(&attributes)
}

/// One collection's rows: a histogram's or a counter's points with something measured, every
/// level's.
pub fn rows_of(metrics: &ResourceMetrics) -> Vec<Row> {
    let mut rows = Vec::new();
    for scope in metrics.scope_metrics() {
        for metric in scope.metrics() {
            let name = metric.name();
            match metric.data() {
                AggregatedMetrics::F64(data) => rows_from(name, data, &mut rows),
                AggregatedMetrics::U64(data) => rows_from(name, data, &mut rows),
                AggregatedMetrics::I64(data) => rows_from(name, data, &mut rows),
            }
        }
    }
    rows
}

fn rows_from<T: Number>(metric: &str, data: &MetricData<T>, rows: &mut Vec<Row>) {
    let row = |at, series, kind| Row {
        at,
        metric: metric.to_string(),
        series,
        kind,
        count: 0,
        sum: 0.0,
        bounds: Vec::new(),
        buckets: Vec::new(),
        value: 0.0,
    };
    match data {
        MetricData::Histogram(histogram) => {
            let at = minute_of(histogram.time());
            for point in histogram.data_points().filter(|point| point.count() > 0) {
                rows.push(Row {
                    count: point.count(),
                    sum: point.sum().float(),
                    bounds: point.bounds().collect(),
                    buckets: point.bucket_counts().collect(),
                    ..row(at, attributes(point.attributes()), Kind::Histogram)
                });
            }
        }
        MetricData::Sum(sum) => {
            let at = minute_of(sum.time());
            let kind = if sum.is_monotonic() {
                Kind::Sum
            } else {
                Kind::Level
            };
            for point in sum.data_points() {
                let value = point.value().float();
                if kind == Kind::Sum && value == 0.0 {
                    continue;
                }
                rows.push(Row {
                    value,
                    count: 1,
                    sum: value,
                    ..row(at, attributes(point.attributes()), kind)
                });
            }
        }
        MetricData::Gauge(gauge) => {
            let at = minute_of(gauge.time());
            for point in gauge.data_points() {
                let value = point.value().float();
                rows.push(Row {
                    value,
                    count: 1,
                    sum: value,
                    ..row(at, attributes(point.attributes()), Kind::Level)
                });
            }
        }
        MetricData::ExponentialHistogram(_) => {}
    }
}

/// `new` added to what is already kept for the same minute and series (`kept`): a second
/// collection in one minute (at shutdown, or a minute the reader ran late) adds to the first; a
/// level is the newer reading.
pub fn merged(kept: Vec<Row>, new: Vec<Row>) -> Vec<Row> {
    let mut all: BTreeMap<(i64, String, String), Row> = kept
        .into_iter()
        .map(|row| ((row.at, row.metric.clone(), row.series.clone()), row))
        .collect();
    for row in new {
        let key = (row.at, row.metric.clone(), row.series.clone());
        match all.get_mut(&key) {
            Some(kept) if kept.kind == Kind::Level || row.kind == Kind::Level => *kept = row,
            Some(kept) => kept.add(&row),
            None => {
                all.insert(key, row);
            }
        }
    }
    all.into_values().collect()
}

/// An hour's minutes, every process's, as its hour rows: histograms and counters added up; a
/// level summed across the processes at each minute, then those minutes' sum in `sum`, how many in
/// `count`, and the last in `value`.
pub fn roll(hour: i64, minutes: &[(String, Row)]) -> Vec<Row> {
    let mut hours: BTreeMap<(String, String), Row> = BTreeMap::new();
    let mut levels: BTreeMap<(String, String), BTreeMap<i64, f64>> = BTreeMap::new();
    for (_, row) in minutes {
        let key = (row.metric.clone(), row.series.clone());
        if row.kind == Kind::Level {
            *levels.entry(key).or_default().entry(row.at).or_default() += row.value;
            continue;
        }
        match hours.get_mut(&key) {
            Some(kept) => kept.add(row),
            None => {
                hours.insert(
                    key,
                    Row {
                        at: hour,
                        ..row.clone()
                    },
                );
            }
        }
    }
    for ((metric, series), by_minute) in levels {
        hours.insert(
            (metric.clone(), series.clone()),
            Row {
                at: hour,
                metric,
                series,
                kind: Kind::Level,
                count: by_minute.len() as u64,
                sum: by_minute.values().sum(),
                bounds: Vec::new(),
                buckets: Vec::new(),
                value: by_minute.values().last().copied().unwrap_or_default(),
            },
        );
    }
    hours.into_values().collect()
}

/// The task that keeps what the reader collects, as `process`'s minute rows, and every
/// [`MAINTAIN_EVERY`] rolls the hours up and prunes. A write that fails is said in the log; the hub
/// goes on.
pub async fn run(store: Store, process: String, mut received: mpsc::Receiver<Vec<Row>>) {
    let mut every = tokio::time::interval(MAINTAIN_EVERY);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            batch = received.recv() => {
                let Some(batch) = batch else { break };
                if let Err(error) = write(&store, &process, batch).await {
                    tracing::warn!(target: "hub", code = %error.code, "measurements: a minute not kept: {}", error.message);
                }
            }
            _ = every.tick() => {
                if let Err(error) = maintain(&store, crate::engine::store::secs(crate::engine::system::now_secs())).await {
                    tracing::warn!(target: "hub", code = %error.code, "measurements: rolling up: {}", error.message);
                }
            }
        }
    }
}

/// Keep `rows` as `process`'s, added to what it kept for the same minutes.
pub async fn write(store: &Store, process: &str, rows: Vec<Row>) -> BridgeResult<()> {
    let mut by_minute: BTreeMap<i64, Vec<Row>> = BTreeMap::new();
    for row in rows {
        by_minute.entry(row.at).or_default().push(row);
    }
    transaction!(store, |connection| {
        for (minute, rows) in &by_minute {
            let kept = store::minute_of(connection, *minute, process).await?;
            store::put_minutes(connection, process, &merged(kept, rows.clone())).await?;
        }
        Ok(())
    })
}

/// Roll up every hour over by `now` not yet rolled (from the first minute kept), then prune minute
/// and hour rows past their age.
pub async fn maintain(store: &Store, now: i64) -> BridgeResult<()> {
    transaction!(store, |connection| {
        let last = store::last_hour(connection).await?;
        let first = store::first_minute(connection).await?;
        let from = match (last, first) {
            (Some(last), Some(first)) => (last + 3600).max(first - first.rem_euclid(3600)),
            (None, Some(first)) => first - first.rem_euclid(3600),
            (_, None) => now,
        };
        let mut hour = from;
        let mut rolled = 0;
        while hour + 3600 + SETTLE <= now && rolled < MOST_HOURS {
            let minutes = store::minutes(connection, hour, hour + 3600, &[]).await?;
            store::put_hours(connection, &roll(hour, &minutes)).await?;
            hour += 3600;
            rolled += 1;
        }
        store::prune(connection, now - MINUTES_KEPT, now - HOURS_KEPT).await?;
        Ok(())
    })
}

/// The rows of `metrics` from `from` to `to` (Unix seconds): minute rows alone when `fine` (a range
/// within the minutes kept), else hour rows for the hours rolled up and minute rows after them; every process's minute rows added up at each
/// minute (a level's too: its `value` and `sum` the processes' added, `count` the one minute). And
/// how many processes measured since `recent`.
pub async fn range(
    store: &Store,
    from: i64,
    to: i64,
    metrics: &[&str],
    fine: bool,
    recent: i64,
) -> BridgeResult<(Vec<Row>, usize)> {
    transaction!(store, |connection| {
        let rolled = if fine {
            None
        } else {
            store::last_hour(connection).await?.map(|hour| hour + 3600)
        };
        let cut = rolled.unwrap_or(from).clamp(from, to);
        let mut rows = if cut > from {
            store::hours(connection, from, cut, metrics).await?
        } else {
            Vec::new()
        };
        let minutes = store::minutes(connection, cut, to, metrics).await?;
        let processes: std::collections::BTreeSet<&str> = minutes
            .iter()
            .filter(|(_, row)| row.at >= recent)
            .map(|(process, _)| process.as_str())
            .collect();
        let count = processes.len();
        let mut at_minute: BTreeMap<(i64, String, String), Row> = BTreeMap::new();
        for (_, row) in minutes {
            let key = (row.at, row.metric.clone(), row.series.clone());
            match at_minute.get_mut(&key) {
                // The processes' levels at one minute add up; it is still one minute.
                Some(kept) if kept.kind == Kind::Level => {
                    kept.value += row.value;
                    kept.sum += row.value;
                }
                Some(kept) => kept.add(&row),
                None => {
                    at_minute.insert(key, row);
                }
            }
        }
        rows.extend(at_minute.into_values());
        Ok((rows, count))
    })
}

/// An id for this process's rows: 16 hex digits from its process id and the moment it started,
/// tied to nothing else.
pub fn process_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.subsec_nanos() ^ (since.as_secs() as u32))
        .unwrap_or_default();
    format!("{:08x}{nanos:08x}", std::process::id())
}
