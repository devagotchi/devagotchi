//! Each request's trace, collected while it runs and kept as its level says: [`Recorder`], a layer
//! of the hub's subscriber, keeps a [`Draft`] in every request's root span (`http.request`) and
//! adds to it each span under it as it closes, each statement the store ran (from sqlx's own
//! timing), and each log line, scrubbed as the log is. The owners add what is no span: who the
//! request served ([`note`]), an outside call ([`outside`]), a machine's hops ([`hops`]). When the
//! root closes, [`model::keep`] decides, and a kept trace goes to the queue [`run`] writes from.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use tokio::sync::mpsc;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Subscriber};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer};
use tracing_subscriber::registry::{LookupSpan, SpanRef};

use super::model::{
    Draft, FIELDS, KEPT_FOR, LineRecord, MOST_KEPT, ROOT, SpanKind, SpanRecord, Trace, keep,
};
use crate::engine::store::Store;

/// A request's draft, in its root span's extensions.
#[derive(Clone)]
struct Root(Arc<Mutex<Draft>>);

/// A span under a root while it is open: when it started, how deep, what it says.
struct Open {
    started: Instant,
    depth: u32,
    fields: Vec<(String, String)>,
}

/// The share of traces kept when nothing asks for more (`otel.sample`), as its bits.
static SAMPLE: AtomicU64 = AtomicU64::new(0x3FB9_9999_9999_999A);
/// Where kept traces go, once [`run`] writes them.
static QUEUE: OnceLock<mpsc::Sender<Trace>> = OnceLock::new();
/// Traces dropped because the queue was full.
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Keep this share of the requests nothing else keeps (0 to 1).
pub fn set_sample(share: f64) {
    SAMPLE.store(share.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
}

fn sample() -> f64 {
    f64::from_bits(SAMPLE.load(Ordering::Relaxed))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| u64::try_from(since.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or_default()
}

/// The layer that collects every request's trace.
pub struct Recorder;

struct Fields<'a>(&'a mut Vec<(String, String)>);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.keep(field, value.to_string());
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.keep(field, value.to_string());
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.keep(field, value.to_string());
    }
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.keep(field, format!("{value:?}"));
    }
}

impl Fields<'_> {
    fn keep(&mut self, field: &Field, value: String) {
        if !FIELDS.contains(&field.name()) {
            return;
        }
        let value: String = value.chars().take(200).collect();
        match self.0.iter_mut().find(|(name, _)| name == field.name()) {
            Some((_, kept)) => *kept = value,
            None => self.0.push((field.name().to_string(), value)),
        }
    }
}

fn root_of<S: for<'a> LookupSpan<'a>>(span: &SpanRef<'_, S>) -> Option<Root> {
    span.scope()
        .last()
        .and_then(|root| root.extensions().get::<Root>().cloned())
}

