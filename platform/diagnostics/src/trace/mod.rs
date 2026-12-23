//! The call a task serves: its request id, whether it logs at debug level, and the hops it has
//! taken so far. The first process a call reaches makes it ([`Call::new`]); every process after
//! takes it from the request ([`Call::of`]). Within [`scope`], the IPC client, the link and the
//! broker read it ([`current`]) to carry it on, and record their hops into it ([`record`]), which
//! the outermost process then keeps with the call.
//!
//! Debug lines come from two places (`.ai/ops/patterns/measurement.md`, the diagnostic levels):
//!
//! - **One call** (level 2, an account's advanced diagnostics): a call made with `debug`, or
//!   switched to it once its account is known ([`note_account`], [`Call::debug_on`]), logs at debug
//!   level in the tasks that serve it, and nowhere else. Its `debug` is carried to the next process
//!   ([`context`]), so the machine it reaches logs that call at debug too. Which accounts are at
//!   level 2 is the process's list ([`set_advanced`]), which the hub keeps from its store.
//! - **The whole process** (level 3, global debug): from [`set_debug_until`] or [`debug_for`] until
//!   that time, every call; [`debug_off`] ends it early.
//!
//! [`debugging`] answers both for the log's filter (`crate::logs`, `crate::console`).

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use devagotchi_contracts::{Hop, TraceContext, valid_request_id};

#[cfg(test)]
pub(crate) mod tests;

tokio::task_local! {
    static CALL: Call;
}

/// One call, as the task serving it knows it.
#[derive(Debug, Clone)]
pub struct Call {
    context: TraceContext,
    /// Whether it logs at debug level now: as it began, or switched on once its account was known.
    debug: Arc<AtomicBool>,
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
            debug: Arc::new(AtomicBool::new(context.debug)),
            context,
            hops: Arc::default(),
        }
    }

    /// The call's context as it began.
    pub fn context(&self) -> &TraceContext {
        &self.context
    }

    pub fn request_id(&self) -> &str {
        &self.context.request_id
    }

    /// Whether this call logs at debug level now.
    pub fn debugging(&self) -> bool {
        self.debug.load(Ordering::Relaxed)
    }

    /// Log this call at debug level from now on, here and in every process it reaches next.
    pub fn debug_on(&self) {
        self.debug.store(true, Ordering::Relaxed);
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

/// `work` as part of `call`: its log lines carry its id, and its debug lines are its own.
pub async fn scope<F: Future>(call: Call, work: F) -> F::Output {
    CALL.scope(call, work).await
}

/// The call this task serves, if it serves one.
pub fn current() -> Option<Call> {
    CALL.try_with(Clone::clone).ok()
}

/// `work`, to run in a task of its own, still part of the call this task serves now (taken here,
/// before it is spawned): what it logs keeps the request's id, and its hops reach the call.
pub fn carried<F: Future>(work: F) -> impl Future<Output = F::Output> {
    let call = current();
    async move {
        match call {
            Some(call) => CALL.scope(call, work).await,
            None => work.await,
        }
    }
}

/// What to carry to the next process: the call's id, and whether it logs at debug level now.
pub fn context() -> Option<TraceContext> {
    CALL.try_with(|call| TraceContext {
        request_id: call.context.request_id.clone(),
        debug: call.debugging(),
    })
    .ok()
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

/// Unix milliseconds until which this process logs at debug level (level 3).
static DEBUG_UNTIL: AtomicU64 = AtomicU64::new(0);

/// The accounts at level 2 now, each with the Unix milliseconds its window ends at.
static ADVANCED: RwLock<BTreeMap<String, u64>> = RwLock::new(BTreeMap::new());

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

/// Log at debug level until `until_ms` (Unix milliseconds; 0, or a time gone, for not at all):
/// the window as the hub's store has it, shorter or longer.
pub fn set_debug_until(until_ms: u64) {
    DEBUG_UNTIL.store(until_ms, Ordering::Relaxed);
}

/// Whether this whole process logs at debug level now.
pub fn debug_active() -> bool {
    now_ms() < DEBUG_UNTIL.load(Ordering::Relaxed)
}

/// Close the debug window now.
pub fn debug_off() {
    DEBUG_UNTIL.store(0, Ordering::Relaxed);
}

/// Whether a line logged here and now is wanted at debug level: the whole process is at debug
/// (level 3), or the call this task serves is (level 2).
pub fn debugging() -> bool {
    debug_active() || CALL.try_with(Call::debugging).unwrap_or(false)
}

/// The accounts at level 2 from now on, each with when its window ends (Unix milliseconds).
pub fn set_advanced(accounts: BTreeMap<String, u64>) {
    if let Ok(mut advanced) = ADVANCED.write() {
        *advanced = accounts;
    }
}

/// Whether `account` is at level 2 now.
pub fn advanced(account: &str) -> bool {
    ADVANCED
        .read()
        .ok()
        .and_then(|advanced| advanced.get(account).copied())
        .is_some_and(|until| until > now_ms())
}

/// The call this task serves now knows its account: at level 2, it logs at debug from here on.
/// Whether it does.
pub fn note_account(account: &str) -> bool {
    let on = advanced(account);
    if on {
        let _ = CALL.try_with(Call::debug_on);
    }
    on
}
