//! The requests' Postgres: `feedback_requests` and `feedback_request_sources` (migration 0076),
//! read and written inside the caller's transaction (`.ai/engine/patterns/persistence.md`) through
//! SeaQuery (ADR 0023). No decisions here: the service checked every value.

use sea_query::{Expr, ExprTrait, Func, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

#[derive(Iden)]
enum FeedbackRequests {
    Table,
    Id,
    Kind,
    Name,
    Email,
    Company,
    Builds,
    Message,
    Status,
    AskedAt,
    AnsweredBy,
    AnsweredAt,
    Reply,
    Mailed,
}

#[derive(Iden)]
enum FeedbackRequestSources {
    Table,
    Source,
    At,
}

/// One request as kept.
#[derive(Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub email: String,
    pub company: Option<String>,
    pub builds: Option<String>,
    pub message: String,
    pub status: String,
    pub asked_at: i64,
    pub answered_by: Option<String>,
    pub answered_at: Option<i64>,
    pub reply: Option<String>,
    pub mailed: bool,
}

/// How a request was settled: answered or closed, by whom and when, with what was answered.
pub struct Settled<'a> {
    pub id: &'a str,
    pub status: &'a str,
    pub by: &'a str,
    pub at: i64,
    pub reply: Option<&'a str>,
    pub mailed: bool,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

const COLUMNS: [FeedbackRequests; 13] = [
    FeedbackRequests::Id,
    FeedbackRequests::Kind,
    FeedbackRequests::Name,
    FeedbackRequests::Email,
    FeedbackRequests::Company,
    FeedbackRequests::Builds,
    FeedbackRequests::Message,
    FeedbackRequests::Status,
    FeedbackRequests::AskedAt,
    FeedbackRequests::AnsweredBy,
    FeedbackRequests::AnsweredAt,
    FeedbackRequests::Reply,
    FeedbackRequests::Mailed,
];

fn row(row: &sqlx::any::AnyRow) -> Result<Row, sqlx::Error> {
    Ok(Row {
        id: row.try_get("id")?,
        kind: row.try_get("kind")?,
        name: row.try_get("name")?,
        email: row.try_get("email")?,
        company: row.try_get("company")?,
        builds: row.try_get("builds")?,
        message: row.try_get("message")?,
        status: row.try_get("status")?,
        asked_at: row.try_get("asked_at")?,
        answered_by: row.try_get("answered_by")?,
        answered_at: row.try_get("answered_at")?,
        reply: row.try_get("reply")?,
        mailed: row.try_get("mailed")?,
    })
}

/// Forget the sources older than `hour_ago`, and the requests settled at or before `year_ago`.
pub async fn prune(
    connection: &mut AnyConnection,
    hour_ago: i64,
    year_ago: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(FeedbackRequestSources::Table)
        .and_where(Expr::col(FeedbackRequestSources::At).lte(hour_ago))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    let (sql, values) = Query::delete()
        .from_table(FeedbackRequests::Table)
        .and_where(Expr::col(FeedbackRequests::Status).ne("new"))
        .and_where(Expr::col(FeedbackRequests::AnsweredAt).lte(year_ago))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// How many requests came from `source` in the hour the sources keep, and from anyone.
pub async fn counts(
    connection: &mut AnyConnection,
    source: &str,
) -> Result<(i64, i64), sqlx::Error> {
    let count = |only: Option<&str>| {
        let mut query = Query::select();
        query
            .expr_as(Func::count(Expr::col(FeedbackRequestSources::At)), "n")
            .from(FeedbackRequestSources::Table);
        if let Some(source) = only {
            query.and_where(Expr::col(FeedbackRequestSources::Source).eq(source));
        }
        query.build_sqlx(PostgresQueryBuilder)
    };
    let (sql, values) = count(Some(source));
    let from: i64 = sqlx::query_with(built(sql), values)
        .fetch_one(&mut *connection)
        .await?
        .try_get("n")?;
    let (sql, values) = count(None);
    let all: i64 = sqlx::query_with(built(sql), values)
        .fetch_one(&mut *connection)
        .await?
        .try_get("n")?;
    Ok((from, all))
}

/// Keep a request, and where it came from for the hour's limits.
pub async fn add(
    connection: &mut AnyConnection,
    new: &Row,
    source: &str,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(FeedbackRequests::Table)
        .columns(COLUMNS)
        .values_panic([
            new.id.as_str().into(),
            new.kind.as_str().into(),
            new.name.as_str().into(),
            new.email.as_str().into(),
            new.company.clone().into(),
            new.builds.clone().into(),
            new.message.as_str().into(),
            new.status.as_str().into(),
            new.asked_at.into(),
            new.answered_by.clone().into(),
            new.answered_at.into(),
            new.reply.clone().into(),
            new.mailed.into(),
        ])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    let (sql, values) = Query::insert()
        .into_table(FeedbackRequestSources::Table)
        .columns([FeedbackRequestSources::Source, FeedbackRequestSources::At])
        .values_panic([source.into(), new.asked_at.into()])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// The newest `limit` requests, newest first.
pub async fn newest(connection: &mut AnyConnection, limit: u64) -> Result<Vec<Row>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns(COLUMNS)
        .from(FeedbackRequests::Table)
        .order_by(FeedbackRequests::AskedAt, Order::Desc)
        .order_by(FeedbackRequests::Id, Order::Asc)
        .limit(limit)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter().map(row).collect()
}

/// The request `id`, if it is kept.
pub async fn one(connection: &mut AnyConnection, id: &str) -> Result<Option<Row>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns(COLUMNS)
        .from(FeedbackRequests::Table)
        .and_where(Expr::col(FeedbackRequests::Id).eq(id))
        .build_sqlx(PostgresQueryBuilder);
    let found = sqlx::query_with(built(sql), values)
        .fetch_optional(connection)
        .await?;
    found.as_ref().map(row).transpose()
}

/// Settle a request nobody has settled yet. Whether it was one.
pub async fn settle(
    connection: &mut AnyConnection,
    settled: &Settled<'_>,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::update()
        .table(FeedbackRequests::Table)
        .values([
            (FeedbackRequests::Status, settled.status.into()),
            (FeedbackRequests::AnsweredBy, settled.by.into()),
            (FeedbackRequests::AnsweredAt, settled.at.into()),
            (
                FeedbackRequests::Reply,
                settled.reply.map(str::to_string).into(),
            ),
            (FeedbackRequests::Mailed, settled.mailed.into()),
        ])
        .and_where(Expr::col(FeedbackRequests::Id).eq(settled.id))
        .and_where(Expr::col(FeedbackRequests::Status).eq("new"))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected()
        == 1)
}
