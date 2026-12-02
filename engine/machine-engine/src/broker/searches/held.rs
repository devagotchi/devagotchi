//! The searches a broker holds: the registry, a search reached as its caller's account
//! reaches it (`access::visible`), and idle expiry. The sessions themselves are `super`'s.

use super::*;

#[derive(Default)]
pub(in crate::broker) struct Searches {
    held: Mutex<HashMap<String, Arc<Search>>>,
}

impl Searches {
    pub(super) fn held(&self) -> MutexGuard<'_, HashMap<String, Arc<Search>>> {
        self.held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The search `id` names, as `caller` reaches it: as an operation, only its own account's.
    pub(super) fn reach(&self, id: &str, caller: Option<&Caller>) -> BridgeResult<Arc<Search>> {
        self.expire();
        self.held()
            .get(id)
            .filter(|search| visible(search.owner.as_ref(), caller, ListScope::Account))
            .cloned()
            .ok_or_else(not_found)
    }

    /// Stop and drop every search nobody read for [`IDLE`].
    pub(super) fn expire(&self) {
        let now = Instant::now();
        self.held().retain(|_, search| {
            let idle = search.idle(now);
            if idle {
                search.stop.store(true, Ordering::Release);
            }
            !idle
        });
    }

    /// Make every search as if nobody read it for `by` more: idle expiry without the wait.
    #[cfg(test)]
    pub(in crate::broker) fn age_all(&self, by: Duration) {
        for search in self.held().values() {
            let mut found = search.found();
            found.read_at = found.read_at.checked_sub(by).unwrap_or(found.read_at);
        }
    }

    /// Stop every search: the broker is shutting down.
    pub(in crate::broker) fn stop_all(&self) {
        for search in self.held().values() {
            search.stop.store(true, Ordering::Release);
        }
    }
}
