//! A customer staff add, as the accounts keep them (POA&M 325): their address and names on their
//! account (`auth_accounts`), the first password their welcome link sets (`auth_passwords`), and
//! the link spent (`auth_links`). Each inside the caller's transaction, scoped to the account's
//! tenant; SeaQuery's (ADR 0023 point 3). No decisions here.

use sea_query::{Expr, ExprTrait, Iden, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::super::Account;
use crate::engine::store::secs;

#[derive(Iden)]
enum AuthAccounts {
    Table,
    Id,
    Email,
    FirstName,
    LastName,
}

#[derive(Iden)]
enum AuthPasswords {
    Table,
    AccountId,
    TenantId,
    Email,
    Hash,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum AuthLinks {
    Table,
    Hash,
    UsedAt,
    Account,
    Purpose,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// Give `account` its person's address and first and last name, as staff typed them (none for one
/// its kind of account is not asked, or left empty as optional).
pub(super) async fn named_in(
    connection: &mut AnyConnection,
    account: &str,
    email: &str,
    (first_name, last_name): (Option<&str>, Option<&str>),
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::update()
        .table(AuthAccounts::Table)
        .values([
            (AuthAccounts::Email, email.into()),
            (AuthAccounts::FirstName, first_name.into()),
            (AuthAccounts::LastName, last_name.into()),
        ])
        .and_where(Expr::col(AuthAccounts::Id).eq(account))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// `account`'s address, when it has one, and its first name (empty when it gave none).
pub(super) async fn person_in(
    connection: &mut AnyConnection,
    account: &str,
) -> Result<Option<(String, String)>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([AuthAccounts::Email, AuthAccounts::FirstName])
        .from(AuthAccounts::Table)
        .and_where(Expr::col(AuthAccounts::Id).eq(account))
        .build_sqlx(PostgresQueryBuilder);
    let Some(row) = sqlx::query_with(built(sql), values)
        .fetch_optional(&mut *connection)
        .await?
    else {
        return Ok(None);
    };
    let email: Option<String> = row.try_get(0)?;
    let first_name: Option<String> = row.try_get(1)?;
    Ok(email.map(|email| (email, first_name.unwrap_or_default())))
}

/// Whether `account` signs in with a password already.
pub(super) async fn has_password_in(
    connection: &mut AnyConnection,
    account: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::select()
        .column(AuthPasswords::AccountId)
        .from(AuthPasswords::Table)
        .and_where(Expr::col(AuthPasswords::AccountId).eq(account))
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .fetch_optional(&mut *connection)
        .await?
        .is_some())
}

/// Whether a welcome link was ever made for `account`: staff added it directly (POA&M 325).
pub(super) async fn welcomed_in(
    connection: &mut AnyConnection,
    account: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::select()
        .column(AuthLinks::Hash)
        .from(AuthLinks::Table)
        .and_where(Expr::col(AuthLinks::Account).eq(account))
        .and_where(Expr::col(AuthLinks::Purpose).eq(super::super::LinkPurpose::Welcome.as_str()))
        .limit(1)
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .fetch_optional(&mut *connection)
        .await?
        .is_some())
}

/// Keep `hash` as the password `holder` signs in with under `email`.
pub(super) async fn password_in(
    connection: &mut AnyConnection,
    holder: &Account,
    email: &str,
    hash: &str,
    now: u64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(AuthPasswords::Table)
        .columns([
            AuthPasswords::AccountId,
            AuthPasswords::TenantId,
            AuthPasswords::Email,
            AuthPasswords::Hash,
            AuthPasswords::CreatedAt,
            AuthPasswords::UpdatedAt,
        ])
        .values_panic([
            holder.id.as_str().into(),
            holder.tenant.as_str().into(),
            email.into(),
            hash.into(),
            secs(now).into(),
            secs(now).into(),
        ])
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// Spend the link kept under `hash` at `now`: how many links that spent (one, or none when it was
/// spent already).
pub(super) async fn spend_in(
    connection: &mut AnyConnection,
    hash: &str,
    now: u64,
) -> Result<u64, sqlx::Error> {
    let (sql, values) = Query::update()
        .table(AuthLinks::Table)
        .values([(AuthLinks::UsedAt, secs(now).into())])
        .and_where(Expr::col(AuthLinks::Hash).eq(hash))
        .and_where(Expr::col(AuthLinks::UsedAt).is_null())
        .build_sqlx(PostgresQueryBuilder);
    Ok(sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?
        .rows_affected())
}
