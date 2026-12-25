//! Telemetry's tables (migration 0051): the hub's start and how far the chain is counted, each
//! day's counts, the reports made and what sending did, and on a receiving hub the reports
//! taken. Every write is one transaction. Counting the chain reads only lines past the last
//! one counted, by its primary key, once an hour: nothing is written on a call's path.

use devagotchi_contracts::BridgeResult;
use sqlx::Row;

use super::service::Counted;
use crate::engine::store::{Store, secs, transaction, unsecs};

/// A report as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub day: String,
    pub id: String,
    pub body: String,
    pub made_at: u64,
    /// `waiting`, `sent` or `too_old`.
    pub state: String,
    pub tries: u32,
    pub tried_at: Option<u64>,
    pub endpoint: Option<String>,
    pub answer: Option<String>,
}

fn stored(row: &sqlx::any::AnyRow) -> Result<Stored, sqlx::Error> {
    let tries: i32 = row.try_get("tries")?;
    Ok(Stored {
        day: row.try_get("day")?,
        id: row.try_get("id")?,
        body: row.try_get("body")?,
        made_at: unsecs(row.try_get("made_at")?),
        state: row.try_get("state")?,
        tries: u32::try_from(tries).unwrap_or(0),
        tried_at: row.try_get::<Option<i64>, _>("tried_at")?.map(unsecs),
        endpoint: row.try_get("endpoint")?,
        answer: row.try_get("answer")?,
    })
}

/// When this hub first started with telemetry, written the first time it is asked; the chain
/// is counted from its line then, never before.
pub async fn started_at(store: &Store, now: u64) -> BridgeResult<u64> {
    transaction!(store, |connection| {
        sqlx::query(
            "INSERT INTO telemetry_hub (one, started_at, counted_seq)
             VALUES (true, $1, (SELECT COALESCE(MAX(seq), 0) FROM audit_entries))
             ON CONFLICT (one) DO NOTHING",
        )
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        let started: i64 = sqlx::query_scalar("SELECT started_at FROM telemetry_hub")
            .fetch_one(&mut *connection)
            .await?;
        Ok(unsecs(started))
    })
}

/// Fold the chain's new lines and `taken` (the calls by client and plugin) into the day's
/// counts, and move the counted line on. Returns how many lines were counted.
pub async fn fold(store: &Store, taken: &Counted) -> BridgeResult<u64> {
    transaction!(store, |connection| {
        let from: i64 = sqlx::query_scalar("SELECT counted_seq FROM telemetry_hub FOR UPDATE")
            .fetch_one(&mut *connection)
            .await?;
        let upto: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM audit_entries")
            .fetch_one(&mut *connection)
            .await?;
        if upto > from {
            sqlx::query(
                "INSERT INTO telemetry_counts (day, kind, key, count)
                 SELECT substr(at, 1, 10), 'call', left(tool || ' ' || outcome, 160), COUNT(*)
                 FROM audit_entries WHERE seq > $1 AND seq <= $2 GROUP BY 1, 3
                 ON CONFLICT (day, kind, key)
                 DO UPDATE SET count = telemetry_counts.count + EXCLUDED.count",
            )
            .bind(from)
            .bind(upto)
            .execute(&mut *connection)
            .await?;
            sqlx::query(
                "INSERT INTO telemetry_counts (day, kind, key, count)
                 SELECT substr(at, 1, 10), 'account', left(subject, 160), COUNT(*)
                 FROM audit_entries WHERE seq > $1 AND seq <= $2 AND via <> 'start'
                   AND subject <> 'hub' AND subject NOT LIKE 'device:%'
                 GROUP BY 1, 3
                 ON CONFLICT (day, kind, key)
                 DO UPDATE SET count = telemetry_counts.count + EXCLUDED.count",
            )
            .bind(from)
            .bind(upto)
            .execute(&mut *connection)
            .await?;
            sqlx::query("UPDATE telemetry_hub SET counted_seq = $1")
                .bind(upto)
                .execute(&mut *connection)
                .await?;
        }
        for ((day, kind, key), count) in taken {
            sqlx::query(
                "INSERT INTO telemetry_counts (day, kind, key, count) VALUES ($1, $2, $3, $4)
                 ON CONFLICT (day, kind, key)
                 DO UPDATE SET count = telemetry_counts.count + EXCLUDED.count",
            )
            .bind(day)
            .bind(*kind)
            .bind(key)
            .bind(secs(*count))
            .execute(&mut *connection)
            .await?;
        }
        Ok(u64::try_from(upto - from).unwrap_or(0))
    })
}

