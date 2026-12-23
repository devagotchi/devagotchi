//! What the store measures (`.ai/ops/patterns/measurement.md`, the signals table), once, where the
//! work is done, with OpenTelemetry's names:
//!
//! - every query's time, `db.client.operation.duration` (seconds), by `db.operation.name` and
//!   `db.collection.name` (the table), from sqlx's own timing of each statement (its
//!   `sqlx::query` event, which [`layer`] reads; the statement itself is never kept);
//! - the pool, `db.client.connection.count` by `db.client.connection.state` (`used`, `idle`),
//!   and the time a caller waited for a connection, `db.client.connection.wait_time`;
//! - each transaction run again because it collided with another, `devagotchi.store.retries`,
//!   by `outcome` (`retried`, or `gave_up` when the retries ran out).
//!
//! Nothing is measured until [`install`] is given a meter: a process that exports nothing pays
//! for nothing. No network here: the meter's exporter is the process's.

use std::sync::OnceLock;
use std::time::Duration;

use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Histogram, Meter};
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::{Context, Layer};

/// The target sqlx reports each statement under.
pub const SQLX_TARGET: &str = "sqlx::query";
/// The `db.system.name` of every measurement here.
const SYSTEM: &str = "postgresql";
/// The longest table name kept (Postgres's own limit).
const MOST_NAME: usize = 63;
/// The statements' first words a measurement names; any other is `OTHER`.
const OPERATIONS: [&str; 12] = [
    "SELECT", "INSERT", "UPDATE", "DELETE", "WITH", "BEGIN", "COMMIT", "ROLLBACK", "SET", "LISTEN",
    "NOTIFY", "CREATE",
];

struct Instruments {
    query: Histogram<f64>,
    wait: Histogram<f64>,
    retries: Counter<u64>,
}

static INSTRUMENTS: OnceLock<Instruments> = OnceLock::new();

/// Measure from now on into `meter`. Once per process; a second call does nothing.
pub fn install(meter: &Meter) {
    INSTRUMENTS.get_or_init(|| Instruments {
        query: meter
            .f64_histogram("db.client.operation.duration")
            .with_unit("s")
            .with_description("Each query the store ran, from sqlx's own timing")
            .with_boundaries(vec![
                0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
            ])
            .build(),
        wait: meter
            .f64_histogram("db.client.connection.wait_time")
            .with_unit("s")
            .with_description("How long a caller waited for a connection from the pool")
            .with_boundaries(vec![0.0005, 0.001, 0.005, 0.01, 0.05, 0.1, 0.5, 1.0, 5.0])
            .build(),
        retries: meter
            .u64_counter("devagotchi.store.retries")
            .with_description("Transactions run again because they collided with another")
            .build(),
    });
}

/// Report `store`'s pool (connections used and idle) into `meter`, each time it is read.
pub fn observe_pool(meter: &Meter, store: &crate::Store) {
    let pool = store.pool.clone();
    let _ = meter
        .i64_observable_up_down_counter("db.client.connection.count")
        .with_description("The store's connections, used and idle")
        .with_callback(move |observer| {
            let size = i64::from(pool.size());
            let idle = i64::try_from(pool.num_idle()).unwrap_or(i64::MAX);
            for (state, count) in [("used", size.saturating_sub(idle)), ("idle", idle)] {
                observer.observe(
                    count,
                    &[
                        KeyValue::new("db.system.name", SYSTEM),
                        KeyValue::new("db.client.connection.state", state),
                    ],
                );
            }
        })
        .build();
}

/// A caller waited `waited` for a connection.
pub(crate) fn waited(waited: Duration) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments.wait.record(
            waited.as_secs_f64(),
            &[KeyValue::new("db.system.name", SYSTEM)],
        );
    }
}

/// A transaction collided with another: run again (`retried`) or not (`gave_up`).
pub(crate) fn collided(outcome: &'static str) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments
            .retries
            .add(1, &[KeyValue::new("outcome", outcome)]);
    }
}

/// The layer that times every statement from sqlx's event for it. It takes only
/// [`SQLX_TARGET`]'s events, at every level, so a process's log can leave them out.
pub fn layer<S>() -> impl Layer<S>
where
    S: Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
{
    Queries.with_filter(Targets::new().with_target(SQLX_TARGET, LevelFilter::TRACE))
}

struct Queries;

impl<S: Subscriber> Layer<S> for Queries {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let Some(instruments) = INSTRUMENTS.get() else {
            return;
        };
        let mut seen = Statement::default();
        event.record(&mut seen);
        let Some(seconds) = seen.seconds else {
            return;
        };
        let sql = if seen.statement.trim().is_empty() {
            &seen.summary
        } else {
            &seen.statement
        };
        let (operation, table) = describe(sql);
        let mut attributes = vec![
            KeyValue::new("db.system.name", SYSTEM),
            KeyValue::new("db.operation.name", operation),
        ];
        if let Some(table) = table {
            attributes.push(KeyValue::new("db.collection.name", table));
        }
        instruments.query.record(seconds, &attributes);
    }
}

/// What sqlx says of one statement.
#[derive(Default)]
struct Statement {
    summary: String,
    statement: String,
    seconds: Option<f64>,
}

impl Visit for Statement {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "summary" => self.summary = value.to_string(),
            "db.statement" => self.statement = value.to_string(),
            _ => {}
        }
    }
    fn record_f64(&mut self, field: &Field, value: f64) {
        if field.name() == "elapsed_secs" {
            self.seconds = Some(value);
        }
    }
    fn record_debug(&mut self, _field: &Field, _value: &dyn std::fmt::Debug) {}
}

/// A statement's operation (its first word, one of [`OPERATIONS`] or `OTHER`) and the table it
/// names first (after `FROM`, `INTO` or `UPDATE`, its schema left off), if any: both from the
/// code's own SQL, so a bounded set.
pub fn describe(sql: &str) -> (&'static str, Option<String>) {
    let words: Vec<&str> = sql.split_whitespace().collect();
    let first = words.first().map(|word| word.to_ascii_uppercase());
    let operation = OPERATIONS
        .iter()
        .find(|known| first.as_deref() == Some(**known))
        .copied()
        .unwrap_or("OTHER");
    let after = |keyword: &str| {
        words
            .iter()
            .position(|word| word.eq_ignore_ascii_case(keyword))
            .and_then(|at| words.get(at + 1))
    };
    let named = match operation {
        "INSERT" => after("INTO"),
        "UPDATE" => after("UPDATE"),
        _ => after("FROM"),
    };
    let table = named.and_then(|name| {
        let name = name.rsplit('.').next().unwrap_or(name).trim_matches('"');
        let name: String = name
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect::<String>()
            .to_ascii_lowercase();
        (!name.is_empty()
            && name.len() <= MOST_NAME
            && !name.starts_with(|c: char| c.is_ascii_digit()))
        .then_some(name)
    });
    (operation, table)
}
