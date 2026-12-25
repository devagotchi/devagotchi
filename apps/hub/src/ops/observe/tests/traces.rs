//! A request's trace as the hub keeps it (on the test Postgres): the recorder gathers the request,
//! its MCP call, each statement by its operation and table (never its text), an outside call, a
//! machine's hops and its log lines, scrubbed; a failed request is kept, a quiet one is not; and
//! what decides which are kept.

use std::time::{Duration, Instant};

use crate::engine::store::testing;
use crate::ops::observe::traces::model::{Draft, KeptBecause, SpanKind, keep, sampled};
use crate::ops::observe::traces::{service, store};

#[test]
fn errors_slow_requests_and_the_levels_are_kept_and_the_rest_sampled() {
    let mut draft = Draft::new(0);
    draft.route = Some("/api/v1/machines".into());
    draft.status = 200;
    assert_eq!(keep(&draft, 0.01, false, 0.0, "r-1"), None);
    assert_eq!(
        keep(&draft, 0.01, false, 1.0, "r-1"),
        Some(KeptBecause::Sampled)
    );
    assert_eq!(
        keep(&draft, 1.5, false, 0.0, "r-1"),
        Some(KeptBecause::Slow)
    );
    draft.streams = true;
    assert_eq!(
        keep(&draft, 90.0, false, 0.0, "r-1"),
        None,
        "a stream is long, not slow"
    );
    draft.status = 403;
    draft.code = Some("not_permitted".into());
    assert_eq!(
        keep(&draft, 0.01, false, 0.0, "r-1"),
        Some(KeptBecause::Error)
    );
    draft.advanced = true;
    assert_eq!(
        keep(&draft, 0.01, false, 0.0, "r-1"),
        Some(KeptBecause::Advanced)
    );
    assert_eq!(
        keep(&draft, 0.01, true, 0.0, "r-1"),
        Some(KeptBecause::Debug)
    );
    // The app's own files and the probe: kept only for a failure or a level.
    let mut files = Draft::new(0);
    files.status = 200;
    assert_eq!(keep(&files, 3.0, false, 1.0, "r-2"), None);
    files.status = 404;
    files.code = Some("http_404".into());
    assert_eq!(keep(&files, 0.01, false, 1.0, "r-2"), None);
    // A sample is decided by the id alone, about its share.
    let kept = (0..10_000)
        .filter(|n| sampled(&format!("r-{n:016x}"), 0.1))
        .count();
    assert!((800..1200).contains(&kept), "{kept}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_request_s_spans_statements_hops_and_lines_are_kept_scrubbed() {
    let Some(test) = testing::stores().await.into_iter().next() else {
        return;
    };
    tokio::spawn(service::run(test.store.clone()));
    tokio::time::sleep(Duration::from_millis(50)).await;
    let subscriber = crate::ops::observe::service::registry_with(vec![
        crate::ops::observe::service::recorder_for_tests(),
    ]);
    let _default = tracing::subscriber::set_default(subscriber);
    let _second = tracing::Dispatch::new(tracing_subscriber::registry());
    tracing::callsite::rebuild_interest_cache();

    let id = "r-trace0test0001";
    let root = tracing::info_span!(
        target: "hub",
        "http.request",
        http.request.method = "POST",
        http.route = tracing::field::Empty,
        http.response.status_code = tracing::field::Empty,
        error.code = tracing::field::Empty,
    );
    service::with_draft(&root, |draft| draft.request_id = Some(id.into()));
    root.in_scope(|| {
        service::note("acct_trace_test", Some("t-trace"));
        tracing::info!(target: "hub", token = "ghp_PLANTEDplantedPLANTEDplanted01234567", mail = "sam@example.com", "starting");
        tracing::debug!(
            target: "sqlx::query",
            summary = "SELECT …",
            db.statement = "SELECT secret_column FROM machines_devices WHERE id = $1",
            elapsed_secs = 0.002,
            "query"
        );
        let tool = tracing::info_span!(target: "hub", "mcp.tool", tool = "run", outcome = tracing::field::Empty);
        let started = Instant::now();
        tool.in_scope(|| {
            crate::ops::observe::service::http_client(0.04, "api.example.com", Some(502));
            service::hops(
                started,
                &[
                    devagotchi_contracts::Hop { name: "hub".into(), micros: 9_000 },
                    devagotchi_contracts::Hop { name: "broker".into(), micros: 2_000 },
                    devagotchi_contracts::Hop { name: "link".into(), micros: 7_000 },
                ],
            );
            service::failed();
        });
        tool.record("outcome", "error");
    });
    root.record("http.route", "/mcp");
    root.record("http.response.status_code", 200u64);
    drop(root);

    let mut kept = None;
    for _ in 0..100 {
        if let Some(trace) = store::get(&test.store, id).await.unwrap() {
            kept = Some(trace);
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let trace = kept.expect("the failed MCP call's trace is kept");
    assert_eq!(trace.kept, KeptBecause::Error);
    assert_eq!(trace.route.as_deref(), Some("/mcp"));
    assert_eq!(trace.account.as_deref(), Some("acct_trace_test"));
    let kinds: Vec<SpanKind> = trace.spans.iter().map(|span| span.kind).collect();
    for kind in [
        SpanKind::Request,
        SpanKind::Tool,
        SpanKind::Query,
        SpanKind::Outside,
        SpanKind::Hop,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} in {:#?}", trace.spans);
    }
    let query = trace
        .spans
        .iter()
        .find(|span| span.kind == SpanKind::Query)
        .unwrap();
    assert_eq!(query.name, "SELECT machines_devices");
    let link = trace.spans.iter().find(|span| span.name == "link").unwrap();
    let broker = trace
        .spans
        .iter()
        .find(|span| span.name == "broker")
        .unwrap();
    assert!(link.whole && link.depth < broker.depth && broker.start_us >= link.start_us);
    let text = format!("{trace:?}");
    for secret in ["secret_column", "ghp_PLANTED", "sam@example.com"] {
        assert!(!text.contains(secret), "{secret} kept: {text}");
    }
    assert!(trace.lines.iter().any(|line| line.message == "starting"));
}
