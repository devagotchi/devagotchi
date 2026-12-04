//! The call a task serves: its request id, whether its account has dev stats on, and the hops
//! it has taken so far. The first process a call reaches makes it ([`Call::new`]); every
//! process after takes it from the request ([`Call::of`]). Within [`scope`], the IPC client,
//! the link and the broker read it ([`current`]) to carry it on, and record their hops into it
//! ([`record`]), which the outermost process then keeps with the call.
//!
//! A call with `debug` on opens this process's debug window ([`debug_for`]): its log takes
//! debug lines for [`DEBUG_WINDOW`] after the last such call, so dev stats switched off (or
//! its 24 hours over) stops them within that window.

use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use devagotchi_contracts::{Hop, TraceContext, valid_request_id};

#[cfg(test)]
mod tests;

tokio::task_local! {
    static CALL: Call;
}

/// How long a process keeps debug lines on after the last call that asked for them.
pub const DEBUG_WINDOW: Duration = Duration::from_secs(120);

/// One call, as the task serving it knows it.
#[derive(Debug, Clone)]
pub struct Call {
    context: TraceContext,
    hops: Arc<Mutex<Vec<Hop>>>,
}

impl Call {
    /// A new call with a fresh request id.
    pub fn new(debug: bool) -> Self {
        Self::of(TraceContext {
            request_id: new_request_id(),
            debug,
        })
    }

    /// The call a request carried.
    pub fn of(context: TraceContext) -> Self {
        Self {
            context,
            hops: Arc::default(),
        }
    }

    pub fn context(&self) -> &TraceContext {
        &self.context
    }

    pub fn request_id(&self) -> &str {
        &self.context.request_id
    }

    /// The hops recorded so far, in the order they finished (inner ones first).
    pub fn hops(&self) -> Vec<Hop> {
        self.hops
            .lock()
            .map(|hops| hops.clone())
            .unwrap_or_default()
    }

    pub fn record(&self, hop: Hop) {
        if let Ok(mut hops) = self.hops.lock() {
            hops.push(hop);
        }
    }

    pub fn extend(&self, more: impl IntoIterator<Item = Hop>) {
        if let Ok(mut hops) = self.hops.lock() {
            hops.extend(more);
        }
    }
}

/// `work` as part of `call`; a call with `debug` opens the debug window first.
pub async fn scope<F: Future>(call: Call, work: F) -> F::Output {
    if call.context.debug {
        debug_for(DEBUG_WINDOW);
    }
    CALL.scope(call, work).await
}

/// The call this task serves, if it serves one.
pub fn current() -> Option<Call> {
    CALL.try_with(Clone::clone).ok()
}

/// What to carry to the next process: the call's id and debug flag.
pub fn context() -> Option<TraceContext> {
    CALL.try_with(|call| call.context.clone()).ok()
}

pub fn request_id() -> Option<String> {
    CALL.try_with(|call| call.context.request_id.clone()).ok()
}

/// Record `hop` into the call this task serves; nothing outside one.
pub fn record(hop: Hop) {
    let _ = CALL.try_with(|call| call.record(hop));
}

/// Record the hops a later process timed into the call this task serves.
pub fn extend(hops: Vec<Hop>) {
    let _ = CALL.try_with(|call| call.extend(hops));
}

/// A fresh request id: `r-` and 16 hex digits.
pub fn new_request_id() -> String {
    let id = uuid::Uuid::new_v4().simple().to_string();
    format!("r-{}", &id[..16])
}

/// A request id from elsewhere, if it is one this process will put in its logs.
pub fn accepted(context: Option<TraceContext>) -> Option<TraceContext> {
    context.filter(|context| valid_request_id(&context.request_id))
}

/// Unix milliseconds until which this process logs at debug level.
static DEBUG_UNTIL: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|now| u64::try_from(now.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or_default()
}

/// Log at debug level for `window` from now (never shortening a window already open).
pub fn debug_for(window: Duration) {
    let until = now_ms().saturating_add(u64::try_from(window.as_millis()).unwrap_or(u64::MAX));
    DEBUG_UNTIL.fetch_max(until, Ordering::Relaxed);
}

/// Whether this process logs at debug level now.
pub fn debug_active() -> bool {
    now_ms() < DEBUG_UNTIL.load(Ordering::Relaxed)
}

/// Close the debug window now.
pub fn debug_off() {
    DEBUG_UNTIL.store(0, Ordering::Relaxed);
}
