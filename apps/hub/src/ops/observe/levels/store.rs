//! The levels' Postgres: `observe_levels` (migration 0074), read and written inside the caller's
//! transaction through SeaQuery (ADR 0023 point 3). No decisions here.

use sea_query::{Cond, Expr, ExprTrait, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::model::Kept;
use crate::engine::store::{secs, unsecs};

#[derive(Iden, Clone, Copy)]
enum ObserveLevels {
    Table,
    Id,
    Level,
    Account,
    TurnedOnBy,
    StartedAt,
    EndsAt,
    EndedAt,
    EndedBy,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

const COLUMNS: [ObserveLevels; 8] = [
    ObserveLevels::Id,
    ObserveLevels::Level,
    ObserveLevels::Account,
    ObserveLevels::TurnedOnBy,
    ObserveLevels::StartedAt,
    ObserveLevels::EndsAt,
    ObserveLevels::EndedAt,
    ObserveLevels::EndedBy,
];

fn kept(row: &sqlx::any::AnyRow) -> Result<Kept, sqlx::Error> {
    Ok(Kept {
        id: row.try_get("id")?,
        level: u8::try_from(row.try_get::<i16, _>("level")?).unwrap_or(2),
        account: row.try_get("account")?,
        by: row.try_get("turned_on_by")?,
        started_at: unsecs(row.try_get("started_at")?),
        ends_at: unsecs(row.try_get("ends_at")?),
        ended_at: row.try_get::<Option<i64>, _>("ended_at")?.map(unsecs),
        ended_by: row.try_get("ended_by")?,
    })
}

/// Every window still on at `now`, the one ending first first.
pub async fn open(connection: &mut AnyConnection, now: u64) -> Result<Vec<Kept>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns(COLUMNS)
        .from(ObserveLevels::Table)
        .and_where(Expr::col(ObserveLevels::EndedAt).is_null())
        .and_where(Expr::col(ObserveLevels::EndsAt).gt(secs(now)))
        .order_by(ObserveLevels::EndsAt, Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter().map(kept).collect()
}

/// The `most` windows that ended by `now` (turned off or run out), newest first.
pub async fn ended(
    connection: &mut AnyConnection,
    now: u64,
    most: u64,
) -> Result<Vec<Kept>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns(COLUMNS)
        .from(ObserveLevels::Table)
        .cond_where(
            Cond::any()
                .add(Expr::col(ObserveLevels::EndedAt).is_not_null())
                .add(Expr::col(ObserveLevels::EndsAt).lte(secs(now))),
        )
        .order_by(ObserveLevels::Id, Order::Desc)
        .limit(most)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter().map(kept).collect()
}

/// A window of `level` (for `account` at level 2) turned on by `by` from `at` until `ends_at`.
pub async fn put(
    connection: &mut AnyConnection,
    level: u8,
    account: Option<&str>,
    by: &str,
    at: u64,
    ends_at: u64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(ObserveLevels::Table)
        .columns([
            ObserveLevels::Level,
            ObserveLevels::Account,
            ObserveLevels::TurnedOnBy,
            ObserveLevels::StartedAt,
            ObserveLevels::EndsAt,
        ])
        .values_panic([
            i16::from(level).into(),
            account.map(str::to_string).into(),
            by.into(),
            secs(at).into(),
            secs(ends_at).into(),
        ])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// Every open window of `level` (for `account` at level 2) ended at `at` by `by`: how many.
pub async fn end(
    connection: &mut AnyConnection,
    level: u8,
    account: Option<&str>,
    by: &str,
    at: u64,
) -> Result<u64, sqlx::Error> {
    let mut update = Query::update()
        .table(ObserveLevels::Table)
        .values([
            (ObserveLevels::EndedAt, secs(at).into()),
            (ObserveLevels::EndedBy, by.into()),
        ])
        .and_where(Expr::col(ObserveLevels::Level).eq(i16::from(level)))
        .and_where(Expr::col(ObserveLevels::EndedAt).is_null())
        .and_where(Expr::col(ObserveLevels::EndsAt).gt(secs(at)))
        .to_owned();
    if let Some(account) = account {
        update.and_where(Expr::col(ObserveLevels::Account).eq(account));
    }
    let (sql, values) = update.build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected())
}

/// Windows that ended before `before` gone.
pub async fn prune(connection: &mut AnyConnection, before: u64) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(ObserveLevels::Table)
        .and_where(Expr::col(ObserveLevels::EndsAt).lt(secs(before)))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}
