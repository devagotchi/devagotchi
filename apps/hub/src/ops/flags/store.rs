//! Flags' Postgres: `flags_rules` (migration 0072), the rules staff set on a flag, read and
//! written inside the caller's transaction (`.ai/engine/patterns/persistence.md`) through SeaQuery
//! (ADR 0023 point 3), and the notice that one changed. No decisions here.

use sea_query::{Expr, ExprTrait, Func, Iden, OnConflict, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

#[derive(Iden)]
enum FlagsRules {
    Table,
    Key,
    Rules,
    ChangedBy,
    ChangedAt,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// One flag's rules as kept: their JSON, who set them and when (Unix seconds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    pub rules: String,
    pub changed_by: String,
    pub changed_at: i64,
}

/// Every flag's rules.
pub async fn all(connection: &mut AnyConnection) -> Result<Vec<Row>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            FlagsRules::Key,
            FlagsRules::Rules,
            FlagsRules::ChangedBy,
            FlagsRules::ChangedAt,
        ])
        .from(FlagsRules::Table)
        .order_by(FlagsRules::Key, sea_query::Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| {
            Ok(Row {
                key: row.try_get("key")?,
                rules: row.try_get("rules")?,
                changed_by: row.try_get("changed_by")?,
                changed_at: row.try_get("changed_at")?,
            })
        })
        .collect()
}

/// `key`'s rules made `rules` (JSON), by `by` at `at`.
pub async fn put_in(
    connection: &mut AnyConnection,
    key: &str,
    rules: &str,
    by: &str,
    at: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(FlagsRules::Table)
        .columns([
            FlagsRules::Key,
            FlagsRules::Rules,
            FlagsRules::ChangedBy,
            FlagsRules::ChangedAt,
        ])
        .values_panic([key.into(), rules.into(), by.into(), at.into()])
        .on_conflict(
            OnConflict::column(FlagsRules::Key)
                .update_columns([
                    FlagsRules::Rules,
                    FlagsRules::ChangedBy,
                    FlagsRules::ChangedAt,
                ])
                .to_owned(),
        )
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// `key`'s rules gone: it answers what the code declares.
pub async fn clear_in(connection: &mut AnyConnection, key: &str) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(FlagsRules::Table)
        .and_where(Expr::col(FlagsRules::Key).eq(key))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// Tell every listener on `channel` that `key` changed, when this transaction commits.
pub async fn announce_in(
    connection: &mut AnyConnection,
    channel: &str,
    key: &str,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::select()
        .expr(Func::cust("pg_notify").arg(channel).arg(key))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}