/// Telemetry is off: no report waits to be sent, no count is kept, and the chain counts from
/// its newest line if it is turned on again.
pub async fn idle(store: &Store) -> BridgeResult<()> {
    transaction!(store, |connection| {
        sqlx::query("DELETE FROM telemetry_reports WHERE state = 'waiting'")
            .execute(&mut *connection)
            .await?;
        sqlx::query("DELETE FROM telemetry_counts")
            .execute(&mut *connection)
            .await?;
        sqlx::query(
            "UPDATE telemetry_hub SET counted_seq = (SELECT COALESCE(MAX(seq), 0) FROM audit_entries)",
        )
        .execute(&mut *connection)
        .await?;
        Ok(())
    })
}

/// The counts kept for `day`: kind, key and count.
pub async fn counts(store: &Store, day: &str) -> BridgeResult<Vec<(String, String, u64)>> {
    transaction!(store, |connection| {
        let rows = sqlx::query(
            "SELECT kind, key, count FROM telemetry_counts WHERE day = $1 ORDER BY kind, key",
        )
        .bind(day)
        .fetch_all(&mut *connection)
        .await?;
        let mut counts = Vec::with_capacity(rows.len());
        for row in rows {
            let count: i64 = row.try_get("count")?;
            counts.push((row.try_get("kind")?, row.try_get("key")?, unsecs(count)));
        }
        Ok(counts)
    })
}

/// Keep `day`'s report, unless one is kept already. Returns whether this one was.
pub async fn keep(store: &Store, day: &str, id: &str, body: &str, now: u64) -> BridgeResult<bool> {
    transaction!(store, |connection| {
        let kept = sqlx::query(
            "INSERT INTO telemetry_reports (day, id, body, made_at) VALUES ($1, $2, $3, $4)
             ON CONFLICT (day) DO NOTHING",
        )
        .bind(day)
        .bind(id)
        .bind(body)
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        Ok(kept.rows_affected() == 1)
    })
}

/// Whether `day`'s report is made.
pub async fn made(store: &Store, day: &str) -> BridgeResult<bool> {
    transaction!(store, |connection| {
        let found: Option<String> =
            sqlx::query_scalar("SELECT day FROM telemetry_reports WHERE day = $1")
                .bind(day)
                .fetch_optional(&mut *connection)
                .await?;
        Ok(found.is_some())
    })
}

/// Reports still waiting from `oldest` on, oldest first; those before it are marked too old.
pub async fn waiting(store: &Store, oldest: &str) -> BridgeResult<Vec<Stored>> {
    transaction!(store, |connection| {
        sqlx::query(
            "UPDATE telemetry_reports SET state = 'too_old' WHERE state = 'waiting' AND day < $1",
        )
        .bind(oldest)
        .execute(&mut *connection)
        .await?;
        let rows = sqlx::query(
            "SELECT day, id, body, made_at, state, tries, tried_at, endpoint, answer
             FROM telemetry_reports WHERE state = 'waiting' ORDER BY day LIMIT 8",
        )
        .fetch_all(&mut *connection)
        .await?;
        Ok(rows.iter().map(stored).collect::<Result<Vec<_>, _>>()?)
    })
}

/// What sending `day`'s report did: `sent`, and what the endpoint answered.
pub async fn tried(
    store: &Store,
    day: &str,
    sent: bool,
    endpoint: &str,
    answer: &str,
    now: u64,
) -> BridgeResult<()> {
    let answer: String = answer.chars().take(512).collect();
    transaction!(store, |connection| {
        sqlx::query(
            "UPDATE telemetry_reports SET state = CASE WHEN $2 THEN 'sent' ELSE state END,
               tries = tries + 1, tried_at = $3, endpoint = $4, answer = $5
             WHERE day = $1 AND state = 'waiting'",
        )
        .bind(day)
        .bind(sent)
        .bind(secs(now))
        .bind(endpoint)
        .bind(&answer)
        .execute(&mut *connection)
        .await?;
        Ok(())
    })
}

