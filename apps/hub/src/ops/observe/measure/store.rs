//! The measurements' Postgres: `observe_minutes` and `observe_hours` (migration 0074), read and
//! written inside the caller's transaction through SeaQuery (ADR 0023 point 3). No decisions here.

use sea_query::{Expr, ExprTrait, Iden, OnConflict, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::model::{Kind, Row, decode, encode};

#[derive(Iden, Clone, Copy)]
enum ObserveMinutes {
    Table,
    Minute,
    Process,
    Metric,
    Series,
    Kind,
    Count,
    Sum,
    Bounds,
    Buckets,
    Value,
}

#[derive(Iden, Clone, Copy)]
enum ObserveHours {
    Table,
    Hour,
    Metric,
    Series,
    Kind,
    Count,
    Sum,
    Bounds,
    Buckets,
    Value,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

fn count(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn row_of(row: &sqlx::any::AnyRow, at: &str) -> Result<Row, sqlx::Error> {
    let kind: String = row.try_get("kind")?;
    Ok(Row {
        at: row.try_get(at)?,
        metric: row.try_get("metric")?,
        series: row.try_get("series")?,
        kind: Kind::parse(&kind).unwrap_or(Kind::Level),
        count: u64::try_from(row.try_get::<i64, _>("count")?).unwrap_or_default(),
        sum: row.try_get("sum")?,
        bounds: decode(&row.try_get::<String, _>("bounds")?),
        buckets: decode(&row.try_get::<String, _>("buckets")?),
        value: row.try_get("value")?,
    })
}

/// What `process` already kept for `minute`.
pub async fn minute_of(
    connection: &mut AnyConnection,
    minute: i64,
    process: &str,
) -> Result<Vec<Row>, sqlx::Error> {
    let (sql, values) = minutes_select()
        .and_where(Expr::col(ObserveMinutes::Minute).eq(minute))
        .and_where(Expr::col(ObserveMinutes::Process).eq(process))
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter().map(|row| row_of(row, "minute")).collect()
}

fn minutes_select() -> sea_query::SelectStatement {
    Query::select()
        .columns([
            ObserveMinutes::Minute,
            ObserveMinutes::Metric,
            ObserveMinutes::Series,
            ObserveMinutes::Kind,
            ObserveMinutes::Count,
            ObserveMinutes::Sum,
            ObserveMinutes::Bounds,
            ObserveMinutes::Buckets,
            ObserveMinutes::Value,
        ])
        .from(ObserveMinutes::Table)
        .to_owned()
}

/// Keep `rows` as `process`'s, each replacing what it kept for the same minute and series.
pub async fn put_minutes(
    connection: &mut AnyConnection,
    process: &str,
    rows: &[Row],
) -> Result<(), sqlx::Error> {
    for chunk in rows.chunks(200) {
        let mut insert = Query::insert()
            .into_table(ObserveMinutes::Table)
            .columns([
                ObserveMinutes::Minute,
                ObserveMinutes::Process,
                ObserveMinutes::Metric,
                ObserveMinutes::Series,
                ObserveMinutes::Kind,
                ObserveMinutes::Count,
                ObserveMinutes::Sum,
                ObserveMinutes::Bounds,
                ObserveMinutes::Buckets,
                ObserveMinutes::Value,
            ])
            .to_owned();
        for row in chunk {
            insert.values_panic([
                row.at.into(),
                process.into(),
                row.metric.clone().into(),
                row.series.clone().into(),
                row.kind.as_str().into(),
                count(row.count).into(),
                row.sum.into(),
                encode(&row.bounds).into(),
                encode(&row.buckets).into(),
                row.value.into(),
            ]);
        }
        let (sql, values) = insert
            .on_conflict(
                OnConflict::columns([
                    ObserveMinutes::Minute,
                    ObserveMinutes::Process,
                    ObserveMinutes::Metric,
                    ObserveMinutes::Series,
                ])
                .update_columns([
                    ObserveMinutes::Kind,
                    ObserveMinutes::Count,
                    ObserveMinutes::Sum,
                    ObserveMinutes::Bounds,
                    ObserveMinutes::Buckets,
                    ObserveMinutes::Value,
                ])
                .to_owned(),
            )
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Every process's minute rows of `metrics` (none named: every metric) from `from` (inclusive) to
/// `to` (exclusive), oldest first, each with the process that kept it.
pub async fn minutes(
    connection: &mut AnyConnection,
    from: i64,
    to: i64,
    metrics: &[&str],
) -> Result<Vec<(String, Row)>, sqlx::Error> {
    let mut select = minutes_select()
        .column(ObserveMinutes::Process)
        .and_where(Expr::col(ObserveMinutes::Minute).gte(from))
        .and_where(Expr::col(ObserveMinutes::Minute).lt(to))
        .order_by(ObserveMinutes::Minute, Order::Asc)
        .to_owned();
    if !metrics.is_empty() {
        select.and_where(Expr::col(ObserveMinutes::Metric).is_in(metrics.iter().copied()));
    }
    let (sql, values) = select.build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| Ok((row.try_get("process")?, row_of(row, "minute")?)))
        .collect()
}

/// The hour rows of `metrics` from `from` (inclusive) to `to` (exclusive), oldest first.
pub async fn hours(
    connection: &mut AnyConnection,
    from: i64,
    to: i64,
    metrics: &[&str],
) -> Result<Vec<Row>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            ObserveHours::Hour,
            ObserveHours::Metric,
            ObserveHours::Series,
            ObserveHours::Kind,
            ObserveHours::Count,
            ObserveHours::Sum,
            ObserveHours::Bounds,
            ObserveHours::Buckets,
            ObserveHours::Value,
        ])
        .from(ObserveHours::Table)
        .and_where(Expr::col(ObserveHours::Hour).gte(from))
        .and_where(Expr::col(ObserveHours::Hour).lt(to))
        .and_where(Expr::col(ObserveHours::Metric).is_in(metrics.iter().copied()))
        .order_by(ObserveHours::Hour, Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter().map(|row| row_of(row, "hour")).collect()
}

/// The newest hour rolled up, if any.
pub async fn last_hour(connection: &mut AnyConnection) -> Result<Option<i64>, sqlx::Error> {
    let (sql, values) = Query::select()
        .expr(Expr::col(ObserveHours::Hour).max())
        .from(ObserveHours::Table)
        .build_sqlx(PostgresQueryBuilder);
    let row = sqlx::query_with(built(sql), values)
        .fetch_one(connection)
        .await?;
    row.try_get::<Option<i64>, _>(0)
}

/// The oldest minute kept, if any.
pub async fn first_minute(connection: &mut AnyConnection) -> Result<Option<i64>, sqlx::Error> {
    let (sql, values) = Query::select()
        .expr(Expr::col(ObserveMinutes::Minute).min())
        .from(ObserveMinutes::Table)
        .build_sqlx(PostgresQueryBuilder);
    let row = sqlx::query_with(built(sql), values)
        .fetch_one(connection)
        .await?;
    row.try_get::<Option<i64>, _>(0)
}

/// Keep `rows` as hour rows; an hour already rolled up is left as it is.
pub async fn put_hours(connection: &mut AnyConnection, rows: &[Row]) -> Result<(), sqlx::Error> {
    for chunk in rows.chunks(200) {
        let mut insert = Query::insert()
            .into_table(ObserveHours::Table)
            .columns([
                ObserveHours::Hour,
                ObserveHours::Metric,
                ObserveHours::Series,
                ObserveHours::Kind,
                ObserveHours::Count,
                ObserveHours::Sum,
                ObserveHours::Bounds,
                ObserveHours::Buckets,
                ObserveHours::Value,
            ])
            .to_owned();
        for row in chunk {
            insert.values_panic([
                row.at.into(),
                row.metric.clone().into(),
                row.series.clone().into(),
                row.kind.as_str().into(),
                count(row.count).into(),
                row.sum.into(),
                encode(&row.bounds).into(),
                encode(&row.buckets).into(),
                row.value.into(),
            ]);
        }
        let (sql, values) = insert
            .on_conflict(
                OnConflict::columns([
                    ObserveHours::Hour,
                    ObserveHours::Metric,
                    ObserveHours::Series,
                ])
                .do_nothing()
                .to_owned(),
            )
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Minute rows before `minutes_before` and hour rows before `hours_before` gone.
pub async fn prune(
    connection: &mut AnyConnection,
    minutes_before: i64,
    hours_before: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(ObserveMinutes::Table)
        .and_where(Expr::col(ObserveMinutes::Minute).lt(minutes_before))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    let (sql, values) = Query::delete()
        .from_table(ObserveHours::Table)
        .and_where(Expr::col(ObserveHours::Hour).lt(hours_before))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    Ok(())
}
