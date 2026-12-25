//! The errors' Postgres: `observe_errors` (migration 0074), through SeaQuery (ADR 0023 point 3).
//! No decisions here.

use devagotchi_contracts::BridgeResult;
use sea_query::{Alias, Expr, ExprTrait, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::Row as _;

use super::model::ErrorRecord;
use crate::engine::store::{Store, transaction};

#[derive(Iden, Clone, Copy)]
enum ObserveErrors {
    Table,
    Id,
    AtMs,
    RequestId,
    Surface,
    Place,
    Code,
    Domain,
    Status,
    Account,
    Tenant,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

fn big(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// One error as read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub at_ms: u64,
    pub request_id: String,
    pub surface: String,
    pub place: String,
    pub code: String,
    pub domain: String,
    pub status: u16,
    pub account: Option<String>,
}

/// Keep `errors`.
pub async fn put(store: &Store, errors: &[ErrorRecord]) -> BridgeResult<()> {
    let mut insert = Query::insert()
        .into_table(ObserveErrors::Table)
        .columns([
            ObserveErrors::AtMs,
            ObserveErrors::RequestId,
            ObserveErrors::Surface,
            ObserveErrors::Place,
            ObserveErrors::Code,
            ObserveErrors::Domain,
            ObserveErrors::Status,
            ObserveErrors::Account,
            ObserveErrors::Tenant,
        ])
        .to_owned();
    for error in errors {
        insert.values_panic([
            big(error.at_ms).into(),
            error.request_id.chars().take(64).collect::<String>().into(),
            error.surface.into(),
            error.place.chars().take(200).collect::<String>().into(),
            error.code.clone().into(),
            error.domain.clone().into(),
            i32::from(error.status).into(),
            error.account.clone().into(),
            error.tenant.clone().into(),
        ]);
    }
    let (sql, values) = insert.build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        sqlx::query_with(built(sql.clone()), values.clone())
            .execute(connection)
            .await?;
        Ok(())
    })
}

/// Each code, domain and surface since `since_ms`: how many, and the newest's time.
pub async fn codes(
    store: &Store,
    since_ms: u64,
) -> BridgeResult<Vec<(String, String, String, u64, u64)>> {
    let (sql, values) = Query::select()
        .columns([
            ObserveErrors::Code,
            ObserveErrors::Domain,
            ObserveErrors::Surface,
        ])
        .expr_as(Expr::col(ObserveErrors::Id).count(), Alias::new("n"))
        .expr_as(Expr::col(ObserveErrors::AtMs).max(), Alias::new("last"))
        .from(ObserveErrors::Table)
        .and_where(Expr::col(ObserveErrors::AtMs).gte(big(since_ms)))
        .group_by_columns([
            ObserveErrors::Code,
            ObserveErrors::Domain,
            ObserveErrors::Surface,
        ])
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        let rows = sqlx::query_with(built(sql.clone()), values.clone())
            .fetch_all(connection)
            .await?;
        let mut counted = Vec::new();
        for row in &rows {
            counted.push((
                row.try_get("code")?,
                row.try_get("domain")?,
                row.try_get("surface")?,
                u64::try_from(row.try_get::<i64, _>("n")?).unwrap_or_default(),
                u64::try_from(row.try_get::<i64, _>("last")?).unwrap_or_default(),
            ));
        }
        Ok(counted)
    })
}

/// How many errors since `since_ms` were the hub's own failures (5xx).
pub async fn failures(store: &Store, since_ms: u64) -> BridgeResult<u64> {
    let (sql, values) = Query::select()
        .expr_as(Expr::col(ObserveErrors::Id).count(), Alias::new("n"))
        .from(ObserveErrors::Table)
        .and_where(Expr::col(ObserveErrors::AtMs).gte(big(since_ms)))
        .and_where(Expr::col(ObserveErrors::Status).gte(500))
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        let row = sqlx::query_with(built(sql.clone()), values.clone())
            .fetch_one(connection)
            .await?;
        Ok(u64::try_from(row.try_get::<i64, _>("n")?).unwrap_or_default())
    })
}

