//! Step-up for a person's own passkeys (ADR 0020 point 6: passkeys are offered after sign-up).
//! A secured account adds a passkey to itself, or removes one, from a browser session that proved
//! a credential within the last [`STEP_UP_SECS`]: it signed in that recently, or the person
//! confirmed the account's password again in it ([`Accounts::confirm_password`], kept as the
//! session's `confirmed_at`, migration 0073). The registration excludes the passkeys the account
//! holds, and a removal never takes the last way the account signs in. Each passkey added or
//! removed is a step on the account's tenant's chain. The hub's built-in account has no passkeys:
//! its password is reset only from the server (ADR 0020).

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::AnyConnection;

use super::{Accounts, hash};
use crate::machines::now_secs;
use crate::store::{Lookup, secs, transaction, unsecs};

/// How long a sign-in, or a password confirmed again, lets a session change its account's
/// passkeys.
pub const STEP_UP_SECS: u64 = 5 * 60;

/// One of an account's passkeys, as its account page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasskeySeen {
    pub id: Vec<u8>,
    pub label: String,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
}

pub(crate) fn step_up_required() -> BridgeError {
    BridgeError::new(
        "step_up_required",
        "confirm your password again to change how you sign in",
    )
}

pub(crate) fn builtin_refused() -> BridgeError {
    BridgeError::new(
        "builtin_account",
        "the hub's built-in account signs in with its password alone, reset only from the server",
    )
}

/// Whether the session whose hash is `session` is `account`'s, live at `now`, and proved a
/// credential within [`STEP_UP_SECS`]: opened by a sign-in then, or confirmed again since. In the
/// caller's transaction, already scoped to the account's tenant.
pub(crate) async fn stepped_up_in(
    connection: &mut AnyConnection,
    account: &str,
    session: &str,
    now: u64,
) -> Result<bool, sqlx::Error> {
    let row: Option<(i64, Option<i64>)> = sqlx::query_as(
        "SELECT created_at, confirmed_at FROM auth_sessions
         WHERE hash = $1 AND account = $2 AND expires_at > $3",
    )
    .bind(session)
    .bind(account)
    .bind(secs(now))
    .fetch_optional(&mut *connection)
    .await?;
    Ok(row.is_some_and(|(created, confirmed)| {
        let proved = unsecs(confirmed.unwrap_or(created).max(created));
        now.saturating_sub(proved) <= STEP_UP_SECS
    }))
}

impl Accounts {
    /// The person confirms `password` again in the browser session `session` (its token) of
    /// `account`: from now, for [`STEP_UP_SECS`], that session may add or remove a passkey.
    /// Refused `wrong_password` when it does not match, `no_password` when the account has none
    /// (it signs in again instead), and for the built-in account.
    pub async fn confirm_password(
        &self,
        account: &str,
        session: &str,
        password: &str,
    ) -> BridgeResult<()> {
        if self.is_builtin(account).await? {
            return Err(builtin_refused());
        }
        let held: Option<String> = transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            Ok(
                sqlx::query_scalar("SELECT hash FROM auth_passwords WHERE account_id = $1")
                    .bind(account)
                    .fetch_optional(&mut *connection)
                    .await?,
            )
        })?;
        if held.is_none() {
            return Err(BridgeError::new(
                "no_password",
                "this account has no password: sign in again to change how you sign in",
            ));
        }
        if !super::passwords::matches(held, password).await {
            return Err(BridgeError::new(
                "wrong_password",
                "that is not this account's password",
            ));
        }
        let now = now_secs();
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let confirmed = sqlx::query(
                "UPDATE auth_sessions SET confirmed_at = $1
                 WHERE hash = $2 AND account = $3 AND expires_at > $1",
            )
            .bind(secs(now))
            .bind(hash(session))
            .bind(account)
            .execute(&mut *connection)
            .await?
            .rows_affected();
            if confirmed == 0 {
                return Err(BridgeError::new(
                    "sign_in_required",
                    "this browser is no longer signed in to that account",
                )
                .into());
            }
            Ok(())
        })
    }

    /// Whether the browser session `session` (its token) of `account` may change its passkeys now.
    pub async fn stepped_up(&self, account: &str, session: &str) -> BridgeResult<bool> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            Ok(stepped_up_in(connection, account, &hash(session), now).await?)
        })
    }

    /// `account`'s passkeys, oldest first, as its account page lists them.
    pub async fn passkeys_seen(&self, account: &str) -> BridgeResult<Vec<PasskeySeen>> {
        let rows: Vec<(Vec<u8>, String, i64, Option<i64>)> =
            transaction!(&self.store, |connection| {
                self.enter(connection, Lookup::Account(account)).await?;
                Ok(sqlx::query_as(
                    "SELECT id, label, created_at, last_used_at FROM auth_passkeys
                     WHERE account = $1 ORDER BY created_at, id",
                )
                .bind(account)
                .fetch_all(&mut *connection)
                .await?)
            })?;
        Ok(rows
            .into_iter()
            .map(|(id, label, created_at, last_used_at)| PasskeySeen {
                id,
                label,
                created_at: unsecs(created_at),
                last_used_at: last_used_at.map(unsecs),
            })
            .collect())
    }
}

/// How many ways `account` signs in besides the passkey `but`: its other passkeys, its password
/// and its linked sign-ins (a provider, the email link). In the caller's transaction.
pub(crate) async fn other_ways_in(
    connection: &mut AnyConnection,
    account: &str,
    but: &[u8],
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM auth_passkeys WHERE account = $1 AND id <> $2)
              + (SELECT COUNT(*) FROM auth_passwords WHERE account_id = $1)
              + (SELECT COUNT(*) FROM auth_identities WHERE account = $1)",
    )
    .bind(account)
    .bind(but)
    .fetch_one(&mut *connection)
    .await
}

#[cfg(test)]
mod tests;
