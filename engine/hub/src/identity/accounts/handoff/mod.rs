//! Sign-in hand-off (C14, the cloud plan's decision 4): people sign in on the hub's own
//! address, the passkeys' relying party, and a tenant's other address (C12:
//! `quiet-falcon-17.hub.shippin.app`, a custom domain) gets a session of its own from it, as
//! Vercel and Slack do. So a passkey made once signs in to every address a person's hub has.
//!
//! # Owns
//!
//! `auth_handoffs` (migration 0055): a one-time code's SHA-256, its account, the one host it
//! is for, where to land, and when it ends ([`HANDOFF_SECS`]). Found by code through
//! `devagotchi.handoff_tenant`.
//!
//! # Serves
//!
//! - [`Accounts::hand_off`]: the hub's own address gives a signed-in person a code for a
//!   host their own tenant holds; any other host is refused (`not_your_hub`).
//! - [`Accounts::take_handoff`]: that host spends the code once, for a session bound to it
//!   (`sessions::insert`). A code is spent by trying it: unknown, spent, expired, for another
//!   host, or for a disabled account, it opens nothing.
//!
//! # Depends on
//!
//! `sessions` (the session it opens), `crate::store` (`Lookup::Account`, `Lookup::Host`,
//! `Lookup::Handoff`).

#[cfg(test)]
mod tests;

use super::*;

/// How long a hand-off's code may be spent: one redirect's worth.
pub const HANDOFF_SECS: u64 = 60;

impl Accounts {
    /// A one-time code for `account`, signed in here, to open a session on `host` and land on
    /// `return_to` (a path on that host). Refused when `host` is not one its tenant holds.
    pub async fn hand_off(&self, account: &str, host: &str, return_to: &str) -> BridgeResult<String> {
        self.hand_off_at(account, host, return_to, random::<32>(), now_secs())
            .await
    }

    pub(crate) async fn hand_off_at(
        &self,
        account: &str,
        host: &str,
        return_to: &str,
        random: [u8; 32],
        now: u64,
    ) -> BridgeResult<String> {
        let code = format!("dgh_{}", URL_SAFE_NO_PAD.encode(random));
        let key = hash(&code);
        transaction!(&self.store, |connection| {
            let Some(tenant) = self.enter(connection, Lookup::Account(account)).await? else {
                return Err(BridgeError::new("no_account", format!("no account {account}")).into());
            };
            let holder = self.store.tenant_of(connection, Lookup::Host(host)).await?;
            if holder.as_deref() != Some(tenant.as_str()) {
                return Err(not_your_hub().into());
            }
            sqlx::query("DELETE FROM auth_handoffs WHERE tenant_id = $1 AND expires_at <= $2")
                .bind(&tenant)
                .bind(secs(now))
                .execute(&mut *connection)
                .await?;
            sqlx::query(
                "INSERT INTO auth_handoffs
                   (hash, tenant_id, account, host, return_to, created_at, expires_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(&key)
            .bind(&tenant)
            .bind(account)
            .bind(host)
            .bind(return_to)
            .bind(secs(now))
            .bind(secs(now + HANDOFF_SECS))
            .execute(&mut *connection)
            .await?;
            Ok(())
        })?;
        Ok(code)
    }

    /// Spend `code` on `host`, the host its request came to: a session there for its account
    /// (the token for the cookie) and where to land. `None` when it opens nothing.
    pub async fn take_handoff(
        &self,
        code: &str,
        host: &str,
    ) -> BridgeResult<Option<(String, String)>> {
        self.take_handoff_at(code, host, random::<32>(), now_secs())
            .await
    }

    pub(crate) async fn take_handoff_at(
        &self,
        code: &str,
        host: &str,
        random: [u8; 32],
        now: u64,
    ) -> BridgeResult<Option<(String, String)>> {
        if !code.starts_with("dgh_") || code.len() > 128 {
            return Ok(None);
        }
        let key = hash(code);
        transaction!(&self.store, |connection| {
            let Some(tenant) = self.enter(connection, Lookup::Handoff(&key)).await? else {
                return Ok(None);
            };
            // Spent by trying: whatever follows, it is gone.
            let Some(row) = sqlx::query(
                "DELETE FROM auth_handoffs WHERE hash = $1
                 RETURNING account, host, return_to, expires_at",
            )
            .bind(&key)
            .fetch_optional(&mut *connection)
            .await?
            else {
                return Ok(None);
            };
            let account: String = row.try_get(0)?;
            let for_host: String = row.try_get(1)?;
            let return_to: String = row.try_get(2)?;
            if for_host != host || now >= unsecs(row.try_get(3)?) {
                return Ok(None);
            }
            // The host is still the tenant's, and the account still signs in.
            let holder = self.store.tenant_of(connection, Lookup::Host(host)).await?;
            let live = account_in(connection, &account)
                .await?
                .is_some_and(|account| account.disabled_at.is_none());
            if holder.as_deref() != Some(tenant.as_str()) || !live {
                return Ok(None);
            }
            let token =
                sessions::insert(connection, &tenant, &account, None, Some(host), random, now)
                    .await?;
            Ok(Some((token, return_to)))
        })
    }
}

/// The refusal for a host the person's tenant does not hold.
pub fn not_your_hub() -> BridgeError {
    BridgeError::new(
        "not_your_hub",
        "that address is not your hub's, so this sign-in cannot go there",
    )
}
