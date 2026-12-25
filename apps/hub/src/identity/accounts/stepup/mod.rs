//! Step-up for a person's own passkeys (ADR 0020 point 6: passkeys are offered after sign-up).
//! A secured account adds a passkey to itself, or removes one, from a browser session that proved
//! a credential within the last [`STEP_UP_SECS`]: it signed in that recently, or the person
//! confirmed the account's password again in it ([`Accounts::confirm_password`], kept as the
//! session's `confirmed_at`, migration 0073). The registration excludes the passkeys the account
//! holds, and a removal never takes the last way the account signs in. Each passkey added or
//! removed is a step on the account's tenant's chain. The hub's built-in account steps up and
//! adds a passkey as every account does (ADR 0020: MFA is offered to every account); its password
//! is still reset only from the server. Confirming a password is held to the password sign-in's
//! limit (`passwords`, ten failures in 15 minutes), per account (its login, the same count a
//! sign-in keeps) and per address: past it, nothing is checked and nothing opens.

use std::net::IpAddr;

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::AnyConnection;

use super::{Accounts, hash};
use crate::engine::store::{Lookup, secs, transaction, unsecs};
use crate::engine::system::now_secs;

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
    /// `account`, from `address`: from now, for [`STEP_UP_SECS`], that session may add or remove
    /// a passkey. Refused `wrong_password` when it does not match, `no_password` when the account
    /// has none (it signs in again instead), and `slow_down` once the account's login or the
    /// address failed too often lately, as a password sign-in is: then the password is not even
    /// checked, and nothing opens.
    pub async fn confirm_password(
        &self,
        account: &str,
        session: &str,
        password: &str,
        address: IpAddr,
    ) -> BridgeResult<()> {
        let held: Option<(String, String)> = transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            Ok(
                sqlx::query_as("SELECT hash, email FROM auth_passwords WHERE account_id = $1")
                    .bind(account)
                    .fetch_optional(&mut *connection)
                    .await?,
            )
        })?;
        let Some((held, login)) = held else {
            return Err(BridgeError::new(
                "no_password",
                "this account has no password: sign in again to change how you sign in",
            ));
        };
        // The sign-in's own count for this login, and one for where the tries come from.
        let counted = [login, confirm_address(address)];
        let tried = now_secs();
        if counted.iter().any(|key| self.too_many_failures(key, tried)) {
            return Err(BridgeError::new(
                "slow_down",
                "too many tries; wait a few minutes",
            ));
        }
        if !super::passwords::matches(Some(held), password).await {
            let mut failures = self
                .password_failures
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            for key in counted {
                failures.entry(key).or_default().push(tried);
            }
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

/// The sign-in limiter's key for confirmations from `address`: apart from every login's, which is
/// an email address.
pub(crate) fn confirm_address(address: IpAddr) -> String {
    format!("confirm from {address}")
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
