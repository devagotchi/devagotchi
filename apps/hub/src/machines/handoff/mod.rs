//! Hand-off: a sign-in page an interactive program on a machine asks a person to open (`gh auth
//! login`, `az login --use-device-code`), sent to that person's phone with its code, so a CLI
//! sign-in finishes without SSH and without the person at the machine (Desktop Commander parity
//! C8, from the operator's 24 October session: `raindrop login` over SSH).
//!
//! The link comes from the operation's own output, as the broker offers it
//! (`InteractiveView::links`), never from the AI: an AI cannot send a person an address of its
//! choosing. The page shows the address's host before anything else.
//!
//! # Owns
//!
//! Nothing in Postgres. The hand-offs made in the last [`service::KEPT_FOR`], in this process's
//! memory, held by the machines' links (`crate::machines::link::Links`).
//!
//! # Serves
//!
//! - The MCP tool `operation_hand_off` (`mcp`), scope `machines.run`.
//! - `/machines/hand-off/{id}`, the page the push opens, and its "I did not ask for this"
//!   (`web`).
//!
//! # Settings
//!
//! None. Phones get the push as they get approvals (`crate::clients::notify::push`).
//!
//! # Depends on
//!
//! `crate::clients::mcp::Hub::ask` (reading the operation from its machine), `crate::clients::notify::push`,
//! `crate::ops::audit`.

pub mod mcp;
pub mod model;
pub mod service;
#[cfg(test)]
mod tests;
pub(crate) mod web;

pub use service::HandOffs;
