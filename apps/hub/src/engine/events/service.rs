//! Events's operations: the one owner every interface (HTTP, MCP, the command line) calls.
//! Pure where it can be: the handlers hand it what they read.

use std::future::Future;

use devagotchi_contracts::BridgeResult;

use super::model::{Acting, Event, EventsListAnswer, Happened, worded};
use super::store;
use crate::engine::store::{Store, transaction};

/// The most events one read returns, and how many when none is asked.
pub const LIMIT_MAX: u32 = 200;
pub const LIMIT_DEFAULT: u32 = 50;

tokio::task_local! {
    static ACTING: Acting;
}

/// Run `call` as `by`: what an event it causes is credited to. The MCP handler runs each tool
/// call so, and a producer reads it with [`acting_now`], as the audit finds a call's line
/// (`ops::audit::details::watching`), without threading it through every tool.
pub async fn acting<F: Future>(by: Acting, call: F) -> F::Output {
    ACTING.scope(by, call).await
}

/// Who the running call acts for, inside [`acting`]; `None` outside one.
pub fn acting_now() -> Option<Acting> {
    ACTING.try_with(Clone::clone).ok()
}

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
        let now = crate::engine::system::now_secs();
        transaction!(&self.store, |connection| {
            let Some(tenant) = self
                .store
                .tenant_of(connection, crate::engine::store::Lookup::Account(account))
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

    /// The `seq` of `account`'s latest event of `tenant`, 0 when it has none.
    pub async fn latest(&self, tenant: &str, account: &str) -> BridgeResult<i64> {
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            Ok(store::latest_in(connection, tenant, account).await?)
        })
    }

    /// `account`'s events of `tenant` after `after`, oldest first, at most `limit`, worded.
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
        .map(|events: Vec<Event>| events.into_iter().map(worded).collect())
    }
}

/// Why an account's access changed: `access.changed`'s `why`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessWhy {
    /// A role given, taken, or the permissions of one they hold changed.
    Role,
    /// Their space's plan changed.
    Plan,
    /// A flag's rule changed (the live stream says so to everyone; nothing is kept).
    Flag,
}

impl AccessWhy {
    pub const fn as_str(self) -> &'static str {
        match self {
            AccessWhy::Role => "role",
            AccessWhy::Plan => "plan",
            AccessWhy::Flag => "flag",
        }
    }

    /// The `access.changed` event of this kind, as the hub on its own says it.
    pub fn happened(self) -> Happened<'static> {
        Happened {
            kind: super::model::Kind::AccessChanged,
            actor_kind: super::model::ActorKind::System,
            actor: super::model::Named {
                id: "hub",
                name: "hub",
            },
            subject: None,
            acting: None,
            facts: serde_json::json!({ "why": self.as_str() }),
            link: None,
        }
    }
}

/// `access.changed` on `account`'s stream, wherever its tenant is, in the caller's transaction:
/// the change that caused it commits with it (a role given, a plan set). It leaves the
/// transaction scoped to the account's tenant; nothing when no account has that id.
pub(crate) async fn access_changed_in(
    store: &Store,
    connection: &mut sqlx::AnyConnection,
    account: &str,
    why: AccessWhy,
    now: u64,
) -> Result<(), sqlx::Error> {
    let Some(tenant) = store
        .tenant_of(connection, crate::engine::store::Lookup::Account(account))
        .await?
    else {
        return Ok(());
    };
    store.scope(connection, &tenant).await?;
    store::append_in(connection, &tenant, account, &why.happened(), now).await?;
    Ok(())
}

/// [`EVENTS_LIST`](super::http::EVENTS_LIST)'s answer from what was read after `after`.
pub(crate) fn events_list(events: Vec<Event>, after: i64) -> EventsListAnswer {
    let cursor = events.last().map_or(after.max(0), |event| event.seq);
    EventsListAnswer { events, cursor }
}
