//! Authorization's operations: the one owner every interface calls (platform-foundations R1, R2).
//! The built-in roles are synced from the code at every start; grants are read once and kept in
//! memory, so a check never waits on the store, and every grant or revoke updates both.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::RwLock;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::Permission;
use super::store::{self, Grant};
use crate::machines::now_secs;
use crate::store::{Store, secs, transaction, unsecs};

/// One account's roles, each with when it runs out.
type Held = BTreeMap<String, Vec<(String, Option<u64>)>>;

/// Who holds what: the grants in memory, and each role's permissions.
pub struct Authz {
    store: Store,
    held: RwLock<Held>,
    roles: RwLock<BTreeMap<String, BTreeSet<Permission>>>,
}

impl Authz {
    /// Sync the built-in roles from the code, then read every grant.
    pub async fn open(store: Store) -> BridgeResult<Self> {
        let now = secs(now_secs());
        transaction!(&store, |connection| {
            store::sync_builtin(connection, now).await?;
            Ok(())
        })?;
        let authz = Self {
            store,
            held: RwLock::new(BTreeMap::new()),
            roles: RwLock::new(BTreeMap::new()),
        };
        authz.reload().await?;
        Ok(authz)
    }

    /// Read every grant and every role's permissions again.
    pub async fn reload(&self) -> BridgeResult<()> {
        let (grants, permissions) = transaction!(&self.store, |connection| {
            let grants = store::grants(connection).await?;
            let permissions = role_permissions(connection).await?;
            Ok((grants, permissions))
        })?;
        let mut held: Held = BTreeMap::new();
        for grant in grants {
            held.entry(grant.account)
                .or_default()
                .push((grant.role, grant.expires_at.map(unsecs)));
        }
        *self.held.write().expect("authz lock") = held;
        *self.roles.write().expect("authz lock") = permissions;
        Ok(())
    }

    /// Whether `account` may do `permission` now: the owner always (`is_owner`), anyone else
    /// through a role it holds that has not run out.
    pub fn can(&self, is_owner: bool, account: &str, permission: Permission) -> bool {
        is_owner || self.can_at(account, permission, now_secs())
    }

    /// Whether `account` holds any role now: on a hosted hub that puts them on its staff.
    pub fn holds_any(&self, account: &str) -> bool {
        let now = now_secs();
        self.held
            .read()
            .expect("authz lock")
            .get(account)
            .is_some_and(|grants| {
                grants
                    .iter()
                    .any(|(_, until)| until.is_none_or(|until| until > now))
            })
    }

    /// `can` as it will answer at `now`, for a test of a grant's end.
    #[cfg(test)]
    pub(crate) fn can_at_for_test(&self, account: &str, permission: Permission, now: u64) -> bool {
        self.can_at(account, permission, now)
    }

    fn can_at(&self, account: &str, permission: Permission, now: u64) -> bool {
        let held = self.held.read().expect("authz lock");
        let roles = self.roles.read().expect("authz lock");
        held.get(account).is_some_and(|grants| {
            grants.iter().any(|(role, until)| {
                until.is_none_or(|until| until > now)
                    && roles
                        .get(role)
                        .is_some_and(|permissions| permissions.contains(&permission))
            })
        })
    }

    /// Give `role` to `account`, by `by`, until `until` (Unix seconds) or for good.
    pub async fn grant(
        &self,
        account: &str,
        role: &str,
        by: &str,
        until: Option<u64>,
    ) -> BridgeResult<()> {
        if !self.roles.read().expect("authz lock").contains_key(role) {
            return Err(BridgeError::new(
                "unknown_role",
                format!("No role is called {role}."),
            ));
        }
        let now = now_secs();
        if until.is_some_and(|until| until <= now) {
            return Err(BridgeError::new(
                "invalid_grant",
                "A grant ends after it starts.",
            ));
        }
        let grant = Grant {
            account: account.to_string(),
            role: role.to_string(),
            granted_by: by.to_string(),
            granted_at: secs(now),
            expires_at: until.map(secs),
        };
        transaction!(&self.store, |connection| {
            store::grant(connection, &grant).await?;
            Ok(())
        })?;
        self.reload().await
    }

    /// Take `role` from `account`. Whether it held it.
    pub async fn revoke(&self, account: &str, role: &str) -> BridgeResult<bool> {
        let removed = transaction!(&self.store, |connection| {
            Ok(store::revoke(connection, account, role).await?)
        })?;
        self.reload().await?;
        Ok(removed)
    }

    /// Every grant, by account then role.
    pub async fn grants(&self) -> BridgeResult<Vec<Grant>> {
        transaction!(&self.store, |connection| {
            Ok(store::grants(connection).await?)
        })
    }

    /// What Postgres answers for `account` and `permission`: the same check, made where the
    /// data is (`devagotchi.authz_can`), for row-level security.
    pub async fn can_in_postgres(
        &self,
        account: &str,
        permission: Permission,
    ) -> BridgeResult<bool> {
        transaction!(&self.store, |connection| {
            store::act_as(connection, account).await?;
            Ok(store::can_in_postgres(connection, permission.as_str()).await?)
        })
    }
}

/// Every role's permissions that the code knows; a built-in role with none is still known.
async fn role_permissions(
    connection: &mut sqlx::AnyConnection,
) -> Result<BTreeMap<String, BTreeSet<Permission>>, sqlx::Error> {
    let mut out: BTreeMap<String, BTreeSet<Permission>> = BTreeMap::new();
    for (role, permission) in store::role_permissions(connection).await? {
        if let Some(permission) = Permission::parse(&permission) {
            out.entry(role).or_default().insert(permission);
        }
    }
    for role in super::model::BUILTIN {
        out.entry(role.id.to_string()).or_default();
    }
    Ok(out)
}
