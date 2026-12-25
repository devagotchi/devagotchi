//! Authorization's Postgres: `authz_roles`, `authz_role_permissions` and `authz_grants`
//! (migration 0064), read and written inside the caller's transaction
//! (`.ai/engine/patterns/persistence.md`) through SeaQuery (platform-foundations D7). No decisions here.

use sea_query::{Expr, ExprTrait, Func, Iden, OnConflict, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::model::BUILTIN;

#[derive(Iden)]
enum AuthzRoles {
    Table,
    Id,
    Scope,
    Name,
    Description,
    Builtin,
    CreatedBy,
    CreatedAt,
}

#[derive(Iden)]
enum AuthzRolePermissions {
    Table,
    RoleId,
    Permission,
}

#[derive(Iden)]
enum AuthzGrants {
    Table,
    AccountId,
    RoleId,
    GrantedBy,
    GrantedAt,
    ExpiresAt,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// Make the built-in roles and their permissions what the code says: each role's row, and
/// exactly its permissions.
pub async fn sync_builtin(connection: &mut AnyConnection, now: i64) -> Result<(), sqlx::Error> {
    for role in BUILTIN {
        let (sql, values) = Query::insert()
            .into_table(AuthzRoles::Table)
            .columns([
                AuthzRoles::Id,
                AuthzRoles::Scope,
                AuthzRoles::Name,
                AuthzRoles::Description,
                AuthzRoles::Builtin,
                AuthzRoles::CreatedBy,
                AuthzRoles::CreatedAt,
            ])
            .values_panic([
                role.id.into(),
                "hub".into(),
                role.name.into(),
                role.description.into(),
                true.into(),
                "hub".into(),
                now.into(),
            ])
            .on_conflict(
                OnConflict::column(AuthzRoles::Id)
                    .update_columns([
                        AuthzRoles::Name,
                        AuthzRoles::Description,
                        AuthzRoles::Builtin,
                    ])
                    .to_owned(),
            )
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        let (sql, values) = Query::delete()
            .from_table(AuthzRolePermissions::Table)
            .and_where(Expr::col(AuthzRolePermissions::RoleId).eq(role.id))
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        for permission in (role.permissions)() {
            let (sql, values) = Query::insert()
                .into_table(AuthzRolePermissions::Table)
                .columns([
                    AuthzRolePermissions::RoleId,
                    AuthzRolePermissions::Permission,
                ])
                .values_panic([role.id.into(), permission.as_str().into()])
                .build_sqlx(PostgresQueryBuilder);
            sqlx::query_with(built(sql), values)
                .execute(&mut *connection)
                .await?;
        }
    }
    Ok(())
}

/// Every role's permissions, as `(role, permission)`.
pub async fn role_permissions(
    connection: &mut AnyConnection,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            AuthzRolePermissions::RoleId,
            AuthzRolePermissions::Permission,
        ])
        .from(AuthzRolePermissions::Table)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| Ok((row.try_get("role_id")?, row.try_get("permission")?)))
        .collect()
}

/// One grant as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub account: String,
    pub role: String,
    pub granted_by: String,
    pub granted_at: i64,
    pub expires_at: Option<i64>,
}

/// Every grant, by account then role.
pub async fn grants(connection: &mut AnyConnection) -> Result<Vec<Grant>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            AuthzGrants::AccountId,
            AuthzGrants::RoleId,
            AuthzGrants::GrantedBy,
            AuthzGrants::GrantedAt,
            AuthzGrants::ExpiresAt,
        ])
        .from(AuthzGrants::Table)
        .order_by(AuthzGrants::AccountId, sea_query::Order::Asc)
        .order_by(AuthzGrants::RoleId, sea_query::Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| {
            Ok(Grant {
                account: row.try_get("account_id")?,
                role: row.try_get("role_id")?,
                granted_by: row.try_get("granted_by")?,
                granted_at: row.try_get("granted_at")?,
                expires_at: row.try_get("expires_at")?,
            })
        })
        .collect()
}

/// Give `role` to `account`; a grant it holds already keeps its first giver and time, and takes
/// the new end time.
pub async fn grant(connection: &mut AnyConnection, grant: &Grant) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(AuthzGrants::Table)
        .columns([
            AuthzGrants::AccountId,
            AuthzGrants::RoleId,
            AuthzGrants::GrantedBy,
            AuthzGrants::GrantedAt,
            AuthzGrants::ExpiresAt,
        ])
        .values_panic([
            grant.account.as_str().into(),
            grant.role.as_str().into(),
            grant.granted_by.as_str().into(),
            grant.granted_at.into(),
            grant.expires_at.into(),
        ])
        .on_conflict(
            OnConflict::columns([AuthzGrants::AccountId, AuthzGrants::RoleId])
                .update_column(AuthzGrants::ExpiresAt)
                .to_owned(),
        )
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// Take `role` from `account`. Whether it held it.
pub async fn revoke(
    connection: &mut AnyConnection,
    account: &str,
    role: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(AuthzGrants::Table)
        .and_where(Expr::col(AuthzGrants::AccountId).eq(account))
        .and_where(Expr::col(AuthzGrants::RoleId).eq(role))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected()
        == 1)
}

