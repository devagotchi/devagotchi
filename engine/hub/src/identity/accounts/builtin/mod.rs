//! The built-in account (ADR 0020; the operator, 2026-12-22: "the password is critical for both the
//! built in"). The claim makes it with the password the claimant chooses on the claim page, never a
//! shipped default, before the person makes their own master account, which owns the hub. It keeps
//! the hub operable when a person's account is lost or locked. One per hub
//! (`auth_accounts.builtin`, migration 0071):
//!
//! - the username `admin`, which nobody else may hold (`profile::check_username` reserves it);
//! - the Admin role (`authz`): the owner's whole authority, so it can repair anything;
//! - a password login under `.invalid` (RFC 2606), so no mail ever reaches it and nobody can sign
//!   up with the address; its password is reset only on the server ([`Accounts::reset_builtin`],
//!   `devagotchi hub builtin-password`), never by email;
//! - every sign-in to it is recorded on the hub's chain and shown in Cloud Admin
//!   ([`Accounts::builtin_view`]).

#[cfg(test)]
mod tests;

use super::{identities::Proven, *};

/// Its username: what it signs in with.
pub const USERNAME: &str = "admin";
/// The address its password is kept under; it never receives mail.
pub const LOGIN: &str = "admin@builtin.invalid";
/// Its name, as staff lists and the audit chain show it.
pub const NAME: &str = "Built-in admin";
/// Its sign-ins as the hub's chain records them.
pub const SIGNED_IN: &str = "builtin.signed_in";

/// What Cloud Admin shows of it: when it was made and its last sign-ins, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinView {
    pub id: String,
    pub created_at: u64,
    pub sign_ins: Vec<u64>,
}

impl Accounts {
    /// Make the built-in account inside the caller's transaction, in the hub's home tenant, signed
    /// in by the password `hash` holds (argon2id), with the Admin role. Its id, or `None` when the
    /// hub has one already. The transaction is left scoped to the home tenant.
    pub(super) async fn make_builtin_in(
        &self,
        connection: &mut AnyConnection,
        hash: &str,
        now: u64,
    ) -> Result<Option<String>, Failed> {
        let home = super::tenants::home_in(connection).await?;
        self.store.scope(connection, &home).await?;
        if builtin_in(connection).await?.is_some() {
            return Ok(None);
        }
        let id = new_account_id(random::<16>());
        create_in(&self.store, connection, &id, NAME, false, &home, now).await?;
        sqlx::query("UPDATE auth_accounts SET username = $1, builtin = true WHERE id = $2")
            .bind(USERNAME)
            .bind(&id)
            .execute(&mut *connection)
            .await?;
        let account = Account {
            id: id.clone(),
            name: NAME.to_string(),
            tenant: home.clone(),
            ..Account::default()
        };
        let login = Proven {
            provider: "email".into(),
            subject: LOGIN.into(),
            verified_email: None,
            name: None,
        };
        super::identities::insert_identity(connection, &account, &login, self.counting, now)
            .await?;
        sqlx::query(
            "INSERT INTO auth_passwords (account_id, tenant_id, email, hash, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $5)",
        )
        .bind(&id)
        .bind(&home)
        .bind(LOGIN)
        .bind(hash)
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        sqlx::query(
            "INSERT INTO authz_grants (account_id, role_id, granted_by, granted_at)
             VALUES ($1, $2, 'claim', $3)",
        )
        .bind(&id)
        .bind(crate::authz::links::Role::Operator.authz_id())
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        super::tenants::record_in(
            connection,
            &home,
            &id,
            "role.granted",
            "operator: built-in",
            now,
        )
        .await?;
        Ok(Some(id))
    }

    /// The built-in account's id, when the hub has one.
    pub async fn builtin_id(&self) -> BridgeResult<Option<String>> {
        transaction!(&self.store, |connection| {
            let home = super::tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            Ok(builtin_in(connection).await?)
        })
    }

    /// Whether `account` is the built-in account.
    pub async fn is_builtin(&self, account: &str) -> BridgeResult<bool> {
        Ok(self.builtin_id().await?.as_deref() == Some(account))
    }

    /// Record a sign-in to the built-in account on the home tenant's chain, from `how` (the sign-in
    /// page, the panel's address).
    pub async fn note_builtin_sign_in(&self, account: &str, how: &str) -> BridgeResult<()> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            let home = super::tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            super::tenants::record_in(connection, &home, account, SIGNED_IN, how, now).await?;
            Ok(())
        })
    }

    /// The built-in account as Cloud Admin shows it, with its last `most` sign-ins; `None` when
    /// the hub has none.
    pub async fn builtin_view(&self, most: u32) -> BridgeResult<Option<BuiltinView>> {
        transaction!(&self.store, |connection| {
            let home = super::tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            let Some(row) = sqlx::query("SELECT id, created_at FROM auth_accounts WHERE builtin")
                .fetch_optional(&mut *connection)
                .await?
            else {
                return Ok(None);
            };
            let id: String = row.try_get(0)?;
            let created_at = unsecs(row.try_get::<i64, _>(1)?);
            let times: Vec<i64> = sqlx::query_scalar(
                "SELECT at FROM tenancy_events WHERE tenant_id = $1 AND event = $2 AND actor = $3
                 ORDER BY seq DESC LIMIT $4",
            )
            .bind(&home)
            .bind(SIGNED_IN)
            .bind(&id)
            .bind(i64::from(most))
            .fetch_all(&mut *connection)
            .await?;
            Ok(Some(BuiltinView {
                id,
                created_at,
                sign_ins: times.into_iter().map(unsecs).collect(),
            }))
        })
    }

    /// Set a new password on the built-in account, from the server alone (`devagotchi hub
    /// builtin-password`): checked as the claim checks it, and every session of it ends.
    /// `no_builtin` on a hub that has none yet.
    pub async fn reset_builtin(&self, password: &str) -> BridgeResult<String> {
        self.strong(password, &[USERNAME])?;
        let id = self.builtin_id().await?.ok_or_else(|| {
            BridgeError::new(
                "no_builtin",
                "this hub has no built-in account yet: it is made when the hub is claimed",
            )
        })?;
        self.reset_password_for_email(&id, LOGIN, password).await?;
        Ok(id)
    }
}

/// The built-in account's id, in a transaction scoped to the home tenant.
async fn builtin_in(connection: &mut AnyConnection) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM auth_accounts WHERE builtin")
        .fetch_optional(&mut *connection)
        .await
}
