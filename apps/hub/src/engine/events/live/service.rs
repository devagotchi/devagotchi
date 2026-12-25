//! The live stream's operations: [`Live`], the open streams' one source of hints, and [`watch`],
//! one account's stream as server-sent events.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::http::header;
use axum::response::{
    IntoResponse, Response, Sse,
    sse::{Event as Sent, KeepAlive},
};
use devagotchi_contracts::BridgeResult;
use tokio::sync::broadcast;

use crate::engine::events::model::{Event, EventActor, worded};
use crate::engine::events::service::{AccessWhy, Events, LIMIT_MAX};
use crate::engine::store::Store;

/// How many hints wait for a slow stream before it is told it fell behind (it then reads from
/// its cursor, so it loses nothing).
const BACKLOG: usize = 1024;

/// One hint from the store: an account's new event, or something every account is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Account { tenant: String, account: String },
    Everyone(AccessWhy),
}

/// The open streams' one source of hints, one per hub process (held by its config, as the flags
/// are, `HubConfig::live`).
pub struct Live {
    sender: broadcast::Sender<Notice>,
    /// Set once the listener runs: without it a stream still sends what it read when it opened.
    listening: OnceLock<()>,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            sender: broadcast::channel(BACKLOG).0,
            listening: OnceLock::new(),
        }
    }
}

impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Live")
            .field("listening", &self.listening.get().is_some())
            .finish_non_exhaustive()
    }
}

/// The hint `payload` on `channel` names, if it names one: an append's `tenant account seq`, or
/// any change of a flag's rules.
pub fn notice(channel: &str, payload: &str) -> Option<Notice> {
    if channel == crate::ops::flags::service::CHANGED {
        return Some(Notice::Everyone(AccessWhy::Flag));
    }
    if channel != crate::engine::events::store::CHANNEL {
        return None;
    }
    let mut parts = payload.split(' ');
    let (Some(tenant), Some(account)) = (parts.next(), parts.next()) else {
        return None;
    };
    Some(Notice::Account {
        tenant: tenant.to_string(),
        account: account.to_string(),
    })
}

impl Live {
    /// Every hint from now on, for one stream.
    pub fn subscribe(&self) -> broadcast::Receiver<Notice> {
        self.sender.subscribe()
    }

    /// Hand `notice` to every open stream (the listener's, and a test's).
    pub fn tell(&self, notice: Notice) {
        // No stream open is no failure.
        let _ = self.sender.send(notice);
    }

    /// What the hub does at start: listen on `url` for every append and every change of a flag's
    /// rules, for as long as the hub runs. Once per process.
    pub async fn serve(self: &Arc<Self>, url: &str) -> BridgeResult<()> {
        if self.listening.set(()).is_err() {
            return Ok(());
        }
        let mut listener = sqlx::postgres::PgListener::connect(url)
            .await
            .map_err(crate::engine::store::store_error)?;
        listener
            .listen_all([
                crate::engine::events::store::CHANNEL,
                crate::ops::flags::service::CHANGED,
            ])
            .await
            .map_err(crate::engine::store::store_error)?;
        let live = Arc::clone(self);
        tokio::spawn(async move {
            loop {
                match listener.try_recv().await {
                    Ok(Some(hint)) => {
                        if let Some(notice) = notice(hint.channel(), hint.payload()) {
                            live.tell(notice);
                        }
                    }
                    // Reconnected: a hint may have been missed, so every stream reads again.
                    Ok(None) => {
                        tracing::warn!(target: "hub", "events: the live listener reconnected");
                        live.tell(Notice::Everyone(AccessWhy::Flag));
                    }
                    Err(error) => {
                        tracing::error!(target: "hub", "events: live hints unavailable: {error}");
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                }
            }
        });
        Ok(())
    }
}

/// What one open stream still has to send, and where it reads from.
struct Watch {
    events: Events,
    tenant: String,
    account: String,
    /// The last kept event sent.
    cursor: i64,
    /// Read and not yet sent, oldest first.
    queue: VecDeque<Sent>,
    hints: broadcast::Receiver<Notice>,
}

/// One kept event as the stream sends it: `id` its `seq`, so a reconnect resumes after it.
fn sent(event: &Event) -> Sent {
    Sent::default()
        .id(event.seq.to_string())
        .json_data(event)
        .unwrap_or_else(|_| Sent::default().comment("unreadable event"))
}

/// What every stream is told when a flag's rules change: an event kept nowhere, so no `id`.
fn told(why: AccessWhy, cursor: i64) -> Sent {
    let happened = why.happened();
    let event = worded(Event {
        seq: cursor,
        kind: happened.kind.id().to_string(),
        actor: EventActor {
            kind: happened.actor_kind.id().to_string(),
            id: happened.actor.id.to_string(),
            name: happened.actor.name.to_string(),
        },
        subject: None,
        session: None,
        client: None,
        facts: happened.facts,
        words: String::new(),
        link: None,
        at: crate::engine::system::now_secs(),
    });
    Sent::default()
        .json_data(&event)
        .unwrap_or_else(|_| Sent::default().comment("unreadable event"))
}

impl Watch {
    /// Read the account's events after the cursor into the queue.
    async fn read(&mut self) {
        match self
            .events
            .since(&self.tenant, &self.account, self.cursor, LIMIT_MAX)
            .await
        {
            Ok(read) => {
                for event in read {
                    self.cursor = self.cursor.max(event.seq);
                    self.queue.push_back(sent(&event));
                }
            }
            Err(error) => tracing::error!(target: "hub", "events: live read: {}", error.message),
        }
    }

    async fn next(mut self) -> Option<(Result<Sent, Infallible>, Self)> {
        loop {
            if let Some(event) = self.queue.pop_front() {
                return Some((Ok(event), self));
            }
            match self.hints.recv().await {
                Ok(Notice::Account { tenant, account })
                    if tenant == self.tenant && account == self.account =>
                {
                    self.read().await;
                }
                Ok(Notice::Account { .. }) => {}
                Ok(Notice::Everyone(why)) => {
                    // Whatever was missed first, then the word for everyone.
                    self.read().await;
                    self.queue.push_back(told(why, self.cursor));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => self.read().await,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }
}

/// `account`'s stream of `tenant` after `after`, live: what is kept after the cursor first, then
/// each event as it is appended, kept alive every 15 seconds.
pub(crate) async fn watch(
    live: &Live,
    store: Store,
    tenant: &str,
    account: &str,
    after: i64,
) -> Response {
    // Told of appends from before the first read, so none falls between the read and the wait.
    let hints = live.subscribe();
    let mut watch = Watch {
        events: Events::new(store),
        tenant: tenant.to_string(),
        account: account.to_string(),
        cursor: after.max(0),
        queue: VecDeque::new(),
        hints,
    };
    watch.read().await;
    (
        [(header::CACHE_CONTROL, "no-store")],
        Sse::new(futures_util::stream::unfold(watch, Watch::next))
            .keep_alive(KeepAlive::new().interval(Duration::from_secs(15))),
    )
        .into_response()
}
