//! Each process's log as JSON lines (dev build and diagnostics spec, section 3): one object per
//! event with stable field names (`ts`, `level`, `target`, `process`, `request_id`, then the
//! event's own fields: `machine`, `tool`, `ms`, `outcome`, `message`), in
//! `<state>/logs/<process>.<YYYY-MM-DD>.jsonl`, a new file each UTC day and the newest
//! [`KEEP_FILES`] kept (`tracing-appender`).
//!
//! The level is [`LOG_ENV`] (`RUST_LOG` syntax), `info` without it, and debug for the product's
//! own lines of a call at debug (level 2, one account's advanced diagnostics) or while the whole
//! process is (level 3; `crate::trace::debugging`): the toggle is the strongest. What a process prints to its terminal is unchanged: the broker's readable
//! lines still go to stderr, and to `broker.log` when it runs in the background.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::{EnvFilter, FilterExt, LevelFilter, dynamic_filter_fn};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;

#[cfg(test)]
mod tests;

/// The folder under a process's state directory its logs go in.
pub const LOG_DIR: &str = "logs";
/// The variable that sets the level, as `RUST_LOG` does.
pub const LOG_ENV: &str = "DEVAGOTCHI_LOG";
/// Daily files kept per process: seven days.
pub const KEEP_FILES: usize = 7;
/// Each log file's extension.
pub const SUFFIX: &str = "jsonl";

/// The folder `state`'s processes log into.
pub fn dir(state: &Path) -> PathBuf {
    state.join(LOG_DIR)
}

/// The daily-rotating file `process` logs to under `dir`.
pub fn appender(dir: &Path, process: &str) -> Result<RollingFileAppender, String> {
    std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(process)
        .filename_suffix(SUFFIX)
        .max_log_files(KEEP_FILES)
        .build(dir)
        .map_err(|error| format!("{}: {error}", dir.display()))
}

/// Make this process log `process`'s JSON lines under `state`'s log folder, at the level
/// [`LOG_ENV`] says (else `info`), and at debug while the debug window is open. Once per
/// process; a second call answers why it did nothing.
pub fn init(process: &'static str, state: &Path) -> Result<PathBuf, String> {
    let dir = dir(state);
    let writer = appender(&dir, process)?;
    tracing_subscriber::registry()
        .with(layer(process, writer))
        .try_init()
        .map_err(|error| error.to_string())?;
    Ok(dir)
}

/// The level `setting` (a [`LOG_ENV`] value, `RUST_LOG` syntax) asks for; `info` when it is
/// absent or does not parse.
pub fn level(setting: Option<&str>) -> EnvFilter {
    setting
        .and_then(|setting| EnvFilter::try_new(setting).ok())
        .unwrap_or_else(|| EnvFilter::new("info"))
}

/// `process`'s JSON lines into `writer`, filtered by [`LOG_ENV`] and the debug window.
pub fn layer<S>(process: &'static str, writer: impl Write + Send + 'static) -> impl Layer<S>
where
    S: Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
{
    layer_at(
        process,
        writer,
        level(std::env::var(LOG_ENV).ok().as_deref()),
    )
}

/// The lines wanted at debug level beyond `level`: the product's own (`hub`, `devagotchi…`), at
/// debug, while the call they are logged in is at debug or the whole process is
/// (`crate::trace::debugging`). Asked line by line, never decided once for a callsite, so a
/// switch turned on later is heard at once.
pub fn debug_filter<S>() -> impl tracing_subscriber::layer::Filter<S>
where
    S: Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
{
    dynamic_filter_fn(|meta, _context| {
        *meta.level() <= Level::DEBUG && own(meta.target()) && crate::trace::debugging()
    })
    .with_max_level_hint(LevelFilter::DEBUG)
}

/// Whether `target` is the product's own: the hub's (`hub`) or one of its crates'.
pub fn own(target: &str) -> bool {
    target == "hub" || target.starts_with("hub::") || target.starts_with("devagotchi")
}

/// `process`'s JSON lines into `writer` at `level`, and at debug where [`debug_filter`] says.
pub fn layer_at<S>(
    process: &'static str,
    writer: impl Write + Send + 'static,
    level: EnvFilter,
) -> impl Layer<S>
where
    S: Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
{
    let debug = debug_filter();
    JsonLines {
        process,
        writer: Mutex::new(Box::new(writer)),
    }
    .with_filter(level.or(debug))
}

/// Writes each event as one JSON object on its own line.
struct JsonLines {
    process: &'static str,
    writer: Mutex<Box<dyn Write + Send>>,
}

impl<S: Subscriber> Layer<S> for JsonLines {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let Ok(mut text) = serde_json::to_vec(&Value::Object(line(self.process, event))) else {
            return;
        };
        text.push(b'\n');
        if let Ok(mut writer) = self.writer.lock() {
            let _ = writer.write_all(&text);
            let _ = writer.flush();
        }
    }
}

/// The fields every line has, in this order, before the event's own.
pub const FIXED: [&str; 5] = ["ts", "level", "target", "process", "request_id"];
/// A field that marks the words an operator reads at start-up (the ready line, what is on and
/// off): on a terminal they are printed as they are, with no time or level in front
/// (`crate::console`).
pub const ANNOUNCE: &str = "announce";
/// A field naming why this one event keeps a secret in its words, on purpose: only the claim
/// link, which reading the log already takes owning the host to see. Every other event is
/// scrubbed ([`scrub`]).
pub const ON_PURPOSE: &str = "on_purpose";

