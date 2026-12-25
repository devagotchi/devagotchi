//! The sign-up fields as Postgres keeps them: `auth_profile_fields` (migration 0081), the cells staff set
//! on top of what the code declares, read and written inside the caller's transaction through
//! SeaQuery (ADR 0023 point 3). A plan of none is kept as the empty word. No decisions here.

use sea_query::{Expr, ExprTrait, Iden, OnConflict, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::model::{AccountField, AccountKind, Ask, Kept};

#[derive(Iden)]
enum AuthProfileFields {
    Table,
    Kind,
    Plan,
    Field,
    Ask,
    ChangedBy,
    ChangedAt,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// Every cell staff set. A row whose words this code does not know (written by a later build) is
/// left out and named in the log.
pub async fn all_in(connection: &mut AnyConnection) -> Result<Vec<Kept>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            AuthProfileFields::Kind,
            AuthProfileFields::Plan,
            AuthProfileFields::Field,
            AuthProfileFields::Ask,
        ])
        .from(AuthProfileFields::Table)
        .order_by(AuthProfileFields::Kind, sea_query::Order::Asc)
        .order_by(AuthProfileFields::Plan, sea_query::Order::Asc)
        .order_by(AuthProfileFields::Field, sea_query::Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    let mut kept = Vec::with_capacity(rows.len());
    for row in rows {
        let (kind, plan, field, ask): (String, String, String, String) = (
            row.try_get("kind")?,
            row.try_get("plan")?,
            row.try_get("field")?,
            row.try_get("ask")?,
        );
        let read = AccountKind::parse(&kind)
            .zip(AccountField::parse(&field))
            .zip(Ask::parse(&ask));
        match read {
            Some(((kind, field), ask)) => kept.push(Kept {
                kind,
                plan: (!plan.is_empty()).then_some(plan),
                field,
                ask,
            }),
            None => tracing::warn!(
                target: "hub",
                "sign-up fields: a row this build cannot read left out: {kind} {plan:?} {field} {ask}"
            ),
        }
    }
    Ok(kept)
}

/// Keep `cell` (its kind, plan and field, made its ask), by `by` at `at` (Unix seconds).
pub async fn put_in(
    connection: &mut AnyConnection,
    cell: &Kept,
    by: &str,
    at: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(AuthProfileFields::Table)
        .columns([
            AuthProfileFields::Kind,
            AuthProfileFields::Plan,
            AuthProfileFields::Field,
            AuthProfileFields::Ask,
            AuthProfileFields::ChangedBy,
            AuthProfileFields::ChangedAt,
        ])
        .values_panic([
            cell.kind.as_str().into(),
            cell.plan.clone().unwrap_or_default().into(),
            cell.field.as_str().into(),
            cell.ask.as_str().into(),
            by.into(),
            at.into(),
        ])
        .on_conflict(
            OnConflict::columns([
                AuthProfileFields::Kind,
                AuthProfileFields::Plan,
                AuthProfileFields::Field,
            ])
            .update_columns([
                AuthProfileFields::Ask,
                AuthProfileFields::ChangedBy,
                AuthProfileFields::ChangedAt,
            ])
            .to_owned(),
        )
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// The cell `kind`, `plan`, `field` gone: it asks what the code declares, or on a plan's row what
/// every customer is asked.
pub async fn clear_in(
    connection: &mut AnyConnection,
    kind: AccountKind,
    plan: Option<&str>,
    field: AccountField,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(AuthProfileFields::Table)
        .and_where(Expr::col(AuthProfileFields::Kind).eq(kind.as_str()))
        .and_where(Expr::col(AuthProfileFields::Plan).eq(plan.unwrap_or_default()))
        .and_where(Expr::col(AuthProfileFields::Field).eq(field.as_str()))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}
