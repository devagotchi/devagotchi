//! AgenticFF in the hub. The board itself (tickets, leases, workflow, approvals, notes that
//! reach agents, the hosted Postgres board, GitHub issue records) is the `devagotchi-agenticff`
//! crate (`agenticff`), re-exported here so the hub names it `crate::agenticff` as it
//! always has, its `board` command line included (`cli`, reaching the hub through the
//! account client, `account::client::AccountHub`). What stays in the hub is how the hub
//! serves it: its MCP tools (`mcp`), the tenant registry that opens hosted boards
//! (`registry`), the GitHub webhook and issue routes (`issue_lifecycle`). Its pages are in
//! `agenticff/web/`, the person's app's typed API in `app`, and what a person does on a board
//! from either (a note, a close, an answer to an approval) in `service`. Contract:
//! `docs/agent-board.md`.
//!
//! # Owns
//!
//! No tables of the hub's own: the board's `board_*` tables are the `devagotchi-agenticff`
//! crate's, in its own migration chain (`services/agenticff/`), in the hub's Postgres.
//!
//! # Serves
//!
//! - The board's MCP tools (`mcp`): `board_*` and `approval_request`, `approval_wait`.
//! - AgenticFF's HTTP API (`http`): projects and their boards, principals, access requests,
//!   grants, policies and events.
//! - The person's app's typed API (`app::http::ENDPOINTS`, `/api/v1/agenticff/`): their
//!   boards, tickets and approvals, mounted with its pages.
//! - The GitHub webhook and issue routes (`issue_lifecycle`), and its pages (`web`).
//!
//! # Settings
//!
//! - `boards`, `account_boards` and `grants` in the hub's config (deploy-time).
//! - `github.repositories` and `DEVAGOTCHI_GITHUB_WEBHOOK_SECRET` (deploy-time).
//! - Each board's own settings, on its board pages.
//!
//! # Depends on
//!
//! `devagotchi-agenticff` (the board), `crate::identity` (who is asking), `crate::machines`
//! (access to run on machines), `crate::engine::store` and `crate::ops` (the audit chain).

pub use devagotchi_agenticff::*;

pub(crate) mod app;
pub(crate) mod http;
pub(crate) mod input;
pub mod issue_lifecycle;
pub mod mcp;
pub mod model;
pub(crate) mod registry;
pub(crate) mod service;
pub(crate) mod web;

#[cfg(test)]
pub(crate) mod tests;
