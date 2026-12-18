//! The built-in account (commercial-launch 1.7; the operator, 2026-12-17: "they create the first
//! default password for the built in account, they then create their account"). A hosted hub's
//! claim makes it with the password the founder chooses there, before their own account, which
//! becomes the owner. One per hub (`auth_accounts.builtin`, migration 0062):
//!
//! - the username `admin`, which nobody else may hold (`profile::RESERVED`);
//! - the Admin role (`authz`, an operator's), so it reaches Cloud Admin and the hub's settings;
//! - a password login under `.invalid` (RFC 2606), so no mail ever reaches it and nobody can
//!   sign up with the address;
//! - a sign-in only on the operations panel's own address (`HubConfig::on_panel`), never on the
//!   product's public hosts: the way in when the founder's own sign-in is lost, from the server's
//!   address alone.

#[cfg(test)]
mod tests;

use super::{identities::Proven, *};

/// Its username: what it signs in with.
pub const USERNAME: &str = "admin";
/// The address its password is kept under; it never receives mail.
pub const LOGIN: &str = "admin@panel.invalid";
/// Its name, as staff lists and the audit chain show it.
pub const NAME: &str = "Built-in admin";

impl Accounts {
    /// Make the built-in account inside the caller's transaction, in the hub's home tenant,
    /// signed in by the password `hash` holds (argon2id), with the operator role. Its id, or
    /// `None` when the hub has one already.
    pub(super) async fn make_builtin_in(
        &self,
        connection: &mut AnyConnection,
        hash: &str,
        now: u64,
    ) -> Result<Option<String>, Failed> {
        let home = super::tenants::home_in(connection).await?;
        self.store.scope(connection, &home).await?;
        let exists = sqlx::query("SELECT 1 FROM auth_accounts WHERE builtin")
            .fetch_optional(&mut *connection)
            .await?
            .is_some();
        if exists {
            return Ok(None);
        }
        let id = new_account_id(crate::machines::random::<16>());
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
            "INSERT INTO authz_grants (account_id, role_id, granted_by, granted_at) VALUES ($1, $2, 'claim', $3)",
        )
        .bind(&id)
        .bind(super::roles::Role::Operator.authz_id())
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

    /// Whether `account` is the built-in account.
    pub async fn is_builtin(&self, account: &str) -> BridgeResult<bool> {
        transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Account(account))
                .await?
                .is_none()
            {
                return Ok(false);
            }
            let builtin: Option<bool> =
                sqlx::query_scalar("SELECT builtin FROM auth_accounts WHERE id = $1")
                    .bind(account)
                    .fetch_optional(&mut *connection)
                    .await?;
            Ok(builtin.unwrap_or(false))
        })
    }
}