/// `event` as the JSON object of one log line: [`FIXED`], then its own fields, scrubbed.
pub fn line(process: &str, event: &Event<'_>) -> Map<String, Value> {
    let meta = event.metadata();
    let mut line = Map::new();
    line.insert(
        "ts".into(),
        devagotchi_contracts::utc_rfc3339(std::time::SystemTime::now()).into(),
    );
    line.insert("level".into(), meta.level().as_str().to_lowercase().into());
    line.insert("target".into(), meta.target().into());
    line.insert("process".into(), process.into());
    if let Some(id) = crate::trace::request_id() {
        line.insert("request_id".into(), id.into());
    }
    let mut fields = Map::new();
    event.record(&mut Fields(&mut fields));
    if !fields.contains_key(ON_PURPOSE) {
        scrub(&mut fields);
    }
    line.extend(fields);
    line
}

/// Take every secret and email address out of an event's own fields: a secret-named field's
/// value whole, and in every string what the bundle's rules find (`crate::redact`) and any
/// email address. So no token, password, key, cookie or address reaches a log line, whatever
/// the code that logged it put there.
pub fn scrub(fields: &mut Map<String, Value>) {
    let mut redactor = crate::redact::Redactor::default();
    for (name, value) in fields.iter_mut() {
        if let Value::String(text) = value {
            *text = if crate::redact::secret_name(name) {
                crate::redact::REDACTED.to_string()
            } else {
                emails(&redactor.text(text))
            };
        }
    }
}

/// `text` with every email address replaced by [`crate::redact::REDACTED`].
pub fn emails(text: &str) -> String {
    let local = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-');
    let domain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        let start = rest[..at].rfind(|c: char| !local(c)).map_or(0, |i| {
            i + rest[i..].chars().next().map_or(1, char::len_utf8)
        });
        let after = &rest[at + 1..];
        let end = after.find(|c: char| !domain(c)).unwrap_or(after.len());
        let host = after[..end].trim_end_matches('.');
        let tld = host.rsplit('.').next().unwrap_or("");
        if start < at
            && host.contains('.')
            && tld.len() >= 2
            && tld.bytes().all(|b| b.is_ascii_alphabetic())
        {
            out.push_str(&rest[..start]);
            out.push_str(crate::redact::REDACTED);
            rest = &after[host.len()..];
        } else {
            out.push_str(&rest[..=at]);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// An event's fields as JSON values; a field named as a fixed one replaces it.
struct Fields<'a>(&'a mut Map<String, Value>);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().into(), value.into());
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.0.insert(field.name().into(), value.into());
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.0.insert(field.name().into(), value.into());
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.0.insert(field.name().into(), value.into());
    }
    fn record_f64(&mut self, field: &Field, value: f64) {
        self.0.insert(field.name().into(), value.into());
    }
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0
            .insert(field.name().into(), format!("{value:?}").into());
    }
}

/// `process`'s log files under `dir`, oldest first.
pub fn files(dir: &Path, process: &str) -> Vec<PathBuf> {
    let prefix = format!("{process}.");
    let suffix = format!(".{SUFFIX}");
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&prefix) && name.ends_with(&suffix))
        })
        .collect();
    found.sort();
    found
}

/// `process`'s lines under `dir` at or after `since` (RFC 3339 UTC, as `ts` is written),
/// oldest first. A line that is not a JSON object with `ts` is kept: it is evidence too.
pub fn read(dir: &Path, process: &str, since: &str) -> std::io::Result<Vec<String>> {
    let mut lines = Vec::new();
    for file in files(dir, process) {
        let text = std::fs::read_to_string(&file)?;
        lines.extend(
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .filter(|line| ts(line).is_none_or(|ts| ts.as_str() >= since))
                .map(str::to_string),
        );
    }
    Ok(lines)
}

/// A line's `ts`.
pub fn ts(line: &str) -> Option<String> {
    serde_json::from_str::<Value>(line)
        .ok()?
        .get("ts")?
        .as_str()
        .map(str::to_string)
}

/// The processes that logged under `dir` (`broker`, `mcp`, `link`, `hub`), sorted.
pub fn processes(dir: &Path) -> Vec<String> {
    let suffix = format!(".{SUFFIX}");
    let mut found: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
        .filter(|name| name.ends_with(&suffix))
        .filter_map(|name| name.split('.').next().map(str::to_string))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The bytes every log file under `dir` holds.
pub fn size(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.metadata().ok())
        .filter(|meta| meta.is_file())
        .map(|meta| meta.len())
        .sum()
}

/// What one thread logged, as JSON values: for the tests of every crate that logs.
#[derive(Clone, Default)]
pub struct Captured(std::sync::Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut kept) = self.0.lock() {
            kept.extend_from_slice(bytes);
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    /// Each line logged so far.
    pub fn lines(&self) -> Vec<Value> {
        let bytes = self.0.lock().map(|kept| kept.clone()).unwrap_or_default();
        String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }
}

/// Log `process`'s lines on this thread at `level` into what this returns, until the guard
/// drops (a current-thread runtime's spawned tasks included). For tests.
pub fn capture(
    process: &'static str,
    level: &str,
) -> (tracing::subscriber::DefaultGuard, Captured) {
    let captured = Captured::default();
    let subscriber = tracing_subscriber::registry().with(layer_at(
        process,
        captured.clone(),
        self::level(Some(level)),
    ));
    (tracing::subscriber::set_default(subscriber), captured)
}
