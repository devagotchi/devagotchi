//! Machines: the computers, servers and devspaces that reach this hub, and everything the hub
//! does to reach them (structure-cleanup S4, `.ai/engine/patterns/layout.md`).
//!
//! # Owns
//!
//! In the hub's Postgres (migration 0026, Postgres only): `machine_devices` (each machine's
//! name, key, owner, revocation) and `machine_enroll_codes` (one-time join codes, as SHA-256).
//! People's phones (`push_subscriptions`) are `crate::clients::notify`'s. Nothing in the state directory.
//! `machine_root_steps` and the root-step key are `root_steps`'.
//!
//! # Serves
//!
//! - `/link`: the WebSocket each machine's `devagotchi link` holds open (`link`).
//! - The typed API (`http`, `.ai/engine/patterns/api.md`) of the add-a-machine screen
//!   (`/machines/add`): `POST /api/v1/machines/add` and `GET /api/v1/machines/{name}/ready`.
//!   Adding is one action with the tool `machine_add`: the same input and audit line.
//! - Readiness (`readiness`): a linked machine is `online` only while its broker answers.
//! - `/join/<code>` and `/join/<code>.ps1`: the one line that installs and joins a machine
//!   (`join`); `/dist`: the builds machines install and update from (`downloads`).
//! - MCP tools, through `crate::hub`: `machines`, `machine_add`, `machine_update`, `run`,
//!   `operation_*` and the file tools (`run`, `files`, `search`, `update`), search sessions
//!   (`search_start`, `search_read`, `search_stop`, `search_list`: `searches`), documents
//!   (`read_pdf`, `write_pdf`, `edit_pdf`, `read_xlsx`, `write_xlsx`, `edit_xlsx`, `read_docx`,
//!   `write_docx`, `edit_docx`: `documents`),
//!   and a machine's settings, processes
//!   and whether its broker answers (`system`: `machine_inspect`), and the caller's own calls
//!   to them (`history`, from the audit); `machine_router` puts the routers here together.
//! - `operation_heartbeat`: account-backed renewal of an existing interactive admission;
//!   the local adapter has no hosted grant authority to renew.
//! - Root steps (`root_steps`): `run` with `as_root`, approved with a passkey on
//!   `/machines/root-steps/{id}`, run once by the machine's root helper (parity C6).
//! - Pages: Machines and a machine's page (`crate::machines::web::forms`, `crate::machines::web::machine`).
//!
//! # Settings
//!
//! - `machines.auto_update` (`crate::engine::config::machines`): set in the hub's config today; its
//!   page comes with free-edition U0.
//! - Brokers the hub reaches on its own host: the hub's config (deploy-time).
//!
//! # Depends on
//!
//! `crate::audit` (every call is recorded), `crate::push` (a machine going offline or joining
//! reaches its people's phones), `crate::engine::config`, `crate::site` (the words), the `link` and
//! `contracts` crates.

pub(crate) mod access;
pub mod catalog;
pub(crate) mod cli;
pub mod clis;
pub mod devices;
pub mod documents;
pub mod downloads;
pub mod files;
pub mod handoff;
pub mod history;
pub(crate) mod http;
pub mod join;
pub mod link;
mod manage;
pub mod model;
mod operations;
pub mod readiness;
pub mod root_steps;
mod routes;
pub mod run;
pub mod search;
pub mod searches;
pub mod system;
#[cfg(test)]
mod tests;
pub mod transfer;
pub mod update;
pub(crate) mod web;
pub mod workflows;

pub(crate) use routes::routes;

impl crate::clients::mcp::Hub {
    /// The tools that work on one named machine: running commands, its files, searching them,
    /// its documents, and its settings and processes; and the caller's own calls to machines.
    pub(crate) fn machine_router() -> rmcp::handler::server::router::tool::ToolRouter<Self> {
        Self::manage_router()
            + Self::operations_router()
            + Self::run_router()
            + Self::files_router()
            + Self::search_router()
            + Self::searches_router()
            + Self::documents_router()
            + Self::xlsx_router()
            + Self::docx_router()
            + Self::system_router()
            + Self::history_router()
    }
}

/// The hub's clock in Unix seconds and its random bytes, used well beyond machines; they
/// live here until a domain of their own takes them.
pub use devices::now_secs;
pub use link::random;
