//! Search sessions on one of the user's machines (`search_start`, `search_read`,
//! `search_stop`, `search_list`): its broker runs the search in the background and holds it;
//! the hub names the machine and passes each request on through `Hub::call`, which writes the
//! one audit line. `search_files` (`machines::search`) stays the one-page, nothing-held way.
//!
//! # Owns
//!
//! Nothing: the searches are the broker's (`engine/machine-engine/src/broker/searches.rs`).
//!
//! # Serves
//!
//! - MCP tools `search_start`, `search_read`, `search_stop`, `search_list` (`mcp`), merged in
//!   `Hub::machine_router`.
//!
//! # Settings
//!
//! None. The bounds are the contracts' (`platform/contracts/src/searches.rs`).
//!
//! # Depends on
//!
//! `crate::mcp` (`Hub::call`). A hub with its own accounts reaches files only through the
//! account access admission (`mcp/callers/files`), which admits one file request at a time and
//! holds no session, so it refuses these (`mcp/callers/start`): `search_files` pages there.

mod mcp;
