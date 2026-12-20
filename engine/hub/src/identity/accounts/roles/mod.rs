//! Staff roles: one account, and the roles it holds (`authz_grants`, migrations 0056 and 0064: an
//! operator holds the built-in Admin role, staff Read-only, `crate::authz`). An operator
//! runs the hosted service; staff see the operator page. Each holder keeps the space every
//! account has, so they see the service as a customer too, and the way to the staff pages
//! shows only to them (`tenancy::web::roles`).
//!
//! A role is taken by spending a one-time role link while signed in: 256 random bits, kept as
//! their SHA-256 only, valid for [`super::LINK_TTL_SECS`]. The hub's first operator's link
//! comes from the server (`devagotchi hub role-link`), later ones from the operator page; an
//! operator can take a role away there. Every grant and removal is an event on the hub's home
//! tenant's chain. The running hub keeps the holders in memory too (`HubConfig::know_roles`),
//! loaded at start and changed with each grant, so a check never waits on the store.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::Row;

use super::{Accounts, LINK_TTL_SECS, hash, link_token, now_secs, random, secs, tenants};
use crate::store::transaction;

/// A staff role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Runs the hosted service: the operator page and its changes, and the hub's settings.
    Operator,
    /// Sees the operator page; changes nothing there.
    Staff,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Operator => "operator",
            Role::Staff => "staff",
        }
    }

    pub fn parse(text: &str) -> Option<Role> {
        match text {
            "operator" => Some(Role::Operator),
            "staff" => Some(Role::Staff),
            _ => None,
        }
    }

    /// The built-in role it is in `authz_roles` (migration 0064): an operator is an Admin, staff
    /// are Read-only.
    pub fn authz_id(self) -> &'static str {
        match self {
            Role::Operator => "admin",
            Role::Staff => "read-only",
        }
    }

    pub fn from_authz(id: &str) -> Option<Role> {
        match id {
            "admin" => Some(Role::Operator),
            "read-only" => Some(Role::Staff),
            _ => None,
        }
    }
}

/// One account holding one role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleHolder {
    pub account: String,
    pub role: Role,
    /// Who gave it: an operator's account, or `server` for a link the server printed.
    pub granted_by: String,
    pub granted_at: u64,
}

fn refused(message: &str) -> BridgeError {
    BridgeError::new("invalid_link", message)
}

impl Accounts {
    /// Every account that holds a role, by account then role.
    pub async fn role_holders(&self) -> BridgeResult<Vec<RoleHolder>> {
        transaction!(&self.store, |connection| {
            let rows = sqlx::query(
                "SELECT account_id, role_id, granted_by, granted_at FROM authz_grants
                 WHERE role_id IN ('admin', 'read-only')
                   AND (expires_at IS NULL OR expires_at > $1)
                 ORDER BY account_id, role_id",
            )
            .bind(secs(now_secs()))
            .fetch_all(&mut *connection)
            .await?;
            let mut holders = Vec::with_capacity(rows.len());
            for row in &rows {
                let role: String = row.try_get("role_id")?;
                let Some(role) = Role::from_authz(&role) else {
                    continue;
                };
                holders.push(RoleHolder {
                    account: row.try_get("account_id")?,
                    role,
                    granted_by: row.try_get("granted_by")?,
                    granted_at: row.try_get::<i64, _>("granted_at")?.max(0) as u64,
                });
            }
            Ok(holders)
        })
    }

    /// A one-time link that gives `role` to the signed-in account that opens it, issued by
    /// `by` (an operator's account, or `server`). The token is returned once; only its hash
    /// is kept.
    pub async fn issue_role_link(&self, role: Role, by: &str) -> BridgeResult<String> {
        self.issue_role_link_at(role, by, random::<32>(), now_secs())
            .await
    }