/// How many of each code in each step of `step_ms` since `since_ms`, by the step's index.
pub async fn steps(
    store: &Store,
    since_ms: u64,
    step_ms: u64,
) -> BridgeResult<Vec<(i64, String, u64)>> {
    let bucket = Expr::col(ObserveErrors::AtMs)
        .sub(big(since_ms))
        .div(big(std::cmp::Ord::max(step_ms, 1)));
    let (sql, values) = Query::select()
        .expr_as(bucket, Alias::new("step"))
        .column(ObserveErrors::Code)
        .expr_as(Expr::col(ObserveErrors::Id).count(), Alias::new("n"))
        .from(ObserveErrors::Table)
        .and_where(Expr::col(ObserveErrors::AtMs).gte(big(since_ms)))
        // By the step's output name: the same expression written twice binds its values twice.
        .add_group_by([
            Expr::col(Alias::new("step")),
            Expr::col(ObserveErrors::Code),
        ])
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        let rows = sqlx::query_with(built(sql.clone()), values.clone())
            .fetch_all(connection)
            .await?;
        let mut counted = Vec::new();
        for row in &rows {
            counted.push((
                row.try_get("step")?,
                row.try_get("code")?,
                u64::try_from(row.try_get::<i64, _>("n")?).unwrap_or_default(),
            ));
        }
        Ok(counted)
    })
}

/// The newest `most` errors since `since_ms`, or every error of request `request`, newest first.
pub async fn newest(
    store: &Store,
    since_ms: u64,
    request: Option<&str>,
    most: u64,
) -> BridgeResult<Vec<Kept>> {
    let mut select = Query::select()
        .columns([
            ObserveErrors::AtMs,
            ObserveErrors::RequestId,
            ObserveErrors::Surface,
            ObserveErrors::Place,
            ObserveErrors::Code,
            ObserveErrors::Domain,
            ObserveErrors::Status,
            ObserveErrors::Account,
        ])
        .from(ObserveErrors::Table)
        .order_by(ObserveErrors::AtMs, Order::Desc)
        .order_by(ObserveErrors::Id, Order::Desc)
        .limit(most)
        .to_owned();
    match request {
        Some(request) => select.and_where(Expr::col(ObserveErrors::RequestId).eq(request)),
        None => select.and_where(Expr::col(ObserveErrors::AtMs).gte(big(since_ms))),
    };
    let (sql, values) = select.build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        let rows = sqlx::query_with(built(sql.clone()), values.clone())
            .fetch_all(connection)
            .await?;
        let mut kept = Vec::new();
        for row in &rows {
            kept.push(Kept {
                at_ms: u64::try_from(row.try_get::<i64, _>("at_ms")?).unwrap_or_default(),
                request_id: row.try_get("request_id")?,
                surface: row.try_get("surface")?,
                place: row.try_get("place")?,
                code: row.try_get("code")?,
                domain: row.try_get("domain")?,
                status: u16::try_from(row.try_get::<i32, _>("status")?).unwrap_or_default(),
                account: row.try_get("account")?,
            });
        }
        Ok(kept)
    })
}

/// Errors from before `before_ms` gone, and the oldest past the newest `most`.
pub async fn prune(store: &Store, before_ms: u64, most: u64) -> BridgeResult<()> {
    let (old, old_values) = Query::delete()
        .from_table(ObserveErrors::Table)
        .and_where(Expr::col(ObserveErrors::AtMs).lt(big(before_ms)))
        .build_sqlx(PostgresQueryBuilder);
    let (cut, cut_values) = Query::select()
        .column(ObserveErrors::Id)
        .from(ObserveErrors::Table)
        .order_by(ObserveErrors::Id, Order::Desc)
        .offset(most)
        .limit(1)
        .build_sqlx(PostgresQueryBuilder);
    transaction!(store, |connection| {
        sqlx::query_with(built(old.clone()), old_values.clone())
            .execute(&mut *connection)
            .await?;
        if let Some(past) = sqlx::query_with(built(cut.clone()), cut_values.clone())
            .fetch_optional(&mut *connection)
            .await?
        {
            let id: i64 = past.try_get(0)?;
            let (sql, values) = Query::delete()
                .from_table(ObserveErrors::Table)
                .and_where(Expr::col(ObserveErrors::Id).lte(id))
                .build_sqlx(PostgresQueryBuilder);
            sqlx::query_with(built(sql), values)
                .execute(&mut *connection)
                .await?;
        }
        Ok(())
    })
}