/// Act as `account` for the rest of this transaction: `devagotchi.authz_can` answers for it.
pub async fn act_as(connection: &mut AnyConnection, account: &str) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::select()
        .expr(
            Func::cust("set_config")
                .arg("devagotchi.account")
                .arg(account)
                .arg(true),
        )
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// What `devagotchi.authz_can(permission)` answers in this transaction.
pub async fn can_in_postgres(
    connection: &mut AnyConnection,
    permission: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::select()
        .expr_as(Func::cust("authz_can").arg(permission), "can")
        .build_sqlx(PostgresQueryBuilder);
    let row = sqlx::query_with(built(sql), values)
        .fetch_one(connection)
        .await?;
    row.try_get("can")
}

/// One role as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub builtin: bool,
}

/// Every hub role, built-in first, then by name.
pub async fn roles(connection: &mut AnyConnection) -> Result<Vec<RoleRow>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            AuthzRoles::Id,
            AuthzRoles::Name,
            AuthzRoles::Description,
            AuthzRoles::Builtin,
        ])
        .from(AuthzRoles::Table)
        .and_where(Expr::col(AuthzRoles::Scope).eq("hub"))
        .order_by(AuthzRoles::Builtin, sea_query::Order::Desc)
        .order_by(AuthzRoles::Name, sea_query::Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| {
            Ok(RoleRow {
                id: row.try_get("id")?,
                name: row.try_get("name")?,
                description: row.try_get("description")?,
                builtin: row.try_get("builtin")?,
            })
        })
        .collect()
}

/// Make a hub role of the hub's own, with exactly `permissions`.
pub async fn make_role(
    connection: &mut AnyConnection,
    role: &RoleRow,
    permissions: &[&str],
    by: &str,
    now: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(AuthzRoles::Table)
        .columns([
            AuthzRoles::Id,
            AuthzRoles::Scope,
            AuthzRoles::Name,
            AuthzRoles::Description,
            AuthzRoles::Builtin,
            AuthzRoles::CreatedBy,
            AuthzRoles::CreatedAt,
        ])
        .values_panic([
            role.id.as_str().into(),
            "hub".into(),
            role.name.as_str().into(),
            role.description.as_str().into(),
            false.into(),
            by.into(),
            now.into(),
        ])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    set_permissions(connection, &role.id, permissions).await
}

/// Rename a role of the hub's own and give it exactly `permissions`. Whether it was one.
pub async fn edit_role(
    connection: &mut AnyConnection,
    role: &RoleRow,
    permissions: &[&str],
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::update()
        .table(AuthzRoles::Table)
        .values([
            (AuthzRoles::Name, role.name.as_str().into()),
            (AuthzRoles::Description, role.description.as_str().into()),
        ])
        .and_where(Expr::col(AuthzRoles::Id).eq(role.id.as_str()))
        .and_where(Expr::col(AuthzRoles::Builtin).eq(false))
        .build_sqlx(PostgresQueryBuilder);
    let changed = sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?
        .rows_affected()
        == 1;
    if changed {
        set_permissions(connection, &role.id, permissions).await?;
    }
    Ok(changed)
}

async fn set_permissions(
    connection: &mut AnyConnection,
    role: &str,
    permissions: &[&str],
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(AuthzRolePermissions::Table)
        .and_where(Expr::col(AuthzRolePermissions::RoleId).eq(role))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    for permission in permissions {
        let (sql, values) = Query::insert()
            .into_table(AuthzRolePermissions::Table)
            .columns([
                AuthzRolePermissions::RoleId,
                AuthzRolePermissions::Permission,
            ])
            .values_panic([role.into(), (*permission).into()])
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Delete a role of the hub's own; its grants that ran out go with it. Whether it was one.
pub async fn delete_role(connection: &mut AnyConnection, role: &str) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(AuthzRoles::Table)
        .and_where(Expr::col(AuthzRoles::Id).eq(role))
        .and_where(Expr::col(AuthzRoles::Builtin).eq(false))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?
        .rows_affected()
        == 1)
}

/// Whether `account` is an account of this hub, past every tenant's row security
/// (`devagotchi.tenant_of`, migration 0007).
pub async fn account_exists(
    connection: &mut AnyConnection,
    account: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::select()
        .expr_as(
            Func::cust("tenant_of").arg("account").arg(account),
            "tenant",
        )
        .build_sqlx(PostgresQueryBuilder);
    let row = sqlx::query_with(built(sql), values)
        .fetch_one(connection)
        .await?;
    Ok(row.try_get::<Option<String>, _>("tenant")?.is_some())
}
