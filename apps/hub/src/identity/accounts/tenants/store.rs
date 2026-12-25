//! A tenant's own row read back (POA&M 316): its row in `tenancy_tenants`, the hub's list of
//! tenants (outside row-level security, kept with the accounts), through SeaQuery (ADR 0023 point
//! 3), so Cloud Admin shows what an accepted invite made rather than what it meant to.

use sea_query::{Expr, ExprTrait, Iden, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use crate::engine::store::unsecs;

#[derive(Iden)]
enum TenancyTenants {
    Table,
    Id,
    Home,
    Kind,
    CreatedAt,
}

use TenancyTenants as T;

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// A tenant's row as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TenantRow {
    pub id: String,
    pub home: bool,
    /// `account` for a person's space, `organisation` for an organisation's.
    pub kind: String,
    pub created_at: u64,
}

/// `tenant`'s row, or `None` when the hub has no such tenant.
pub(crate) async fn tenant_in(
    connection: &mut AnyConnection,
    tenant: &str,
) -> Result<Option<TenantRow>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([T::Id, T::Home, T::Kind, T::CreatedAt])
        .from(T::Table)
        .and_where(Expr::col(T::Id).eq(tenant))
        .build_sqlx(PostgresQueryBuilder);
    let Some(row) = sqlx::query_with(built(sql), values)
        .fetch_optional(connection)
        .await?
    else {
        return Ok(None);
    };
    Ok(Some(TenantRow {
        id: row.try_get("id")?,
        home: row.try_get::<i64, _>("home")? == 1,
        kind: row.try_get("kind")?,
        created_at: unsecs(row.try_get("created_at")?),
    }))
}