/// Every report kept, newest first.
pub async fn reports(store: &Store) -> BridgeResult<Vec<Stored>> {
    transaction!(store, |connection| {
        let rows = sqlx::query(
            "SELECT day, id, body, made_at, state, tries, tried_at, endpoint, answer
             FROM telemetry_reports ORDER BY day DESC LIMIT 100",
        )
        .fetch_all(&mut *connection)
        .await?;
        Ok(rows.iter().map(stored).collect::<Result<Vec<_>, _>>()?)
    })
}

/// Drop counts before `counts_from` and reports before `reports_from`.
pub async fn prune(store: &Store, counts_from: &str, reports_from: &str) -> BridgeResult<()> {
    transaction!(store, |connection| {
        sqlx::query("DELETE FROM telemetry_counts WHERE day < $1")
            .bind(counts_from)
            .execute(&mut *connection)
            .await?;
        sqlx::query("DELETE FROM telemetry_reports WHERE day < $1")
            .bind(reports_from)
            .execute(&mut *connection)
            .await?;
        Ok(())
    })
}

/// This install's id (migration 0070): made the first time it is asked, and the same after.
pub async fn install_id(store: &Store, now: u64) -> BridgeResult<String> {
    transaction!(store, |connection| {
        sqlx::query(
            "INSERT INTO telemetry_install (one, made_at) VALUES (true, $1)
             ON CONFLICT (one) DO NOTHING",
        )
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        Ok(sqlx::query_scalar("SELECT id FROM telemetry_install")
            .fetch_one(&mut *connection)
            .await?)
    })
}

/// Replace this install's id with a new random one (its owner's choice, on `/admin/telemetry`):
/// the reports already made keep the id they were made with. Returns the new id.
pub async fn reset_install(store: &Store, now: u64) -> BridgeResult<String> {
    transaction!(store, |connection| {
        sqlx::query(
            "INSERT INTO telemetry_install (one, made_at) VALUES (true, $1)
             ON CONFLICT (one) DO UPDATE
               SET id = replace(gen_random_uuid()::text, '-', ''), made_at = EXCLUDED.made_at",
        )
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        Ok(sqlx::query_scalar("SELECT id FROM telemetry_install")
            .fetch_one(&mut *connection)
            .await?)
    })
}

/// How many boards the hub holds, every tenant's (`telemetry_boards()`, migration 0070).
pub async fn boards(store: &Store) -> BridgeResult<u64> {
    transaction!(store, |connection| {
        let boards: i64 = sqlx::query_scalar("SELECT devagotchi.telemetry_boards()")
            .fetch_one(&mut *connection)
            .await?;
        Ok(unsecs(boards))
    })
}

/// A report another hub sent, as it is kept.
pub struct Taken<'a> {
    pub id: &'a str,
    pub day: &'a str,
    pub install: &'a str,
    pub body: &'a str,
}

/// Keep a report another hub sent, by its id; a repeat replaces it.
pub async fn receive(store: &Store, taken: &Taken<'_>, now: u64) -> BridgeResult<()> {
    transaction!(store, |connection| {
        sqlx::query(
            "INSERT INTO telemetry_received (id, day, body, received_at, install)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (id) DO UPDATE SET day = EXCLUDED.day, body = EXCLUDED.body,
               received_at = EXCLUDED.received_at, install = EXCLUDED.install",
        )
        .bind(taken.id)
        .bind(taken.day)
        .bind(taken.body)
        .bind(secs(now))
        .bind(taken.install)
        .execute(&mut *connection)
        .await?;
        Ok(())
    })
}

/// The reports received for the days from `from` on, newest day first: day and body.
pub async fn received(store: &Store, from: &str) -> BridgeResult<Vec<(String, String)>> {
    transaction!(store, |connection| {
        let rows = sqlx::query(
            "SELECT day, body FROM telemetry_received WHERE day >= $1 ORDER BY day DESC, id LIMIT 100000",
        )
        .bind(from)
        .fetch_all(&mut *connection)
        .await?;
        let mut received = Vec::with_capacity(rows.len());
        for row in rows {
            received.push((row.try_get("day")?, row.try_get("body")?));
        }
        Ok(received)
    })
}
