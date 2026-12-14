//! Events's operations: the one owner every interface (HTTP, MCP, the command line) calls.
//! Pure where it can be: the handlers hand it what they read.

use devagotchi_contracts::BridgeResult;

use super::model::{Event, EventsListAnswer, Happened};
use super::store;
use crate::store::{Store, transaction};

/// The most events one read returns, and how many when none is asked.
pub const LIMIT_MAX: u32 = 200;
pub const LIMIT_DEFAULT: u32 = 50;

/// The stream, on the hub's store.
#[derive(Clone)]
pub struct Events {
    store: Store,
}

impl Events {
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    /// Append `happened` to `account`'s stream, wherever its tenant is, in its own transaction:
    /// its `seq`, or `None` when no account has that id. A producer already inside a
    /// transaction calls `store::append_in` with it instead, so the event commits with its
    /// change.
    pub async fn append_for(
        &self,
        account: &str,
        happened: &Happened<'_>,
    ) -> BridgeResult<Option<i64>> {
        let now = crate::machines::now_secs();
        transaction!(&self.store, |connection| {
            let Some(tenant) = self
                .store
                .tenant_of(connection, crate::store::Lookup::Account(account))
                .await?
            else {
                return Ok(None);
            };
            self.store.scope(connection, &tenant).await?;
            Ok(Some(
                store::append_in(connection, &tenant, account, happened, now).await?,
            ))
        })
    }

    /// `account`'s events of `tenant` after `after`, oldest first, at most `limit`.
    pub async fn since(
        &self,
        tenant: &str,
        account: &str,
        after: i64,
        limit: u32,
    ) -> BridgeResult<Vec<Event>> {
        let limit = i64::from(limit.clamp(1, LIMIT_MAX));
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            Ok(store::since_in(connection, tenant, account, after.max(0), limit).await?)
        })
    }
}

/// [`EVENTS_LIST`](super::http::EVENTS_LIST)'s answer from what was read after `after`.
pub(crate) fn events_list(events: Vec<Event>, after: i64) -> EventsListAnswer {
    let cursor = events.last().map_or(after.max(0), |event| event.seq);
    EventsListAnswer { events, cursor }
}
