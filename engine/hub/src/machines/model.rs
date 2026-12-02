//! Machines' wire types for the UI (`.ai/patterns/api.md`): what the add-a-machine screen
//! (`ui/src/routes/(app)/machines/add/`) sends and reads. Adding is `machine_add`'s own input and
//! answer (`mcp::schema`), so the screen and an AI get the same lines; whether the machine is
//! ready is [`MachineReady`], from `machines::readiness`.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use crate::mcp::schema::{MachineAdd, MachineAdded};

/// Where the person adds a machine: the screen, and where signing in returns to.
pub const ADD_PATH: &str = "/machines/add";

/// `GET /api/v1/machines/{name}/ready`: the machine, by the name the person gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct MachineReadyQuery {
    pub name: String,
}

/// Where a machine being added is: what the screen waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum ReadyState {
    /// It has not joined: its line has not run, or the code it shows is not approved yet.
    NotEnrolled,
    /// It joined, and its link is not connected yet.
    Offline,
    /// Its link is connected, and its broker did not answer the probe.
    LinkUpBrokerSilent,
    /// Its broker answered the probe: ready for work.
    Online,
    /// It was revoked: it will not come back under this name.
    Revoked,
}

/// `GET /api/v1/machines/{name}/ready`: where the machine is, in the hub's words, and what to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MachineReady {
    pub name: String,
    pub state: ReadyState,
    pub message: String,
    /// What to do now; `null` once it is online.
    pub next: Option<String>,
}
