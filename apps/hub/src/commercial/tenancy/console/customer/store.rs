//! A customer's page's Postgres (`mod.rs`): how a space's person signs in, its plan's history on its
//! chain, and its suspension: `tenancy_tenants.disabled_at` (outside row-level security, the hub's
//! list of tenants) and its accounts' `disabled_at` and `suspended` (migration 0080), each step on
//! the space's chain and the hub's in the same transaction. Through SeaQuery (ADR 0023).

use devagotchi_contracts::{BridgeError, BridgeResult};
use sea_query::{Expr, ExprTrait, Func, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::model::{HISTORY_SHOWN, PLAN_EVENTS};
use crate::engine::store::{Failed, Store, secs, transaction, unsecs};
use crate::identity::accounts::{LinkPurpose, tenants};

#[derive(Iden)]
enum TenancyTenants {
    Table,
    Id,
    Home,
    DisabledAt,
}

#[derive(Iden)]
enum AuthAccounts {
    Table,
    Id,
    TenantId,
    Owner,
    Builtin,
    DisabledAt,
    Suspended,
}

#[derive(Iden)]
enum AuthPasswords {
    Table,
    AccountId,
    TenantId,
}

#[derive(Iden)]
enum AuthPasskeys {
    Table,
    Id,
    Account,
    TenantId,
}

#[derive(Iden)]
enum AuthLinks {
    Table,
    Account,
    Purpose,
    TenantId,
    ExpiresAt,
    UsedAt,
}

#[derive(Iden)]
enum TenancyEvents {
    Table,
    TenantId,
    Seq,
    At,
    Actor,
    Event,
    Detail,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

fn unknown_tenant() -> BridgeError {
    BridgeError::new("unknown_tenant", "no customer has that space here")
}

/// Whether `tenant` is a customer's space: a tenant of the hub's, and not the hub's own.
pub(in crate::commercial::tenancy::console) async fn customer_in(
    connection: &mut AnyConnection,
    tenant: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::select()
        .expr_as(Expr::col(TenancyTenants::Home).eq(1), "home")
        .from(TenancyTenants::Table)
        .and_where(Expr::col(TenancyTenants::Id).eq(tenant))
        .build_sqlx(PostgresQueryBuilder);
    let home: Option<bool> = sqlx::query_with(built(sql), values)
        .fetch_optional(&mut *connection)
        .await?
        .map(|row| row.try_get("home"))
        .transpose()?;
    Ok(home == Some(false))
}

/// How a space's person signs in: whether they chose a password, their passkeys, the end of an
/// unused welcome link, and whether one was ever made for them (staff added them directly).
pub(super) struct SignIns {
    pub password: bool,
    pub passkeys: u32,
    pub welcome_until: Option<u64>,
    pub welcomed: bool,
}

/// How many rows a count of `query` finds, inside the caller's transaction.
async fn counted(
    connection: &mut AnyConnection,
    (sql, values): (String, sea_query_sqlx::SqlxValues),
) -> Result<i64, sqlx::Error> {
    sqlx::query_with(built(sql), values)
        .fetch_one(&mut *connection)
        .await?
        .try_get("n")
}

/// How `account`, of space `tenant`, signs in at `now`. Scoped to `tenant`.
pub(super) async fn sign_ins(
    store: &Store,
    tenant: &str,
    account: &str,
    now: u64,
) -> BridgeResult<SignIns> {
    let welcome = LinkPurpose::Welcome.as_str();
    transaction!(store, |connection| {
        store.scope(connection, tenant).await?;
        let password = Query::select()
            .expr_as(Func::count(Expr::col(AuthPasswords::AccountId)), "n")
            .from(AuthPasswords::Table)
            .and_where(Expr::col(AuthPasswords::TenantId).eq(tenant))
            .and_where(Expr::col(AuthPasswords::AccountId).eq(account))
            .build_sqlx(PostgresQueryBuilder);
        let password = counted(connection, password).await? > 0;
        let passkeys = Query::select()
            .expr_as(Func::count(Expr::col(AuthPasskeys::Id)), "n")
            .from(AuthPasskeys::Table)
            .and_where(Expr::col(AuthPasskeys::TenantId).eq(tenant))
            .and_where(Expr::col(AuthPasskeys::Account).eq(account))
            .build_sqlx(PostgresQueryBuilder);
        let passkeys = counted(connection, passkeys).await?;
        let welcomed = Query::select()
            .expr_as(Func::count(Expr::col(AuthLinks::Account)), "n")
            .from(AuthLinks::Table)
            .and_where(Expr::col(AuthLinks::TenantId).eq(tenant))
            .and_where(Expr::col(AuthLinks::Account).eq(account))
            .and_where(Expr::col(AuthLinks::Purpose).eq(welcome))
            .build_sqlx(PostgresQueryBuilder);
        let welcomed = counted(connection, welcomed).await? > 0;
        let (sql, values) = Query::select()
            .expr_as(Func::max(Expr::col(AuthLinks::ExpiresAt)), "until")
            .from(AuthLinks::Table)
            .and_where(Expr::col(AuthLinks::TenantId).eq(tenant))
            .and_where(Expr::col(AuthLinks::Account).eq(account))
            .and_where(Expr::col(AuthLinks::Purpose).eq(welcome))
            .and_where(Expr::col(AuthLinks::UsedAt).is_null())
            .and_where(Expr::col(AuthLinks::ExpiresAt).gt(secs(now)))
            .build_sqlx(PostgresQueryBuilder);
        let until: Option<i64> = sqlx::query_with(built(sql), values)
            .fetch_one(&mut *connection)
            .await?
            .try_get("until")?;
        Ok(SignIns {
            password,
            passkeys: u32::try_from(passkeys).unwrap_or(u32::MAX),
            welcome_until: until.map(unsecs),
            welcomed,
        })
    })
}

/// How `tenant`'s plan came to be: its waits, admissions and plan changes on its chain, the
/// newest first. Scoped to `tenant`.
pub(super) async fn plan_history(store: &Store, tenant: &str) -> BridgeResult<Vec<tenants::Event>> {
    transaction!(store, |connection| {
        store.scope(connection, tenant).await?;
        let (sql, values) = Query::select()
            .columns([
                TenancyEvents::Seq,
                TenancyEvents::At,
                TenancyEvents::Actor,
                TenancyEvents::Event,
                TenancyEvents::Detail,
            ])
            .from(TenancyEvents::Table)
            .and_where(Expr::col(TenancyEvents::TenantId).eq(tenant))
            .and_where(Expr::col(TenancyEvents::Event).is_in(PLAN_EVENTS))
            .order_by(TenancyEvents::Seq, Order::Desc)
            .limit(u64::from(HISTORY_SHOWN))
            .build_sqlx(PostgresQueryBuilder);
        let rows = sqlx::query_with(built(sql), values)
            .fetch_all(&mut *connection)
            .await?;
        let event = |row: &sqlx::any::AnyRow| -> Result<tenants::Event, sqlx::Error> {
            Ok(tenants::Event {
                seq: unsecs(row.try_get("seq")?),
                at: unsecs(row.try_get("at")?),
                actor: row.try_get("actor")?,
                event: row.try_get("event")?,
                detail: row.try_get("detail")?,
            })
        };
        Ok(rows.iter().map(event).collect::<Result<Vec<_>, _>>()?)
    })
}

/// Refuse a space that is never suspended: the hub's own, one holding its owner or its built-in
/// account. Scoped to `tenant`, which the caller found a customer's.
async fn suspendable_in(connection: &mut AnyConnection, tenant: &str) -> Result<(), Failed> {
    let (sql, values) = Query::select()
        .expr_as(Func::count(Expr::col(AuthAccounts::Id)), "n")
        .from(AuthAccounts::Table)
        .and_where(Expr::col(AuthAccounts::TenantId).eq(tenant))
        .and_where(
            Expr::col(AuthAccounts::Owner)
                .eq(1)
                .or(Expr::col(AuthAccounts::Builtin).eq(true)),
        )
        .build_sqlx(PostgresQueryBuilder);
    if counted(connection, (sql, values)).await? > 0 {
        return Err(not_suspendable().into());
    }
    Ok(())
}

pub(super) fn not_suspendable() -> BridgeError {
    BridgeError::new(
        "not_suspendable",
        "the hub's own space and its owner's are never suspended",
    )
}

/// Step `event` with `detail` on `tenant`'s chain and the hub's, by `by`, at `now`; scoped to
/// `tenant` before, to the home tenant after.
async fn recorded_in(
    store: &Store,
    connection: &mut AnyConnection,
    tenant: &str,
    (by, event, detail): (&str, &str, &str),
    now: u64,
) -> Result<(), Failed> {
    tenants::record_in(connection, tenant, by, event, detail, now).await?;
    let home = tenants::home_in(connection).await?;
    store.scope(connection, &home).await?;
    let detail = match detail {
        "" => tenant.to_string(),
        detail => format!("{tenant}: {detail}"),
    };
    tenants::record_in(connection, &home, by, event, &detail, now).await
}

/// Suspend `tenant` at `now`, by `by`, for `reason`: its row marked and each of its accounts that
/// is on switched off with it and marked `suspended`, on its chain and the hub's
/// (`tenant.suspended`). Whether it ran until now (`false`: it was suspended already, nothing
/// changes). `unknown_tenant`, `not_suspendable`.
pub(super) async fn suspend(
    store: &Store,
    tenant: &str,
    by: &str,
    reason: &str,
    now: u64,
) -> BridgeResult<bool> {
    transaction!(store, |connection| {
        if !customer_in(connection, tenant).await? {
            return Err(unknown_tenant().into());
        }
        store.scope(connection, tenant).await?;
        suspendable_in(connection, tenant).await?;
        let (sql, values) = Query::update()
            .table(TenancyTenants::Table)
            .values([(TenancyTenants::DisabledAt, secs(now).into())])
            .and_where(Expr::col(TenancyTenants::Id).eq(tenant))
            .and_where(Expr::col(TenancyTenants::DisabledAt).is_null())
            .build_sqlx(PostgresQueryBuilder);
        let changed = sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?
            .rows_affected();
        if changed == 0 {
            return Ok(false);
        }
        let (sql, values) = Query::update()
            .table(AuthAccounts::Table)
            .values([
                (AuthAccounts::DisabledAt, secs(now).into()),
                (AuthAccounts::Suspended, true.into()),
            ])
            .and_where(Expr::col(AuthAccounts::TenantId).eq(tenant))
            .and_where(Expr::col(AuthAccounts::DisabledAt).is_null())
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        recorded_in(
            store,
            connection,
            tenant,
            (by, "tenant.suspended", reason),
            now,
        )
        .await?;
        Ok(true)
    })
}

/// Resume suspended `tenant` at `now`, by `by`: its row cleared and exactly the accounts its
/// suspension switched off switched on again, on its chain and the hub's (`tenant.resumed`).
/// Whether it was suspended until now (`false`: it ran, nothing changes). `unknown_tenant`.
pub(super) async fn resume(store: &Store, tenant: &str, by: &str, now: u64) -> BridgeResult<bool> {
    transaction!(store, |connection| {
        if !customer_in(connection, tenant).await? {
            return Err(unknown_tenant().into());
        }
        let (sql, values) = Query::update()
            .table(TenancyTenants::Table)
            .values([(TenancyTenants::DisabledAt, Option::<i64>::None.into())])
            .and_where(Expr::col(TenancyTenants::Id).eq(tenant))
            .and_where(Expr::col(TenancyTenants::DisabledAt).is_not_null())
            .build_sqlx(PostgresQueryBuilder);
        let changed = sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?
            .rows_affected();
        if changed == 0 {
            return Ok(false);
        }
        store.scope(connection, tenant).await?;
        let (sql, values) = Query::update()
            .table(AuthAccounts::Table)
            .values([
                (AuthAccounts::DisabledAt, Option::<i64>::None.into()),
                (AuthAccounts::Suspended, false.into()),
            ])
            .and_where(Expr::col(AuthAccounts::TenantId).eq(tenant))
            .and_where(Expr::col(AuthAccounts::Suspended).eq(true))
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        recorded_in(store, connection, tenant, (by, "tenant.resumed", ""), now).await?;
        Ok(true)
    })
}
