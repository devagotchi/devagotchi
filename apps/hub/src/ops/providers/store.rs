//! Providers' Postgres: `providers_accounts` (migration 0063), read and written inside the
//! caller's transaction (`.ai/engine/patterns/persistence.md`) through SeaQuery (platform-foundations
//! D7). No decisions here. The JSON columns cross as text: the store's driver binds no JSON, so
//! they are cast to `jsonb` going in and to `text` coming out.

use sea_query::{Expr, ExprTrait, Func, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

#[derive(Iden)]
enum ProvidersAccounts {
    Table,
    Id,
    Kind,
    Provider,
    Label,
    Settings,
    Secrets,
    InUse,
    CheckedAt,
    CheckOk,
    CheckMessage,
    CreatedBy,
    CreatedAt,
    UpdatedAt,
}

use ProvidersAccounts as P;

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter,
/// so nothing a person typed is ever part of the SQL.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// One row, as kept: its JSON columns as their text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub kind: String,
    pub provider: String,
    pub label: String,
    pub settings: String,
    pub secrets: String,
    pub in_use: bool,
    pub checked_at: Option<i64>,
    pub check_ok: Option<bool>,
    pub check_message: Option<String>,
    pub created_by: String,
    pub created_at: i64,
}

fn columns(query: &mut sea_query::SelectStatement) -> &mut sea_query::SelectStatement {
    query
        .columns([P::Id, P::Kind, P::Provider, P::Label])
        .expr_as(Func::cast_as(Expr::col(P::Settings), "text"), "settings")
        .expr_as(Func::cast_as(Expr::col(P::Secrets), "text"), "secrets")
        .columns([
            P::InUse,
            P::CheckedAt,
            P::CheckOk,
            P::CheckMessage,
            P::CreatedBy,
            P::CreatedAt,
        ])
}

fn row(row: &sqlx::any::AnyRow) -> Result<Row, sqlx::Error> {
    Ok(Row {
        id: row.try_get("id")?,
        kind: row.try_get("kind")?,
        provider: row.try_get("provider")?,
        label: row.try_get("label")?,
        settings: row.try_get("settings")?,
        secrets: row.try_get("secrets")?,
        in_use: row.try_get("in_use")?,
        checked_at: row.try_get("checked_at")?,
        check_ok: row.try_get("check_ok")?,
        check_message: row.try_get("check_message")?,
        created_by: row.try_get("created_by")?,
        created_at: row.try_get("created_at")?,
    })
}

/// Every account, by kind, then the one in use first, then by label.
pub async fn list(connection: &mut AnyConnection) -> Result<Vec<Row>, sqlx::Error> {
    let (sql, values) = columns(Query::select().from(P::Table))
        .order_by(P::Kind, Order::Asc)
        .order_by(P::InUse, Order::Desc)
        .order_by(P::Label, Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter().map(row).collect()
}

pub async fn get(connection: &mut AnyConnection, id: &str) -> Result<Option<Row>, sqlx::Error> {
    let (sql, values) = columns(Query::select().from(P::Table))
        .and_where(Expr::col(P::Id).eq(id))
        .build_sqlx(PostgresQueryBuilder);
    let found = sqlx::query_with(built(sql), values)
        .fetch_optional(connection)
        .await?;
    found.as_ref().map(row).transpose()
}

/// Keep a new account. Its label is unique in its kind (`providers_accounts_label`).
pub async fn insert(connection: &mut AnyConnection, new: &Row) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(P::Table)
        .columns([
            P::Id,
            P::Kind,
            P::Provider,
            P::Label,
            P::Settings,
            P::Secrets,
            P::InUse,
            P::CreatedBy,
            P::CreatedAt,
            P::UpdatedAt,
        ])
        .values_panic([
            new.id.as_str().into(),
            new.kind.as_str().into(),
            new.provider.as_str().into(),
            new.label.as_str().into(),
            Func::cast_as(new.settings.as_str(), "jsonb").into(),
            Func::cast_as(new.secrets.as_str(), "jsonb").into(),
            new.in_use.into(),
            new.created_by.as_str().into(),
            new.created_at.into(),
            new.created_at.into(),
        ])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// What a check said, kept with the account.
pub async fn record_check(
    connection: &mut AnyConnection,
    id: &str,
    ok: bool,
    message: &str,
    at: i64,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::update()
        .table(P::Table)
        .values([
            (P::CheckedAt, at.into()),
            (P::CheckOk, ok.into()),
            (P::CheckMessage, message.into()),
            (P::UpdatedAt, at.into()),
        ])
        .and_where(Expr::col(P::Id).eq(id))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected()
        == 1)
}

/// Put `id` in use for its kind, and every other account of that kind out of use.
pub async fn put_in_use(
    connection: &mut AnyConnection,
    kind: &str,
    id: &str,
    at: i64,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::update()
        .table(P::Table)
        .values([(P::InUse, false.into()), (P::UpdatedAt, at.into())])
        .and_where(Expr::col(P::Kind).eq(kind))
        .and_where(Expr::col(P::InUse).eq(true))
        .and_where(Expr::col(P::Id).ne(id))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    let (sql, values) = Query::update()
        .table(P::Table)
        .values([(P::InUse, true.into()), (P::UpdatedAt, at.into())])
        .and_where(Expr::col(P::Id).eq(id))
        .and_where(Expr::col(P::Kind).eq(kind))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected()
        == 1)
}

/// Forget an account. Whether there was one.
pub async fn delete(connection: &mut AnyConnection, id: &str) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(P::Table)
        .and_where(Expr::col(P::Id).eq(id))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected()
        == 1)
}
