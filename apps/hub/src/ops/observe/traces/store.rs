//! The traces' Postgres: `observe_traces` (migration 0074), through SeaQuery (ADR 0023 point 3).
//! No decisions here.

use devagotchi_contracts::BridgeResult;
use sea_query::{Expr, ExprTrait, Iden, OnConflict, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::Row as _;

use super::model::{KeptBecause, Trace};
use crate::engine::store::{Store, transaction};

#[derive(Iden, Clone, Copy)]
enum ObserveTraces {
    Table,
    RequestId,
    AtMs,
    DurationUs,
    Method,
    Route,
    Status,
    Account,
    Tenant,
    Kept,
    Spans,
    Lines,
    Dropped,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

fn big(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Keep `traces`; one whose request id is kept already is left as it is.
pub async fn put(store: &Store, traces: &[Trace]) -> BridgeResult<()> {
    let mut insert = Query::insert()
        .into_table(ObserveTraces::Table)
        .columns([
            ObserveTraces::RequestId,
            ObserveTraces::AtMs,
            ObserveTraces::DurationUs,
            ObserveTraces::Method,
            ObserveTraces::Route,
            ObserveTraces::Status,
            ObserveTraces::Account,
            ObserveTraces::Tenant,
            ObserveTraces::Kept,
            ObserveTraces::Spans,
            ObserveTraces::Lines,
            ObserveTraces::Dropped,
        ])
        .to_owned();
    for trace in traces {
        insert.values_panic([
            trace.request_id.clone().into(),
            big(trace.at_ms).into(),
            big(trace.duration_us).into(),
            trace.method.chars().take(16).collect::<String>().into(),
            trace.route.clone().into(),
            i32::from(trace.status).into(),
            trace.account.clone().into(),
            trace.tenant.clone().into(),
            trace.kept.as_str().into(),
            serde_json::to_string(&trace.spans)
                .unwrap_or_else(|_| "[]".into())
                .into(),
            serde_json::to_string(&trace.lines)
                .unwrap_or_else(|_| "[]".into())
                .into(),
            i32::try_from(trace.dropped).unwrap_or(i32::MAX).into(),
        ]);
    }
    let (sql, values) = insert
        .on_conflict(
            OnConflict::column(ObserveTraces::RequestId)
                .do_nothing()
                .to_owned(),
        )
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        sqlx::query_with(built(sql.clone()), values.clone())
            .execute(connection)
            .await?;
        Ok(())
    })
}

/// The trace of request `id`, if it is kept.
pub async fn get(store: &Store, id: &str) -> BridgeResult<Option<Trace>> {
    let (sql, values) = Query::select()
        .columns([
            ObserveTraces::RequestId,
            ObserveTraces::AtMs,
            ObserveTraces::DurationUs,
            ObserveTraces::Method,
            ObserveTraces::Route,
            ObserveTraces::Status,
            ObserveTraces::Account,
            ObserveTraces::Tenant,
            ObserveTraces::Kept,
            ObserveTraces::Spans,
            ObserveTraces::Lines,
            ObserveTraces::Dropped,
        ])
        .from(ObserveTraces::Table)
        .and_where(Expr::col(ObserveTraces::RequestId).eq(id))
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        let Some(row) = sqlx::query_with(built(sql.clone()), values.clone())
            .fetch_optional(connection)
            .await?
        else {
            return Ok(None);
        };
        let spans: String = row.try_get("spans")?;
        let lines: String = row.try_get("lines")?;
        Ok(Some(Trace {
            request_id: row.try_get("request_id")?,
            at_ms: u64::try_from(row.try_get::<i64, _>("at_ms")?).unwrap_or_default(),
            duration_us: u64::try_from(row.try_get::<i64, _>("duration_us")?).unwrap_or_default(),
            method: row.try_get("method")?,
            route: row.try_get("route")?,
            status: u16::try_from(row.try_get::<i32, _>("status")?).unwrap_or_default(),
            account: row.try_get("account")?,
            tenant: row.try_get("tenant")?,
            kept: KeptBecause::parse(&row.try_get::<String, _>("kept")?),
            spans: serde_json::from_str(&spans).unwrap_or_default(),
            lines: serde_json::from_str(&lines).unwrap_or_default(),
            dropped: u32::try_from(row.try_get::<i32, _>("dropped")?).unwrap_or_default(),
        }))
    })
}

/// Traces from before `before_ms` gone, and the oldest past the newest `most`.
pub async fn prune(store: &Store, before_ms: u64, most: u64) -> BridgeResult<()> {
    let (old, old_values) = Query::delete()
        .from_table(ObserveTraces::Table)
        .and_where(Expr::col(ObserveTraces::AtMs).lt(big(before_ms)))
        .build_sqlx(PostgresQueryBuilder);
    let (cut, cut_values) = Query::select()
        .column(ObserveTraces::AtMs)
        .from(ObserveTraces::Table)
        .order_by(ObserveTraces::AtMs, Order::Desc)
        .offset(most)
        .limit(1)
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        sqlx::query_with(built(old.clone()), old_values.clone())
            .execute(&mut *connection)
            .await?;
        let past = sqlx::query_with(built(cut.clone()), cut_values.clone())
            .fetch_optional(&mut *connection)
            .await?;
        if let Some(past) = past {
            let at: i64 = past.try_get(0)?;
            let (sql, values) = Query::delete()
                .from_table(ObserveTraces::Table)
                .and_where(Expr::col(ObserveTraces::AtMs).lte(at))
                .build_sqlx(PostgresQueryBuilder);
            sqlx::query_with(built(sql), values)
                .execute(&mut *connection)
                .await?;
        }
        Ok(())
    })
}
