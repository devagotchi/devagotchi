//! Recovery codes (ai-operated-deployment A4, S5): NIST SP 800-63B-4's look-up secrets, a way
//! back in when the other one is lost. An account holds ten at a time (`auth_recovery_codes`,
//! migration 0065):
//!
//! - each is 80 random bits, written as 16 Crockford characters in groups of four, read back
//!   leniently (any case, dashes optional, `O` as `0`, `I` and `L` as `1`);
//! - they are shown once, to the person, over the session that made them (the claim gives the
//!   built-in account its set), and kept only as SHA-256 hashes;
//! - each signs in once; a wrong one and an unknown account answer the same, and ten failures in
//!   15 minutes make it wait, as passwords do;
//! - a new set deletes the old.

#[cfg(test)]
mod tests;

use sea_query::{Expr, ExprTrait, Iden, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;

use super::claim::{crockford, crockford_normalized};
use super::email::normalize_email;
use super::*;

/// How many codes a set holds.
pub const COUNT: usize = 10;
/// 80 bits each.
const CODE_BYTES: usize = 10;
const CODE_CHARS: usize = CODE_BYTES * 8 / 5;

#[derive(Iden)]
enum AuthRecoveryCodes {
    Table,
    TenantId,
    AccountId,
    Hash,
    CreatedAt,
    UsedAt,
}

use AuthRecoveryCodes as R;

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

fn wrong() -> BridgeError {
    BridgeError::new("recovery_wrong", "that recovery code is wrong or used")
}

impl Accounts {
    /// A new set of recovery codes for `account` in `tenant`, inside the caller's transaction
    /// (scoped to that tenant): the old set deleted, the new one's hashes kept, its codes
    /// returned once.
    pub(super) async fn issue_recovery_in(
        &self,
        connection: &mut AnyConnection,
        account: &str,
        tenant: &str,
        now: u64,
    ) -> Result<Vec<String>, Failed> {
        let (sql, values) = Query::delete()
            .from_table(R::Table)
            .and_where(Expr::col(R::AccountId).eq(account))
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        let codes: Vec<String> = (0..COUNT)
            .map(|_| crockford(&crate::machines::random::<CODE_BYTES>()))
            .collect();
        for code in &codes {
            let kept = hash(&crockford_normalized(code, CODE_CHARS).unwrap_or_default());
            let (sql, values) = Query::insert()
                .into_table(R::Table)
                .columns([R::TenantId, R::AccountId, R::Hash, R::CreatedAt])
                .values_panic([tenant.into(), account.into(), kept.into(), secs(now).into()])
                .build_sqlx(PostgresQueryBuilder);
            sqlx::query_with(built(sql), values)
                .execute(&mut *connection)
                .await?;
        }
        tenants::record_in(connection, tenant, account, "recovery.issued", "", now).await?;
        Ok(codes)
    }

    /// A new set of recovery codes for `account`, the old one gone; shown once by the caller.
    /// Only the tests call it until the Security page offers a new set (commercial-bar, AAL2).
    #[cfg(test)]
    pub async fn issue_recovery_codes(&self, account: &str) -> BridgeResult<Vec<String>> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            let Some(tenant) = self.enter(connection, Lookup::Account(account)).await? else {
                return Err(BridgeError::new("account_not_found", "no such account").into());
            };
            Ok(self
                .issue_recovery_in(connection, account, &tenant, now)
                .await?)
        })
    }

    /// How many of `account`'s recovery codes are still unused. Only the tests call it until the
    /// Security page shows the count.
    #[cfg(test)]
    pub async fn recovery_codes_left(&self, account: &str) -> BridgeResult<usize> {
        transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Account(account))
                .await?
                .is_none()
            {
                return Ok(0);
            }
            let (sql, values) = Query::select()
                .expr_as(Expr::col(R::Hash).count(), "left")
                .from(R::Table)
                .and_where(Expr::col(R::AccountId).eq(account))
                .and_where(Expr::col(R::UsedAt).is_null())
                .build_sqlx(PostgresQueryBuilder);
            let row = sqlx::query_with(built(sql), values)
                .fetch_one(&mut *connection)
                .await?;
            let left: i64 = row.try_get("left")?;
            Ok(usize::try_from(left).unwrap_or(0))
        })
    }

    /// The account `login` (an email or a username) reaches with one of its recovery codes,
    /// which is used up: `recovery_wrong` for a wrong, used or unknown one alike, `slow_down`
    /// after too many failures.
    pub async fn sign_in_recovery(&self, login: &str, code: &str) -> BridgeResult<Account> {
        let email = if login.contains('@') {
            normalize_email(login).unwrap_or_default()
        } else {
            self.email_of_username(login).await?.unwrap_or_default()
        };
        let now = now_secs();
        let key = format!("recovery:{email}");
        if self.too_many_failures(&key, now) {
            return Err(BridgeError::new(
                "slow_down",
                "too many tries; wait a few minutes",
            ));
        }
        let account = match (email.is_empty(), crockford_normalized(code, CODE_CHARS)) {
            (false, Some(code)) => match self.password_account_of(&email).await? {
                Some(account) => self.spend_recovery(&account, &hash(&code), now).await?,
                None => None,
            },
            _ => None,
        };
        let Some(account) = account else {
            let mut failures = self
                .password_failures
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            failures.entry(key).or_default().push(now);
            return Err(wrong());
        };
        account
            .disabled_at
            .map_or(Ok(account.clone()), |_| Err(account_disabled(&account.id)))
    }

    /// Use the code whose hash is `kept` for `account`, once; the account when it was unused.
    async fn spend_recovery(
        &self,
        account: &str,
        kept: &str,
        now: u64,
    ) -> BridgeResult<Option<Account>> {
        transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Account(account))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            let (sql, values) = Query::update()
                .table(R::Table)
                .value(R::UsedAt, secs(now))
                .and_where(Expr::col(R::AccountId).eq(account))
                .and_where(Expr::col(R::Hash).eq(kept))
                .and_where(Expr::col(R::UsedAt).is_null())
                .build_sqlx(PostgresQueryBuilder);
            let spent = sqlx::query_with(built(sql), values)
                .execute(&mut *connection)
                .await?
                .rows_affected()
                == 1;
            if !spent {
                return Ok(None);
            }
            Ok(account_in(connection, account).await?)
        })
    }
}