impl<S> Layer<S> for Recorder
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, context: Context<'_, S>) {
        let Some(span) = context.span(id) else {
            return;
        };
        let mut fields = Vec::new();
        attributes.record(&mut Fields(&mut fields));
        let parent = span.parent();
        if parent.is_none() && attributes.metadata().name() == ROOT {
            let draft = Draft::new(now_ms());
            let mut extensions = span.extensions_mut();
            extensions.insert(Root(Arc::new(Mutex::new(draft))));
            extensions.insert(Open {
                started: Instant::now(),
                depth: 0,
                fields,
            });
            return;
        }
        let Some(parent) = parent else {
            return;
        };
        let depth = match parent.extensions().get::<Open>() {
            Some(open) => open.depth + 1,
            None => return,
        };
        span.extensions_mut().insert(Open {
            started: Instant::now(),
            depth,
            fields,
        });
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, context: Context<'_, S>) {
        if let Some(span) = context.span(id)
            && let Some(open) = span.extensions_mut().get_mut::<Open>()
        {
            values.record(&mut Fields(&mut open.fields));
        }
    }

    fn on_event(&self, event: &Event<'_>, context: Context<'_, S>) {
        let Some(span) = context.event_span(event) else {
            return;
        };
        let Some(Root(draft)) = root_of(&span) else {
            return;
        };
        let depth = span.extensions().get::<Open>().map_or(0, |open| open.depth) + 1;
        let now = Instant::now();
        let meta = event.metadata();
        let mut draft = draft.lock().unwrap_or_else(|p| p.into_inner());
        if meta.target() == devagotchi_store::metrics::SQLX_TARGET {
            let mut seen = Statement::default();
            event.record(&mut seen);
            let Some(seconds) = seen.seconds else {
                return;
            };
            let (operation, table) = devagotchi_store::metrics::describe(&seen.sql);
            let took = Duration::from_secs_f64(seconds.max(0.0));
            let start = draft.offset(now.checked_sub(took).unwrap_or(now));
            let mut fields = vec![("db.operation.name".to_string(), operation.to_string())];
            if let Some(table) = &table {
                fields.push(("db.collection.name".into(), table.clone()));
            }
            draft.span(SpanRecord {
                name: format!("{operation} {}", table.as_deref().unwrap_or(""))
                    .trim()
                    .into(),
                kind: SpanKind::Query,
                start_us: start,
                duration_us: u64::try_from(took.as_micros()).unwrap_or(u64::MAX),
                depth,
                fields,
                whole: false,
            });
            return;
        }
        let line = devagotchi_diagnostics::logs::line("hub", event);
        let text = |name: &str| {
            line.get(name)
                .and_then(|value| value.as_str())
                .unwrap_or("")
        };
        let at_us = draft.offset(now);
        draft.line(LineRecord {
            at_us,
            level: text("level").into(),
            target: text("target").into(),
            message: text("message").chars().take(2000).collect(),
            fields: line
                .iter()
                .filter(|(name, _)| {
                    !devagotchi_diagnostics::logs::FIXED.contains(&name.as_str())
                        && name.as_str() != "message"
                })
                .take(24)
                .map(|(name, value)| {
                    let value = value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_string);
                    (name.clone(), value.chars().take(400).collect())
                })
                .collect(),
        });
    }

    fn on_close(&self, id: Id, context: Context<'_, S>) {
        let Some(span) = context.span(&id) else {
            return;
        };
        let open = span.extensions_mut().remove::<Open>();
        let Some(open) = open else {
            return;
        };
        let root = span.extensions_mut().remove::<Root>();
        if let Some(Root(draft)) = root {
            let draft = Arc::try_unwrap(draft)
                .map(|mutex| mutex.into_inner().unwrap_or_else(|p| p.into_inner()))
                .unwrap_or_else(|shared| {
                    std::mem::replace(
                        &mut *shared.lock().unwrap_or_else(|p| p.into_inner()),
                        Draft::new(0),
                    )
                });
            finish(draft, open);
            return;
        }
        let Some(Root(draft)) = root_of(&span) else {
            return;
        };
        let mut draft = draft.lock().unwrap_or_else(|p| p.into_inner());
        let start = draft.offset(open.started);
        let kind = match span.name() {
            "mcp.tool" => SpanKind::Tool,
            _ => SpanKind::Span,
        };
        let name = match kind {
            SpanKind::Tool => open
                .fields
                .iter()
                .find(|(name, _)| name == "tool")
                .map_or_else(|| span.name().to_string(), |(_, tool)| tool.clone()),
            _ => span.name().to_string(),
        };
        draft.span(SpanRecord {
            name,
            kind,
            start_us: start,
            duration_us: u64::try_from(open.started.elapsed().as_micros()).unwrap_or(u64::MAX),
            depth: open.depth,
            fields: open.fields,
            whole: false,
        });
    }
}

/// What sqlx says of one statement: its text (to name its operation and table, never kept) and
/// its time.
#[derive(Default)]
struct Statement {
    sql: String,
    seconds: Option<f64>,
}

impl Visit for Statement {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "db.statement" if !value.trim().is_empty() => self.sql = value.to_string(),
            "summary" if self.sql.is_empty() => self.sql = value.to_string(),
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

/// The root's draft finished: the request as a whole, and kept if [`keep`] says so.
fn finish(mut draft: Draft, root: Open) {
    let field = |name: &str| {
        root.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.clone())
    };
    draft.method = field("http.request.method").unwrap_or_default();
    draft.route = field("http.route");
    draft.status = field("http.response.status_code")
        .and_then(|status| status.parse().ok())
        .unwrap_or_default();
    draft.code = draft.code.take().or_else(|| field("error.code"));
    let Some(request_id) = draft.request_id.clone() else {
        return;
    };
    let duration = root.started.elapsed();
    let Some(kept) = keep(
        &draft,
        duration.as_secs_f64(),
        devagotchi_diagnostics::trace::debug_active(),
        sample(),
        &request_id,
    ) else {
        return;
    };
    let duration_us = u64::try_from(duration.as_micros()).unwrap_or(u64::MAX);
    let mut spans = vec![SpanRecord {
        name: match &draft.route {
            Some(route) => format!("{} {route}", draft.method),
            None => draft.method.clone(),
        },
        kind: SpanKind::Request,
        start_us: 0,
        duration_us,
        depth: 0,
        fields: root.fields,
        whole: false,
    }];
    spans.append(&mut draft.spans);
    spans.sort_by_key(|span| (span.start_us, span.depth));
    let trace = Trace {
        request_id,
        at_ms: draft.at_ms,
        duration_us,
        method: draft.method,
        route: draft.route,
        status: draft.status,
        account: draft.account,
        tenant: draft.tenant,
        kept,
        spans,
        lines: draft.lines,
        dropped: draft.dropped,
    };
    if let Some(queue) = QUEUE.get()
        && queue.try_send(trace).is_err()
    {
        DROPPED.fetch_add(1, Ordering::Relaxed);
    }
}

