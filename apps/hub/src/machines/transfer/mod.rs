//! Transfer: a whole file moved between machines (`file_copy`, Desktop Commander parity C7, from
//! the operator's 24 October session: a 25 MB build moved over SSH). The hub reads the source in
//! chunks and writes each to the destination (`file_chunk_read`, `file_chunk_write`, remote file
//! access version 6), hashing every byte it relays; the last chunk carries that SHA-256, and the
//! destination's broker moves the file into place only when it matches. One AI call, one audit
//! line, whatever the size up to 1 GiB.
//!
//! # Owns
//!
//! Nothing: a transfer's state is its part file on the destination and the loop in `service`.
//!
//! # Serves
//!
//! The MCP tool `file_copy` (`mcp`): scope `files.write`, and `files.read` too
//! (`identity::accounts::api_keys::also_needs`).
//!
//! # Settings
//!
//! None. A machine's own policy and the account's machine grants decide each chunk, as they decide
//! every file request.
//!
//! # Depends on
//!
//! `crate::clients::mcp::Hub::ask` (each chunk, routed and granted as any file request), `crate::ops::audit`.

pub mod mcp;
pub mod model;
pub mod service;
#[cfg(test)]
mod tests;
