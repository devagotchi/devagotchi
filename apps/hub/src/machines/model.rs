//! Machines' wire types for the UI (`.ai/engine/patterns/api.md`): what the add-a-machine screen
//! (`apps/web/src/routes/(space)/machines/add/`) sends and reads. Adding is `machine_add`'s own input and
//! answer (`mcp::schema`), so the screen and an AI get the same lines; whether the machine is
//! ready is [`MachineReady`], from `machines::readiness`.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use crate::clients::mcp::schema::{MachineAdd, MachineAdded};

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

/// `GET /api/v1/machines`: the person's machines and where each is now, the MCP tool
/// `machines`' own answer, for the home dashboard (`apps/web/src/routes/(space)/home/`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MachinesAnswer {
    pub machines: Vec<MachineRow>,
}

/// One machine, as the dashboard shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MachineRow {
    /// The name to pass as `machine` to the machine tools.
    pub name: String,
    /// `local` (a broker on the hub's own host) or `linked` (a machine that dials in).
    pub kind: String,
    /// `online`, `link_up_broker_silent`, `offline`, `not_enrolled` or `revoked`.
    pub status: String,
    /// When it joined, in Unix seconds (linked machines).
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub enrolled_at: Option<u64>,
    /// The person added it themself: only they reach it, and they can revoke it.
    pub owned: bool,
    /// The build it runs, as its link said.
    pub build: Option<String>,
    /// An update running on it, or how the last one failed.
    pub update: Option<String>,
    /// Why it is not online, and what to do.
    pub note: Option<String>,
    pub next: Option<String>,
}

impl From<crate::clients::mcp::schema::Machine> for MachineRow {
    fn from(machine: crate::clients::mcp::schema::Machine) -> Self {
        Self {
            name: machine.name,
            kind: machine.kind.to_string(),
            status: machine.status.to_string(),
            enrolled_at: machine.enrolled_at,
            owned: machine.owned,
            build: machine.build,
            update: machine.update,
            note: machine.note.map(str::to_string),
            next: machine.next.map(str::to_string),
        }
    }
}

/// `GET /api/v1/machines/waiting`: the machines asking to join that this person asked to add,
/// for the dashboard's "Waiting for you" (operator, 2026-12-12: a machine an AI adds queues on
/// the dashboard, by email and on the phone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MachinesWaiting {
    pub waiting: Vec<MachineWaiting>,
}

/// One machine asking to join.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MachineWaiting {
    /// The name it asks to join as.
    pub name: String,
    /// When its request ends, in Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub expires_at: u64,
}

/// `POST /api/v1/machines/approve`: the code the machine shows, as the person reads it there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct MachineApprove {
    pub code: String,
}
