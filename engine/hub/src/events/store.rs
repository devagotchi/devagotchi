//! Events's Postgres: `events_stream`, read and written inside the caller's transaction
//! (`.ai/patterns/persistence.md`). No decisions here.

use sqlx::{AnyConnection, Row};

use super::model::{Event, Happened};
use crate::store::{secs, unsecs};

/// The channel every insert notifies, for live readers (E3).
pub const CHANNEL: &str = "devagotchi_events";

/// Append `happened` for `account` of `tenant` at `now`, in the caller's transaction (already
/// scoped to `tenant`): its `seq`. Live readers are told on commit.
pub(crate) async fn append_in(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
    happened: &Happened<'_>,
    now: u64,
) -> Result<i64, sqlx::Error> {
    let words = happened.kind.words(happened.subject, happened.detail);
    let subject: String = happened.subject.chars().take(200).collect();
    let seq: i64 = sqlx::query_scalar(
        "INSERT INTO events_stream (tenant_id, account, kind, subject, words, link, at)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING seq",
    )
    .bind(tenant)
    .bind(account)
    .bind(happened.kind.id())
    .bind(&subject)
    .bind(&words)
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

/// `account`'s events of `tenant` after `after`, oldest first, at most `limit`, in the caller's
/// transaction (already scoped to `tenant`).
pub(crate) async fn since_in(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
    after: i64,
    limit: i64,
) -> Result<Vec<Event>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT seq, kind, subject, words, link, at FROM events_stream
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
            Ok(Event {
                seq: row.try_get(0)?,
                kind: row.try_get(1)?,
                subject: row.try_get(2)?,
                words: row.try_get(3)?,
                link: row.try_get(4)?,
                at: unsecs(row.try_get(5)?),
            })
        })
        .collect()
}
