use std::sync::{Arc, Mutex};

use tracing_subscriber::layer::SubscriberExt;

use super::*;

/// A writer a test reads back.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Shared {
    fn lines(&self) -> Vec<Value> {
        String::from_utf8(self.0.lock().unwrap().clone())
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

#[tokio::test]
async fn an_event_is_one_json_line_with_the_call_s_request_id() {
    let out = Shared::default();
    let subscriber =
        tracing_subscriber::registry().with(layer_at("broker", out.clone(), level(None)));
    let _default = tracing::subscriber::set_default(subscriber);
    let call = crate::trace::Call::new(false);
    let id = call.request_id().to_string();
    crate::trace::scope(call, async {
        tracing::info!(tool = "run", ms = 12u64, outcome = "ok", "call settled");
        tracing::trace!("never at info");
    })
    .await;
    tracing::warn!(request_id = "r-given", "its own id");
    let lines = out.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    let first = &lines[0];
    for field in ["ts", "level", "target", "process", "request_id", "message"] {
        assert!(first.get(field).is_some(), "{field}: {first}");
    }
    assert_eq!(first["request_id"], id.as_str());
    assert_eq!(first["level"], "info");
    assert_eq!(first["process"], "broker");
    assert_eq!(first["tool"], "run");
    assert_eq!(first["ms"], 12);
    assert_eq!(first["message"], "call settled");
    assert_eq!(lines[1]["request_id"], "r-given");
}

#[test]
fn devagotchi_log_debug_raises_the_level() {
    let out = Shared::default();
    let subscriber =
        tracing_subscriber::registry().with(layer_at("mcp", out.clone(), level(Some("debug"))));
    tracing::subscriber::with_default(subscriber, || {
        tracing::debug!("seen at debug");
        tracing::trace!("not at debug");
    });
    let lines = out.lines();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["level"], "debug");
    // A setting that does not parse is `info`, never silence.
    let out = Shared::default();
    let subscriber =
        tracing_subscriber::registry().with(layer_at("mcp", out.clone(), level(Some("=["))));
    tracing::subscriber::with_default(subscriber, || tracing::info!("seen"));
    assert_eq!(out.lines().len(), 1);
}

/// Level 2: a call at debug logs its own debug lines, and only the product's; the call beside it,
/// and every line outside a call, stay at the level set. Callsites reached first while nothing
/// was at debug still log at debug once a call is.
#[tokio::test]
async fn a_call_at_debug_logs_its_own_debug_lines_alone() {
    let _alone = crate::trace::tests::alone();
    let out = Shared::default();
    let subscriber =
        tracing_subscriber::registry().with(layer_at("hub", out.clone(), level(Some("info"))));
    let _default = tracing::subscriber::set_default(subscriber);
    fn said(what: &str) {
        tracing::debug!(target: "hub", what, "a hub debug line");
        tracing::debug!(target: "hyper::proto", what, "another crate's debug line");
    }
    said("before");
    crate::trace::scope(crate::trace::Call::new(false), async { said("plain") }).await;
    crate::trace::scope(crate::trace::Call::new(true), async { said("debug") }).await;
    let lines = out.lines();
    let whats: Vec<&str> = lines
        .iter()
        .filter_map(|line| line["what"].as_str())
        .collect();
    assert_eq!(whats, ["debug"], "{lines:?}");
    assert_eq!(lines[0]["target"], "hub");
    assert!(lines[0]["request_id"].as_str().is_some());
}

#[test]
fn the_log_is_one_file_a_day_and_keeps_seven() {
    let state = tempfile::tempdir().unwrap();
    let dir = dir(state.path());
    std::fs::create_dir_all(&dir).unwrap();
    for day in 1..=9 {
        std::fs::write(dir.join(format!("broker.2026-01-0{day}.jsonl")), "{}\n").unwrap();
    }
    std::fs::write(dir.join("link.2026-01-01.jsonl"), "{}\n").unwrap();
    let mut file = appender(&dir, "broker").unwrap();
    file.write_all(b"{\"ts\":\"9999-01-01T00:00:00.000Z\"}\n")
        .unwrap();
    file.flush().unwrap();
    let today = &devagotchi_contracts::utc_rfc3339(std::time::SystemTime::now())[..10];
    let kept = files(&dir, "broker");
    assert_eq!(kept.len(), KEEP_FILES, "{kept:?}");
    assert!(
        kept.iter()
            .any(|path| path.ends_with(format!("broker.{today}.jsonl"))),
        "{kept:?}"
    );
    // Another process's log is not this one's to prune.
    assert_eq!(files(&dir, "link").len(), 1);
    assert_eq!(processes(&dir), ["broker", "link"]);
    assert!(size(&dir) > 0);
    // Reading back keeps the window's lines, and a line without `ts`.
    let lines = read(&dir, "broker", "2026-06-01T00:00:00.000Z").unwrap();
    assert!(lines.iter().any(|line| line.contains("9999")), "{lines:?}");
}
