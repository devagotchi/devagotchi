//! What a process says on its standard error, as every log line is made (`crate::logs::line`):
//! plain lines on a terminal, JSON lines otherwise, which is how systemd's journal and Docker
//! keep a service's output. [`FORMAT_ENV`] (or a process's own setting) chooses: `text`,
//! `json`, or `auto`, the default.
//!
//! A plain line is the time, the level, the target and the message, then the event's other
//! fields as `name=value`, the request id among them. The words an operator reads at start-up
//! (an event with [`crate::logs::ANNOUNCE`]) are printed alone, exactly as they are written, so
//! the ready line a caller waits for reads the same on a terminal as it always has; as JSON it is
//! the line's `message`, byte for byte.

use std::io::{IsTerminal, Write};
use std::sync::Mutex;

use serde_json::{Map, Value};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::filter::{EnvFilter, FilterExt, filter_fn};
use tracing_subscriber::layer::{Context, Layer};

#[cfg(test)]
mod tests;

/// The variable that chooses the format: `text`, `json` or `auto`.
pub const FORMAT_ENV: &str = "DEVAGOTCHI_LOG_FORMAT";

/// How lines are written to standard error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Readable lines, for a person at a terminal.
    Text,
    /// One JSON object a line, for the journal, Docker and whatever collects them.
    Json,
}

/// The format `setting` asks for (`text`, `json`, or `auto` and absent: text on a terminal,
/// JSON otherwise); a setting that is none of them is refused with what it may be.
pub fn format(setting: Option<&str>, terminal: bool) -> Result<Format, String> {
    match setting.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("auto") if terminal => Ok(Format::Text),
        None | Some("auto") => Ok(Format::Json),
        Some("text") => Ok(Format::Text),
        Some("json") => Ok(Format::Json),
        Some(other) => Err(format!("{FORMAT_ENV}={other:?}: text, json or auto")),
    }
}

/// Whether this process's standard error is a terminal.
pub fn stderr_is_terminal() -> bool {
    std::io::stderr().is_terminal()
}

/// `process`'s lines into `writer` in `format`, at `level`, and at debug while the debug window
/// is open (`crate::trace::debug_for`).
pub fn layer<S>(
    process: &'static str,
    writer: impl Write + Send + 'static,
    format: Format,
    level: EnvFilter,
) -> impl Layer<S>
where
    S: Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
{
    let debug = filter_fn(|meta| crate::trace::debug_active() && *meta.level() <= Level::DEBUG);
    Console {
        process,
        format,
        writer: Mutex::new(Box::new(writer)),
    }
    .with_filter(level.or(debug))
}

struct Console {
    process: &'static str,
    format: Format,
    writer: Mutex<Box<dyn Write + Send>>,
}

impl<S: Subscriber> Layer<S> for Console {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let line = crate::logs::line(self.process, event);
        let mut text = match self.format {
            Format::Json => serde_json::to_string(&Value::Object(line)).unwrap_or_default(),
            Format::Text => plain(&line),
        };
        text.push('\n');
        if let Ok(mut writer) = self.writer.lock() {
            let _ = writer.write_all(text.as_bytes());
            let _ = writer.flush();
        }
    }
}

/// One line for a person: an announcement's words alone, else the time, the level, the target,
/// the message and the other fields as `name=value`.
pub fn plain(line: &Map<String, Value>) -> String {
    let text = |name: &str| line.get(name).and_then(Value::as_str).unwrap_or_default();
    let message = text("message");
    if line.get(crate::logs::ANNOUNCE) == Some(&Value::Bool(true)) {
        return message.to_string();
    }
    let mut out = format!(
        "{} {:<5} {}: {message}",
        text("ts"),
        text("level").to_uppercase(),
        text("target"),
    );
    let skipped = ["ts", "level", "target", "process", "message"];
    for (name, value) in line
        .iter()
        .filter(|(name, _)| !skipped.contains(&name.as_str()))
    {
        match value {
            Value::String(value) if value.contains(char::is_whitespace) => {
                out.push_str(&format!(" {name}={value:?}"));
            }
            Value::String(value) => out.push_str(&format!(" {name}={value}")),
            other => out.push_str(&format!(" {name}={other}")),
        }
    }
    out
}
