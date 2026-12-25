//! Input: what an AI cannot know, asked of its person (`.ai/agenticff/plans/agenticff-factory-flow.md`
//! §3.2 and §3.3, F4). An action an AI calls without a field only the person can give answers
//! `needs_input` (`devagotchi_contracts::NeedsInput`) with a link to this hub's own page; the
//! person opens it signed in as the account the AI acts for, answers there, and a secret goes
//! from that page straight to the sealed store of the action that takes it. The AI calls the
//! action again with the request's id and sees what was done, and a secret only as
//! `{field, set: true, label, set_at}`. One implementation for every domain: an action asks
//! through [`service::Inputs::ask`], and says what answering does in [`service::finish`].
//!
//! # Owns
//!
//! In the hub's Postgres: `input_requests` (migration 0050), one row per request, bound to its
//! tenant and the account whose token or session started the action, never holding a secret,
//! under the tenant's row-level security (`store`). A tenant's expired rows are deleted when
//! its next request is made.
//!
//! # Serves
//!
//! - `GET /api/v1/input/{id}` and `POST /api/v1/input/submit` (`http`), for the page
//!   `/input?request=<id>` (`apps/web/src/routes/(space)/input/`, at `model::PAGE_PATH`).
//! - No MCP tool of its own: each action's tool asks (`connection_add`, in `connections`).
//!
//! # Settings
//!
//! None: a request waits [`service::WAITS_SECS`].
//!
//! # Depends on
//!
//! `identity` (the accounts store, the tenant's chain, the browser's session), `connections`
//! (adding a connection, the first action that asks), `mcp` (the audit), `web` (the origin
//! check).

pub(crate) mod asks;
pub(crate) mod http;
pub mod model;
pub(crate) mod service;
pub mod store;

#[cfg(test)]
mod tests;