    pub(crate) async fn issue_role_link_at(
        &self,
        role: Role,
        by: &str,
        random: [u8; 32],
        now: u64,
    ) -> BridgeResult<String> {
        let token = link_token(random);
        let home = self.home_tenant().await?;
        transaction!(&self.store, |connection| {
            sqlx::query(
                "INSERT INTO auth_role_links (hash, role, issued_by, issued_at, expires_at)
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(hash(&token))
            .bind(role.authz_id())
            .bind(by)
            .bind(secs(now))
            .bind(secs(now + LINK_TTL_SECS))
            .execute(&mut *connection)
            .await?;
            self.store.scope(connection, &home).await?;
            tenants::record_in(
                connection,
                &home,
                by,
                "role.link_issued",
                role.as_str(),
                now,
            )
            .await?;
            Ok(())
        })?;
        Ok(token)
    }

    /// Spend a role link for `account`: the role is theirs from now on. A link that is unknown,
    /// spent or past its time is refused, and nothing changes.
    pub async fn spend_role_link(&self, token: &str, account: &str) -> BridgeResult<Role> {
        self.spend_role_link_at(token, account, now_secs()).await
    }

    pub(crate) async fn spend_role_link_at(
        &self,
        token: &str,
        account: &str,
        now: u64,
    ) -> BridgeResult<Role> {
        let home = self.home_tenant().await?;
        let role = transaction!(&self.store, |connection| {
            let row = sqlx::query(
                "SELECT role, expires_at, spent_at FROM auth_role_links WHERE hash = $1 FOR UPDATE",
            )
            .bind(hash(token))
            .fetch_optional(&mut *connection)
            .await?;
            let Some(row) = row else {
                return Err(refused("This role link is not one this hub made.").into());
            };
            if row.try_get::<Option<i64>, _>("spent_at")?.is_some() {
                return Err(refused("This role link was used already. Ask for a new one.").into());
            }
            if row.try_get::<i64, _>("expires_at")? <= secs(now) {
                return Err(refused("This role link has run out. Ask for a new one.").into());
            }
            let role: String = row.try_get("role")?;
            let role = Role::from_authz(&role)
                .ok_or_else(|| refused("This role link names no role this hub knows."))?;
            sqlx::query(
                "INSERT INTO authz_grants (account_id, role_id, granted_by, granted_at)
                 SELECT $1, $2, issued_by, $3 FROM auth_role_links WHERE hash = $4
                 ON CONFLICT (account_id, role_id) DO NOTHING",
            )
            .bind(account)
            .bind(role.authz_id())
            .bind(secs(now))
            .bind(hash(token))
            .execute(&mut *connection)
            .await?;
            sqlx::query("UPDATE auth_role_links SET spent_by = $1, spent_at = $2 WHERE hash = $3")
                .bind(account)
                .bind(secs(now))
                .bind(hash(token))
                .execute(&mut *connection)
                .await?;
            self.store.scope(connection, &home).await?;
            tenants::record_in(
                connection,
                &home,
                account,
                "role.granted",
                &format!("{}: {account}", role.as_str()),
                now,
            )
            .await?;
            Ok(role)
        })?;
        self.authz.reload().await?;
        Ok(role)
    }

    /// Take `role` from `account`, by `by` (an operator). Whether they held it.
    pub async fn remove_role(&self, account: &str, role: Role, by: &str) -> BridgeResult<bool> {
        let now = now_secs();
        let home = self.home_tenant().await?;
        let removed = transaction!(&self.store, |connection| {
            let removed =
                sqlx::query("DELETE FROM authz_grants WHERE account_id = $1 AND role_id = $2")
                    .bind(account)
                    .bind(role.authz_id())
                    .execute(&mut *connection)
                    .await?
                    .rows_affected()
                    > 0;
            if removed {
                self.store.scope(connection, &home).await?;
                tenants::record_in(
                    connection,
                    &home,
                    by,
                    "role.removed",
                    &format!("{}: {account}", role.as_str()),
                    now,
                )
                .await?;
            }
            Ok(removed)
        })?;
        self.authz.reload().await?;
        Ok(removed)
    }

    /// Who may do what (`crate::authz`), as the running hub knows it.
    pub fn authz(&self) -> &crate::authz::service::Authz {
        &self.authz
    }
}

#[cfg(test)]
mod tests;
