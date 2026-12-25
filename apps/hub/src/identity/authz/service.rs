//! Authorization's operations: the one owner every interface calls (platform-foundations R1, R2,
//! R4). The built-in roles are synced from the code at every start; grants and every role's
//! permissions are read once and kept in memory, so a check never waits on the store, and every
//! change updates both. Every change is a step on the home tenant's chain, by whoever made it.
//!
//! No one gives what they do not hold: a role is made, changed, deleted, given or taken only by
//! someone who holds every permission it holds (the owner holds them all), so a staff member who
//! may manage staff cannot raise themselves or anyone else past their own permissions.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::RwLock;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::Permission;
use super::store::{self, Grant, RoleRow};
use crate::engine::store::{Store, secs, transaction, unsecs};
use crate::engine::system::now_secs;
use crate::identity::accounts::tenants;

/// One account's roles, each with when it runs out.
pub(super) type Held = BTreeMap<String, Vec<(String, Option<u64>)>>;

/// Who holds what: the grants in memory, and each role's permissions.
pub struct Authz {
    pub(super) store: Store,
    pub(super) held: RwLock<Held>,
    roles: RwLock<BTreeMap<String, BTreeSet<Permission>>>,
}

/// A role as the roles screen shows it: its row, its permissions and how many hold it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub row: RoleRow,
    pub permissions: BTreeSet<Permission>,
    pub holders: u32,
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

    /// Whether `account` is on a hosted hub's staff: it holds a permission now (the owner holds
    /// them all). A one-owner hub (`hosted` false) has no staff. The one answer for a request
    /// (`authz::http::on_staff`) and for a sign-in (`HubSignIn::on_staff`, the panel's session).
    pub fn on_staff(&self, hosted: bool, is_owner: bool, account: &str) -> bool {
        hosted
            && Permission::ALL
                .into_iter()
                .any(|permission| self.can(is_owner, account, permission))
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

    /// The roles `account` holds now, by id: what a flag's evaluation context names
    /// (`crate::ops::flags`).
    pub fn roles_of(&self, account: &str) -> Vec<String> {
        let now = now_secs();
        self.held
            .read()
            .expect("authz lock")
            .get(account)
            .map(|grants| {
                grants
                    .iter()
                    .filter(|(_, until)| until.is_none_or(|until| until > now))
                    .map(|(role, _)| role.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// `role`'s permissions, if there is such a role.
    pub fn permissions_of(&self, role: &str) -> Option<BTreeSet<Permission>> {
        self.roles.read().expect("authz lock").get(role).cloned()
    }

    /// Refused unless `holds` covers every permission `role` holds: what giving or taking it
    /// asks of the person doing so.
    pub fn covers(&self, holds: &BTreeSet<Permission>, role: &str) -> BridgeResult<()> {
        let permissions = self
            .permissions_of(role)
            .ok_or_else(|| unknown_role(role))?;
        beyond(holds, &permissions)
    }

    /// Give `role` to `account`, by `by`, until `until` (Unix seconds) or for good; a grant it
    /// holds already takes the new end. On the chain as `authz.granted`.
    pub async fn grant(
        &self,
        account: &str,
        role: &str,
        by: &str,
        until: Option<u64>,
    ) -> BridgeResult<()> {
        if self.permissions_of(role).is_none() {
            return Err(unknown_role(role));
        }
        let now = now_secs();
        if until.is_some_and(|until| until <= now) {
            return Err(BridgeError::new(
                "invalid_grant",
                "A grant ends after it starts: choose a day still to come.",
            ));
        }
        let grant = Grant {
            account: account.to_string(),
            role: role.to_string(),
            granted_by: by.to_string(),
            granted_at: secs(now),
            expires_at: until.map(secs),
        };
        let detail = match until {
            Some(until) => format!("{role}: {account} until {until}"),
            None => format!("{role}: {account}"),
        };
        transaction!(&self.store, |connection| {
            if !store::account_exists(connection, account).await? {
                return Err(BridgeError::new(
                    "unknown_account",
                    format!("No account here is {account}."),
                )
                .into());
            }
            store::grant(connection, &grant).await?;
            self.record_in(connection, by, "authz.granted", &detail, now)
                .await?;
            self.changed_in(connection, account, now).await
        })?;
        self.reload().await
    }

    /// Take `role` from `account`, by `by`. Whether it held it; on the chain when it did.
    pub async fn revoke(&self, account: &str, role: &str, by: &str) -> BridgeResult<bool> {
        let now = now_secs();
        let removed = transaction!(&self.store, |connection| {
            let removed = store::revoke(connection, account, role).await?;
            if removed {
                let detail = format!("{role}: {account}");
                self.record_in(connection, by, "authz.revoked", &detail, now)
                    .await?;
                self.changed_in(connection, account, now).await?;
            }
            Ok(removed)
        })?;
        self.reload().await?;
        Ok(removed)
    }

    /// Every grant, by account then role, those that ran out included.
    pub async fn grants(&self) -> BridgeResult<Vec<Grant>> {
        transaction!(&self.store, |connection| {
            Ok(store::grants(connection).await?)
        })
    }

    /// Every hub role, built-in first, with its permissions and how many hold it now.
    pub async fn roles(&self) -> BridgeResult<Vec<Role>> {
        let rows = transaction!(&self.store, |connection| {
            Ok(store::roles(connection).await?)
        })?;
        let now = now_secs();
        let held = self.held.read().expect("authz lock");
        let permissions = self.roles.read().expect("authz lock");
        Ok(rows
            .into_iter()
            .map(|row| {
                let holders = held
                    .values()
                    .filter(|grants| {
                        grants.iter().any(|(role, until)| {
                            *role == row.id && until.is_none_or(|until| until > now)
                        })
                    })
                    .count();
                Role {
                    permissions: permissions.get(&row.id).cloned().unwrap_or_default(),
                    holders: u32::try_from(holders).unwrap_or(u32::MAX),
                    row,
                }
            })
            .collect())
    }

    /// `access.changed` on `account`'s stream (`crate::engine::events`), in the caller's transaction:
    /// their UI reads what they may do again. It leaves the transaction scoped to their tenant.
    pub(super) async fn changed_in(
        &self,
        connection: &mut sqlx::AnyConnection,
        account: &str,
        now: u64,
    ) -> Result<(), crate::engine::store::Failed> {
        crate::engine::events::service::access_changed_in(
            &self.store,
            connection,
            account,
            crate::engine::events::service::AccessWhy::Role,
            now,
        )
        .await?;
        Ok(())
    }

    /// A step on the home tenant's chain, in the caller's transaction.
    pub(super) async fn record_in(
        &self,
        connection: &mut sqlx::AnyConnection,
        by: &str,
        event: &str,
        detail: &str,
        now: u64,
    ) -> Result<(), crate::engine::store::Failed> {
        let home = tenants::home_in(connection).await?;
        self.store.scope(connection, &home).await?;
        tenants::record_in(connection, &home, by, event, detail, now).await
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

pub(super) fn unknown_role(role: &str) -> BridgeError {
    BridgeError::new("unknown_role", format!("No role is called {role}."))
}

/// Refused when `wanted` holds a permission `holds` does not.
pub(super) fn beyond(
    holds: &BTreeSet<Permission>,
    wanted: &BTreeSet<Permission>,
) -> BridgeResult<()> {
    let missing: Vec<&str> = wanted
        .difference(holds)
        .map(|permission| permission.as_str())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(BridgeError::new(
            "beyond_your_permissions",
            format!(
                "You do not hold {}, so you cannot give, take or change a role that does.",
                missing.join(", ")
            ),
        ))
    }
}

/// Every role's permissions that the code knows; a built-in role with none is still known.
async fn role_permissions(
    connection: &mut sqlx::AnyConnection,
) -> Result<BTreeMap<String, BTreeSet<Permission>>, sqlx::Error> {
    let mut out: BTreeMap<String, BTreeSet<Permission>> = BTreeMap::new();
    for role in store::roles(connection).await? {
        out.entry(role.id).or_default();
    }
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
