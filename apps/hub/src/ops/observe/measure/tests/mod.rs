//! The measurements: the hub's own reader turning OpenTelemetry's metrics into minute rows, the
//! histogram arithmetic, an hour rolled up from two processes' minutes and read back with the
//! minutes after it, pruned by age (on the test Postgres), and Health's figures and objectives.

use std::collections::BTreeMap;

use opentelemetry::KeyValue;
use opentelemetry::metrics::MeterProvider;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};

use super::health::service::{Steps, measures, objectives};
use super::model::{Kind, ObjectiveState, Row, quantile, series, under};
use super::service::{Rollups, maintain, merged, range, roll, write};
use crate::engine::store::testing;
use crate::ops::observe::model::{self as names, SECONDS};

fn attributes(pairs: &[(&str, &str)]) -> String {
    let map: BTreeMap<String, String> = pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    series(&map)
}

/// A histogram row of `counts` (one per bucket of [`SECONDS`] and the last over it).
fn histogram(at: i64, metric: &str, pairs: &[(&str, &str)], counts: &[u64]) -> Row {
    let mut buckets = vec![0u64; SECONDS.len() + 1];
    for (index, count) in counts.iter().enumerate() {
        buckets[index] = *count;
    }
    Row {
        at,
        metric: metric.into(),
        series: attributes(pairs),
        kind: Kind::Histogram,
        count: buckets.iter().sum(),
        sum: 0.0,
        bounds: SECONDS.to_vec(),
        buckets,
        value: 0.0,
    }
}

fn level(at: i64, metric: &str, value: f64) -> Row {
    Row {
        at,
        metric: metric.into(),
        series: "{}".into(),
        kind: Kind::Level,
        count: 1,
        sum: value,
        bounds: Vec::new(),
        buckets: Vec::new(),
        value,
    }
}

