//! Events's Postgres: `events_stream`, read and written inside the caller's transaction
//! (`.ai/engine/patterns/persistence.md`). No decisions here.

use sqlx::{AnyConnection, Row};

use super::model::{Event, EventActor, EventSubject, Happened};
use crate::engine::store::{secs, unsecs};

/// The channel every append notifies, for live readers (E3): ids only, a hint to read.
pub const CHANNEL: &str = "devagotchi_events";

/// A name or id as a column holds it: at most 200 characters.
fn cut(text: &str) -> String {
    text.chars().take(200).collect()
}

/// Append `happened` for `account` of `tenant` at `now`, in the caller's transaction (already
/// scoped to `tenant`): its `seq`. It first takes the account's advisory lock, held until the
/// transaction ends, so the account's appends commit in `seq` order and a reader's cursor never
/// passes an event still to commit (the migration says why). Live readers are told on commit.
pub(crate) async fn append_in(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
    happened: &Happened<'_>,
    now: u64,
) -> Result<i64, sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))::text")
        .bind(format!("devagotchi.events {tenant} {account}"))
        .execute(&mut *connection)
        .await?;
    let acting = happened.acting;
    let seq: i64 = sqlx::query_scalar(
        "INSERT INTO events_stream (tenant_id, account, kind, actor_kind, actor_id, actor_name,
           subject_id, subject_name, session, client, facts, link, at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::jsonb, $12, $13) RETURNING seq",
    )
    .bind(tenant)
    .bind(account)
    .bind(happened.kind.id())
    .bind(happened.actor_kind.id())
    .bind(cut(happened.actor.id))
    .bind(cut(happened.actor.name))
    .bind(happened.subject.map(|subject| cut(subject.id)))
    .bind(happened.subject.map(|subject| cut(subject.name)))
    .bind(acting.and_then(|acting| acting.session.as_deref().map(cut)))
    .bind(acting.and_then(|acting| acting.client.as_deref().map(cut)))
    .bind(happened.facts.to_string())
    .bind(happened.link)
    .bind(secs(now))
    .fetch_one(&mut *connection)
    .await?;
    sqlx::query("SELECT pg_notify($1, $2)")
        .bind(CHANNEL)
        .bind(format!("{tenant} {account} {seq}"))
        .execute(&mut *connection)
        .await?;
    Ok(seq)
}

/// The `seq` of `account`'s latest event of `tenant` (0 when it has none), in the caller's
/// transaction (already scoped to `tenant`): where a stream asked from now starts.
pub(crate) async fn latest_in(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM events_stream WHERE tenant_id = $1 AND account = $2",
    )
    .bind(tenant)
    .bind(account)
    .fetch_one(&mut *connection)
    .await
}

/// `account`'s events of `tenant` after `after`, oldest first, at most `limit`, in the caller's
/// transaction (already scoped to `tenant`). Their words are not written yet
/// (`model::worded`).
pub(crate) async fn since_in(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
    after: i64,
    limit: i64,
) -> Result<Vec<Event>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT seq, kind, actor_kind, actor_id, actor_name, subject_id, subject_name, session,
           client, facts::text, link, at
         FROM events_stream
         WHERE tenant_id = $1 AND account = $2 AND seq > $3 ORDER BY seq LIMIT $4",
    )
    .bind(tenant)
    .bind(account)
    .bind(after)
    .bind(limit)
    .fetch_all(&mut *connection)
    .await?;
    rows.iter()
        .map(|row| {
            let subject_id: Option<String> = row.try_get(5)?;
            let subject_name: Option<String> = row.try_get(6)?;
            let facts: String = row.try_get(9)?;
            Ok(Event {
                seq: row.try_get(0)?,
                kind: row.try_get(1)?,
                actor: EventActor {
                    kind: row.try_get(2)?,
                    id: row.try_get(3)?,
                    name: row.try_get(4)?,
                },
                subject: subject_id.map(|id| EventSubject {
                    id,
                    name: subject_name.unwrap_or_default(),
                }),
                session: row.try_get(7)?,
                client: row.try_get(8)?,
                facts: serde_json::from_str(&facts)
                    .map_err(|error| sqlx::Error::Decode(Box::new(error)))?,
                words: String::new(),
                link: row.try_get(10)?,
                at: unsecs(row.try_get(11)?),
            })
        })
        .collect()
}
