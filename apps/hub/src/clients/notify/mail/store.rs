//! Mail's Postgres: `mail_sends` (migration 0075), every send the hub made, kept inside the
//! caller's transaction (`.ai/engine/patterns/persistence.md`) through SeaQuery. No decisions
//! here: what a row holds (the recipient masked, the words scrubbed) is the service's.

use sea_query::{Expr, ExprTrait, Func, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

#[derive(Iden)]
enum MailSends {
    Table,
    Id,
    At,
    Purpose,
    Provider,
    Recipient,
    Ok,
    Failure,
    Message,
}

use MailSends as M;

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// One send, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub at: i64,
    pub purpose: String,
    pub provider: String,
    pub recipient: String,
    pub ok: bool,
    pub failure: Option<String>,
    pub message: Option<String>,
}

/// Keep one send, and forget all but the newest `keep`.
pub async fn insert(
    connection: &mut AnyConnection,
    new: &Row,
    keep: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(M::Table)
        .columns([
            M::At,
            M::Purpose,
            M::Provider,
            M::Recipient,
            M::Ok,
            M::Failure,
            M::Message,
        ])
        .values_panic([
            new.at.into(),
            new.purpose.as_str().into(),
            new.provider.as_str().into(),
            new.recipient.as_str().into(),
            new.ok.into(),
            new.failure.clone().into(),
            new.message.clone().into(),
        ])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    // The id of the oldest row kept; everything before it goes.
    let (sql, values) = Query::select()
        .column(M::Id)
        .from(M::Table)
        .order_by(M::Id, Order::Desc)
        .offset(u64::try_from(Ord::max(keep, 1) - 1).unwrap_or(0))
        .limit(1)
        .build_sqlx(PostgresQueryBuilder);
    let oldest = sqlx::query_with(built(sql), values)
        .fetch_optional(&mut *connection)
        .await?;
    if let Some(oldest) = oldest {
        let id: i64 = oldest.try_get("id")?;
        let (sql, values) = Query::delete()
            .from_table(M::Table)
            .and_where(Expr::col(M::Id).lt(id))
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(connection)
            .await?;
    }
    acted(new);
    Ok(())
}

/// The send's line in the hub's log (POA&M 194), `info` once its transaction commits: what it
/// was, through which provider, and why it was refused; never the recipient, even masked.
fn acted(new: &Row) {
    let kind = if new.ok { "mail.sent" } else { "mail.refused" };
    let (purpose, provider) = (new.purpose.clone(), new.provider.clone());
    let failure = new.failure.clone().unwrap_or_default();
    devagotchi_store::after_commit(move || {
        tracing::info!(target: "hub", kind, purpose = purpose.as_str(),
            provider = provider.as_str(), failure = failure.as_str(), "act");
    });
}

/// The newest `count` sends, newest first.
pub async fn recent(connection: &mut AnyConnection, count: u64) -> Result<Vec<Row>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            M::At,
            M::Purpose,
            M::Provider,
            M::Recipient,
            M::Ok,
            M::Failure,
            M::Message,
        ])
        .from(M::Table)
        .order_by(M::At, Order::Desc)
        .order_by(M::Id, Order::Desc)
        .limit(count)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| {
            Ok(Row {
                at: row.try_get("at")?,
                purpose: row.try_get("purpose")?,
                provider: row.try_get("provider")?,
                recipient: row.try_get("recipient")?,
                ok: row.try_get("ok")?,
                failure: row.try_get("failure")?,
                message: row.try_get("message")?,
            })
        })
        .collect()
}

/// How many sends since `since` (Unix seconds), and how many of them failed.
pub async fn counts(connection: &mut AnyConnection, since: i64) -> Result<(i64, i64), sqlx::Error> {
    let mut counted = Vec::new();
    for failed_only in [false, true] {
        let mut query = Query::select();
        query
            .expr_as(Func::count(Expr::col(M::Id)), "n")
            .from(M::Table)
            .and_where(Expr::col(M::At).gte(since));
        if failed_only {
            query.and_where(Expr::col(M::Ok).eq(false));
        }
        let (sql, values) = query.build_sqlx(PostgresQueryBuilder);
        let row = sqlx::query_with(built(sql), values)
            .fetch_one(&mut *connection)
            .await?;
        counted.push(row.try_get::<i64, _>("n")?);
    }
    Ok((counted[0], counted[1]))
}
