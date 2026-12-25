//! The roles screen's operations on `Authz` (platform-foundations R4): a role of the service's own
//! made, changed and deleted, by someone who holds every permission it holds; each change a step
//! on the home tenant's chain, and whoever holds a changed role told their access changed
//! (`access.changed`, ADR 0027 point 2).

use std::collections::BTreeSet;

use devagotchi_contracts::{BridgeError, BridgeResult};

use crate::engine::store::{secs, transaction};
use crate::engine::system::now_secs;
use crate::identity::authz::model::{Permission, builtin};
use crate::identity::authz::service::{Authz, beyond, unknown_role};
use crate::identity::authz::store::{self, RoleRow};

impl Authz {
    /// Make a role of the hub's own, by `by`, who holds `holds`. Its id, from its name.
    pub async fn make_role(
        &self,
        by: &str,
        holds: &BTreeSet<Permission>,
        name: &str,
        description: &str,
        permissions: &[String],
    ) -> BridgeResult<String> {
        let (name, description, permissions) = checked(holds, name, description, permissions)?;
        let now = now_secs();
        let id = transaction!(&self.store, |connection| {
            let roles = store::roles(connection).await?;
            if roles
                .iter()
                .any(|role| role.name.eq_ignore_ascii_case(&name))
            {
                return Err(role_exists(&name).into());
            }
            let id = free_id(&name, &roles);
            let row = RoleRow {
                id: id.clone(),
                name: name.clone(),
                description: description.clone(),
                builtin: false,
            };
            let names = names(&permissions);
            store::make_role(connection, &row, &names, by, secs(now)).await?;
            let detail = format!("{id}: {}", names.join(" "));
            self.record_in(connection, by, "authz.role_made", &detail, now)
                .await?;
            Ok(id)
        })?;
        self.reload().await?;
        Ok(id)
    }

    /// Rename a role of the hub's own or change its permissions, by `by`, who holds `holds`
    /// and every permission it held before.
    pub async fn edit_role(
        &self,
        by: &str,
        holds: &BTreeSet<Permission>,
        id: &str,
        name: &str,
        description: &str,
        permissions: &[String],
    ) -> BridgeResult<()> {
        self.own_role(holds, id)?;
        let (name, description, permissions) = checked(holds, name, description, permissions)?;
        let now = now_secs();
        // Whoever holds it now is told their access changed, as the change commits.
        let holders: Vec<String> = self
            .held
            .read()
            .expect("authz lock")
            .iter()
            .filter(|(_, grants)| {
                grants
                    .iter()
                    .any(|(role, until)| role == id && until.is_none_or(|until| until > now))
            })
            .map(|(account, _)| account.clone())
            .collect();
        transaction!(&self.store, |connection| {
            let roles = store::roles(connection).await?;
            if roles
                .iter()
                .any(|role| role.id != id && role.name.eq_ignore_ascii_case(&name))
            {
                return Err(role_exists(&name).into());
            }
            let row = RoleRow {
                id: id.to_string(),
                name: name.clone(),
                description: description.clone(),
                builtin: false,
            };
            let names = names(&permissions);
            if !store::edit_role(connection, &row, &names).await? {
                return Err(unknown_role(id).into());
            }
            let detail = format!("{id}: {}", names.join(" "));
            self.record_in(connection, by, "authz.role_changed", &detail, now)
                .await?;
            for holder in &holders {
                self.changed_in(connection, holder, now).await?;
            }
            Ok(())
        })?;
        self.reload().await
    }

    /// Delete a role of the hub's own that nobody holds now, by `by`, who holds `holds`.
    pub async fn delete_role(
        &self,
        by: &str,
        holds: &BTreeSet<Permission>,
        id: &str,
    ) -> BridgeResult<()> {
        self.own_role(holds, id)?;
        let holders = self
            .roles()
            .await?
            .into_iter()
            .find(|role| role.row.id == id)
            .map_or(0, |role| role.holders);
        if holders > 0 {
            return Err(BridgeError::new(
                "role_held",
                format!("{holders} people hold this role: take it from them first."),
            ));
        }
        let now = now_secs();
        transaction!(&self.store, |connection| {
            if !store::delete_role(connection, id).await? {
                return Err(unknown_role(id).into());
            }
            self.record_in(connection, by, "authz.role_deleted", id, now)
                .await
        })?;
        self.reload().await
    }

    /// Refused unless `id` is a role of the hub's own that `holds` covers.
    fn own_role(&self, holds: &BTreeSet<Permission>, id: &str) -> BridgeResult<()> {
        if builtin(id).is_some() {
            return Err(BridgeError::new(
                "builtin_role",
                "A built-in role is the code's: make a role of the service's own instead.",
            ));
        }
        self.covers(holds, id)
    }
}

fn role_exists(name: &str) -> BridgeError {
    BridgeError::new(
        "role_exists",
        format!("A role is called {name} already: choose another name."),
    )
}

/// A role's name, description and permissions, as a person may make it.
fn checked(
    holds: &BTreeSet<Permission>,
    name: &str,
    description: &str,
    permissions: &[String],
) -> BridgeResult<(String, String, BTreeSet<Permission>)> {
    let invalid = |message: &str| BridgeError::new("invalid_role", message);
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err(invalid("A role's name is 1 to 60 characters."));
    }
    let description = description.trim();
    if description.chars().count() > 300 {
        return Err(invalid("A role's description is at most 300 characters."));
    }
    let mut chosen = BTreeSet::new();
    for text in permissions {
        let permission = Permission::parse(text).ok_or_else(|| {
            BridgeError::new(
                "unknown_permission",
                format!("No permission is called {text}."),
            )
        })?;
        if !permission.offered() {
            return Err(BridgeError::new(
                "not_offered",
                format!("{text} is not given to a role yet: what it opens is still to be built."),
            ));
        }
        chosen.insert(permission);
    }
    if chosen.is_empty() {
        return Err(invalid("A role holds at least one permission."));
    }
    beyond(holds, &chosen)?;
    Ok((name.to_string(), description.to_string(), chosen))
}

fn names(permissions: &BTreeSet<Permission>) -> Vec<&'static str> {
    Permission::ALL
        .into_iter()
        .filter(|permission| permissions.contains(permission))
        .map(Permission::as_str)
        .collect()
}

/// A role id from `name` (`[a-z0-9-]`, at most 48), not one of `roles`'.
fn free_id(name: &str, roles: &[RoleRow]) -> String {
    let mut base = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            base.push(c);
        } else if !base.ends_with('-') && !base.is_empty() {
            base.push('-');
        }
    }
    let base: String = base.trim_end_matches('-').chars().take(40).collect();
    let base = if base.is_empty() { "role".into() } else { base };
    let taken = |id: &str| roles.iter().any(|role| role.id == id) || builtin(id).is_some();
    let mut id = base.clone();
    let mut n = 2;
    while taken(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}