/// `f` on the draft of the request the current span belongs to, if it is in one, with how deep
/// the current span is in it.
fn with_current<R>(f: impl FnOnce(&mut Draft, u32) -> R) -> Option<R> {
    let mut f = Some(f);
    tracing::dispatcher::get_default(|dispatch| {
        let registry = dispatch.downcast_ref::<Registry>()?;
        let current = dispatch.current_span();
        let span = registry.span(current.id()?)?;
        let depth = span.extensions().get::<Open>().map_or(0, |open| open.depth);
        let Root(draft) = root_of(&span)?;
        let mut draft = draft.lock().unwrap_or_else(|p| p.into_inner());
        f.take().map(|f| f(&mut draft, depth))
    })
}

/// `f` on the draft of `span`'s request.
pub fn with_draft<R>(span: &tracing::Span, f: impl FnOnce(&mut Draft) -> R) -> Option<R> {
    span.with_subscriber(|(id, dispatch)| {
        let registry = dispatch.downcast_ref::<Registry>()?;
        let span = registry.span(id)?;
        let Root(draft) = root_of(&span)?;
        let mut draft = draft.lock().unwrap_or_else(|p| p.into_inner());
        Some(f(&mut draft))
    })
    .flatten()
}

/// The request being served is `account`'s (in space `tenant`): kept with its trace, and at level
/// 2 its call logs at debug from here on and its trace is kept whole.
pub fn note(account: &str, tenant: Option<&str>) {
    let advanced = devagotchi_diagnostics::trace::note_account(account);
    with_current(|draft, _| {
        draft.account = Some(account.chars().take(80).collect());
        draft.tenant = tenant.map(|tenant| tenant.chars().take(80).collect());
        draft.advanced |= advanced;
    });
}

/// An MCP call in the request being served answered with an error.
pub fn failed() {
    with_current(|draft, _| draft.failed = true);
}

/// A call to an outside provider at `host` that took `seconds` and answered `status` (none: never
/// reached), in the request being served.
pub fn outside(host: &str, seconds: f64, status: Option<u16>) {
    with_current(|draft, depth| {
        let took = Duration::from_secs_f64(seconds.max(0.0));
        let now = Instant::now();
        let start = draft.offset(now.checked_sub(took).unwrap_or(now));
        let mut fields = vec![("server.address".to_string(), host.to_string())];
        if let Some(status) = status {
            fields.push(("http.response.status_code".into(), status.to_string()));
        }
        draft.span(SpanRecord {
            name: host.to_string(),
            kind: SpanKind::Outside,
            start_us: start,
            duration_us: u64::try_from(took.as_micros()).unwrap_or(u64::MAX),
            depth: depth + 1,
            fields,
            whole: false,
        });
    });
}

/// The hops a machine's call took (`devagotchi_contracts::Hop`, each timed as a whole by its
/// process), in the request being served: from the MCP call that `started` then, each drawn
/// inside the one before it, centred.
pub fn hops(started: Instant, hops: &[devagotchi_contracts::Hop]) {
    with_current(|draft, depth| {
        let mut start = draft.offset(started);
        let mut around = hops
            .iter()
            .find(|hop| hop.name == devagotchi_contracts::HOP_HUB)
            .map_or(0, |hop| hop.micros);
        // A hop is inside every hop that took longer: outermost first, however they were recorded.
        let mut inside: Vec<&devagotchi_contracts::Hop> = hops
            .iter()
            .filter(|hop| hop.name != devagotchi_contracts::HOP_HUB)
            .collect();
        inside.sort_by(|a, b| b.micros.cmp(&a.micros));
        for (inner, hop) in inside.into_iter().enumerate() {
            let micros = if around > 0 {
                hop.micros.min(around)
            } else {
                hop.micros
            };
            start += around.saturating_sub(micros) / 2;
            around = micros;
            draft.span(SpanRecord {
                name: hop.name.clone(),
                kind: SpanKind::Hop,
                start_us: start,
                duration_us: micros,
                depth: depth + 1 + u32::try_from(inner).unwrap_or(0),
                fields: Vec::new(),
                whole: true,
            });
        }
    });
}

/// Write kept traces to `store` as they come, every pass pruning those past [`KEPT_FOR`] and the
/// oldest past [`MOST_KEPT`], for as long as the hub runs.
pub async fn run(store: Store) {
    let (queue, mut received) = mpsc::channel(1024);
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
                while batch.len() < 100 {
                    match received.try_recv() {
                        Ok(trace) => batch.push(trace),
                        Err(_) => break,
                    }
                }
                if let Err(error) = super::store::put(&store, &batch).await {
                    tracing::warn!(target: "hub", code = %error.code, "traces: {} not kept: {}", batch.len(), error.message);
                }
            }
            _ = every.tick() => {
                let now = crate::engine::system::now_secs();
                if let Err(error) = super::store::prune(&store, now.saturating_sub(KEPT_FOR) * 1000, MOST_KEPT).await {
                    tracing::warn!(target: "hub", code = %error.code, "traces: pruning: {}", error.message);
                }
            }
        }
    }
}

/// Traces dropped since start because the queue was full.
pub fn dropped() -> u64 {
    DROPPED.load(Ordering::Relaxed)
}
