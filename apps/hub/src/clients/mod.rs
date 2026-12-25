//! Clients: how AI clients and people reach the hub: the MCP surface (`mcp`), the catalog of
//! AI clients and how each connects (`catalog`), and the notifications that reach people's phones,
//! mail and signal sinks (`notify`). The service of ADR 0034's category `clients`.
//!
//! # Owns
//!
//! Each sub-domain's own tables: `notify`'s `push_`, `mail_` and `signal_`; `mcp` and `catalog` none.
//!
//! # Serves
//!
//! The MCP endpoint and its tools (`mcp`), the client catalog's endpoints (`catalog`) and the
//! notification endpoints and pages (`notify`), each listed in its front door.
//!
//! # Settings
//!
//! Each sub-domain's, as its front door says.
//!
//! # Depends on
//!
//! The domains each sub-domain names in its front door; `devagotchi-connectors` (the catalog's data).
//!
//! Card: `.ai/clients/README.md`.
pub mod catalog;
pub mod mcp;
pub mod notify;