#[tokio::test]
async fn the_hub_s_own_reader_makes_each_minute_s_measurements_rows() {
    let (rollups, mut received) = Rollups::new();
    let provider = SdkMeterProvider::builder()
        .with_reader(PeriodicReader::builder(rollups).build())
        .build();
    let meter = provider.meter("hub");
    let seconds = meter
        .f64_histogram(names::HTTP_SERVER)
        .with_boundaries(SECONDS.to_vec())
        .build();
    let route = [KeyValue::new("http.route", "/api/v1/ops/installs")];
    for took in [0.004, 0.2, 0.28, 0.4, 2.0] {
        seconds.record(took, &route);
    }
    let errors = meter.u64_counter(names::ERRORS).build();
    errors.add(3, &[KeyValue::new("code", "not_permitted")]);
    let _tasks = meter
        .u64_observable_gauge(names::RUNTIME_TASKS)
        .with_callback(|observer| observer.observe(42, &[]))
        .build();
    provider.force_flush().unwrap();
    let rows = received.try_recv().expect("one collection's rows");
    let histogram = rows
        .iter()
        .find(|row| row.metric == names::HTTP_SERVER)
        .unwrap();
    assert_eq!(histogram.kind, Kind::Histogram);
    assert_eq!(histogram.count, 5);
    assert_eq!(histogram.bounds, SECONDS.to_vec());
    assert_eq!(histogram.series, r#"{"http.route":"/api/v1/ops/installs"}"#);
    assert_eq!(histogram.at % 60, 0, "a row is a minute's");
    assert_eq!(under(&histogram.bounds, &histogram.buckets, 0.3), Some(3));
    let counter = rows.iter().find(|row| row.metric == names::ERRORS).unwrap();
    assert_eq!((counter.kind, counter.value), (Kind::Sum, 3.0));
    let gauge = rows
        .iter()
        .find(|row| row.metric == names::RUNTIME_TASKS)
        .unwrap();
    assert_eq!((gauge.kind, gauge.value), (Kind::Level, 42.0));
    // Delta: the next minute holds only what was measured in it.
    seconds.record(0.01, &route);
    provider.force_flush().unwrap();
    let next = received.try_recv().unwrap();
    let again = next
        .iter()
        .find(|row| row.metric == names::HTTP_SERVER)
        .unwrap();
    assert_eq!(again.count, 1);
    assert!(next.iter().all(|row| row.metric != names::ERRORS));
}

#[test]
fn a_quantile_is_read_within_its_bucket_and_a_share_under_a_bound_is_counted() {
    let bounds = [0.1, 0.5, 1.0];
    assert_eq!(quantile(&bounds, &[0, 0, 0, 0], 0.5), None);
    // 10 under 0.1, 10 between 0.1 and 0.5.
    let buckets = [10, 10, 0, 0];
    assert!((quantile(&bounds, &buckets, 0.5).unwrap() - 0.1).abs() < 1e-9);
    assert!((quantile(&bounds, &buckets, 0.75).unwrap() - 0.3).abs() < 1e-9);
    // Past the highest bound: that bound, never a guess.
    assert_eq!(quantile(&bounds, &[0, 0, 0, 4], 0.99), Some(1.0));
    assert_eq!(under(&bounds, &buckets, 0.5), Some(20));
    assert_eq!(under(&bounds, &buckets, 0.3), None, "only at a bound");
    assert!(SECONDS.contains(&0.3) && SECONDS.contains(&0.5) && SECONDS.contains(&1.0));
}

#[test]
fn a_second_reading_in_a_minute_adds_and_an_hour_adds_every_process_s_minutes() {
    let first = histogram(600, names::MCP_TOOL, &[("tool", "whoami")], &[2]);
    let second = histogram(600, names::MCP_TOOL, &[("tool", "whoami")], &[1, 1]);
    let both = merged(
        vec![first],
        vec![second, level(600, names::RUNTIME_TASKS, 7.0)],
    );
    let tool = both
        .iter()
        .find(|row| row.metric == names::MCP_TOOL)
        .unwrap();
    assert_eq!((tool.count, tool.buckets[0], tool.buckets[1]), (4, 3, 1));
    let hour = roll(
        0,
        &[
            (
                "a".into(),
                histogram(0, names::MCP_TOOL, &[("tool", "whoami")], &[1]),
            ),
            (
                "b".into(),
                histogram(60, names::MCP_TOOL, &[("tool", "whoami")], &[0, 2]),
            ),
            ("a".into(), level(0, names::PROCESS_MEMORY, 100.0)),
            ("b".into(), level(0, names::PROCESS_MEMORY, 50.0)),
            ("a".into(), level(60, names::PROCESS_MEMORY, 120.0)),
        ],
    );
    let tool = hour
        .iter()
        .find(|row| row.metric == names::MCP_TOOL)
        .unwrap();
    assert_eq!((tool.at, tool.count), (0, 3));
    let memory = hour
        .iter()
        .find(|row| row.metric == names::PROCESS_MEMORY)
        .unwrap();
    // Two minutes: 150 (both processes), then 120.
    assert_eq!((memory.count, memory.sum, memory.value), (2, 270.0, 120.0));
}

#[test]
fn health_counts_routes_tools_and_the_objectives_and_their_budgets() {
    let now = 7_200;
    let steps = Steps::before(now, 1, 60);
    let at = steps.first + 60;
    let get = |route: &'static str, status: &'static str| {
        [
            ("http.route", route),
            ("http.request.method", "GET"),
            ("http.response.status_code", status),
        ]
    };
    let rows = vec![
        // 100 reads: 98 under 500 ms, 2 at 1 s.
        histogram(
            at,
            names::HTTP_SERVER,
            &get("/api/v1/ops/installs", "200"),
            &[90, 0, 0, 0, 0, 0, 0, 0, 8, 2],
        ),
        histogram(
            at,
            names::HTTP_SERVER,
            &get("/api/v1/ops/installs", "503"),
            &[1],
        ),
        histogram(at, names::HTTP_SERVER, &get("/healthz", "200"), &[50]),
        histogram(
            at,
            names::MCP_TOOL,
            &[("tool", "whoami"), ("outcome", "ok"), ("via", "hub")],
            &[10],
        ),
        histogram(
            at,
            names::MCP_TOOL,
            &[("tool", "run"), ("outcome", "error"), ("via", "machine")],
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
        ),
        level(at, names::RUNTIME_TASKS, 12.0),
    ];
    let measured = measures(&rows, steps);
    assert_eq!(measured.requests.requests, 151);
    assert_eq!(measured.requests.errors, 1);
    let installs = measured
        .routes
        .iter()
        .find(|route| route.route == "/api/v1/ops/installs")
        .unwrap();
    assert_eq!(
        (installs.traffic.requests, installs.traffic.errors),
        (101, 1)
    );
    assert!(installs.traffic.p99_ms.unwrap() > 500.0);
    let run = measured
        .tools
        .iter()
        .find(|tool| tool.tool == "run")
        .unwrap();
    assert_eq!((run.via.as_str(), run.calls, run.errors), ("machine", 1, 1));
    assert_eq!(measured.timeline.len(), 60);
    assert_eq!(measured.timeline[1].requests, 151);
    assert_eq!(measured.process.tasks, Some(12.0));

    let objectives = objectives(&rows, 0, now - 3600);
    let reads = objectives.iter().find(|o| o.id == "reads").unwrap();
    // The probe is no read; 101 reads, 99 under 500 ms (the 5xx answered fast counts as fast).
    assert_eq!((reads.good, reads.total), (99, 101));
    assert_eq!(reads.state, ObjectiveState::Missed, "{reads:?}");
    assert!(reads.budget_left.unwrap() < 0.0);
    let tools = objectives.iter().find(|o| o.id == "hub_tools").unwrap();
    assert_eq!((tools.good, tools.total), (10, 10));
    assert_eq!(
        tools.state,
        ObjectiveState::TooFew,
        "10 calls cannot judge 99%"
    );
    let machine = objectives.iter().find(|o| o.id == "machine_tools").unwrap();
    assert_eq!(machine.state, ObjectiveState::NotMeasured);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn minutes_are_kept_an_hour_rolled_up_from_every_process_and_old_rows_pruned() {
    for test in testing::stores().await {
        let store = &test.store;
        let hour = 1_800_000_000 - 1_800_000_000 % 3600;
        let tool = &[("tool", "whoami")];
        write(
            store,
            "aaaaaaaa",
            vec![histogram(hour, names::MCP_TOOL, tool, &[1])],
        )
        .await
        .unwrap();
        // The same minute again from the same process adds; another process keeps its own.
        write(
            store,
            "aaaaaaaa",
            vec![histogram(hour, names::MCP_TOOL, tool, &[1])],
        )
        .await
        .unwrap();
        write(
            store,
            "bbbbbbbb",
            vec![histogram(hour + 60, names::MCP_TOOL, tool, &[0, 3])],
        )
        .await
        .unwrap();
        write(
            store,
            "aaaaaaaa",
            vec![histogram(hour + 3600, names::MCP_TOOL, tool, &[5])],
        )
        .await
        .unwrap();
        let (fine, processes) = range(store, hour, hour + 7200, &[names::MCP_TOOL], true, hour)
            .await
            .unwrap();
        assert_eq!(fine.iter().map(|row| row.count).sum::<u64>(), 10);
        assert_eq!(processes, 2);
        // Over, and settled: the first hour is rolled up; the second is not over.
        maintain(store, hour + 3600 + 300).await.unwrap();
        let (mixed, _) = range(store, hour, hour + 7200, &[names::MCP_TOOL], false, hour)
            .await
            .unwrap();
        let first = mixed.iter().find(|row| row.at == hour).unwrap();
        assert_eq!(first.count, 5, "the hour holds both processes' minutes");
        assert!(
            mixed
                .iter()
                .any(|row| row.at == hour + 3600 && row.count == 5)
        );
        assert_eq!(mixed.len(), 2);
        // Rolled once: a second pass leaves it as it is.
        maintain(store, hour + 3600 + 600).await.unwrap();
        let (again, _) = range(store, hour, hour + 3600, &[names::MCP_TOOL], false, hour)
            .await
            .unwrap();
        assert_eq!(again.iter().map(|row| row.count).sum::<u64>(), 5);
        // Past two days the minutes go, past 35 days the hours.
        maintain(store, hour + 3 * 86_400).await.unwrap();
        let (minutes, _) = range(store, hour, hour + 7200, &[names::MCP_TOOL], true, hour)
            .await
            .unwrap();
        assert!(minutes.is_empty());
        maintain(store, hour + 40 * 86_400).await.unwrap();
        let (hours, _) = range(store, hour, hour + 7200, &[names::MCP_TOOL], false, hour)
            .await
            .unwrap();
        assert!(hours.is_empty(), "{hours:?}");
    }
}
