//! The roles screen's wire types (`.ai/engine/patterns/api.md`): each permission by area, each role with
//! its permissions and holders, and the changes the screen sends. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One permission as the roles screen shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PermissionView {
    /// `domain:action`.
    pub id: String,
    /// What it lets a person do, in plain words.
    pub label: String,
    /// Whether a role may be given it now (`support:act-as` waits for R5).
    pub offered: bool,
}

/// One area's permissions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AreaView {
    pub id: String,
    pub label: String,
    pub permissions: Vec<PermissionView>,
}

/// One role, built in or the hub's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RoleView {
    /// `[a-z0-9-]`, its id in `authz_roles`.
    pub id: String,
    pub name: String,
    pub description: String,
    /// Built in: its permissions are the code's, never edited or deleted.
    pub builtin: bool,
    /// Its permissions, `domain:action`, in the catalogue's order.
    pub permissions: Vec<String>,
    /// How many people hold it now (grants that have not run out).
    pub holders: u32,
}

/// `GET /api/v1/authz/roles`: every role with its permissions, and the permissions by area.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RolesAnswer {
    /// The built-in roles first, then the hub's own by name.
    pub roles: Vec<RoleView>,
    pub areas: Vec<AreaView>,
    /// Whether the reader makes, changes and deletes the hub's own roles (`roles:manage`).
    pub can_change: bool,
    /// The permissions the reader holds: a role they make or change may hold only these.
    pub yours: Vec<String>,
}

/// `POST /api/v1/authz/roles/make`: a role of the hub's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RoleMake {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// `domain:action`, each offered and held by the maker.
    pub permissions: Vec<String>,
}

/// `POST /api/v1/authz/roles/edit`: a role of the hub's own, renamed or given other permissions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RoleEdit {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub permissions: Vec<String>,
}

/// `POST /api/v1/authz/roles/delete`: a role of the hub's own that nobody holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RoleDelete {
    pub id: String,
}
