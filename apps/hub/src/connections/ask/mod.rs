//! Adding a connection when an AI asks (agentic factory flow F4): `connection_add` is the
//! connections screen's `connections_add` without the key, which only the person types. An AI
//! gives the service and a name; the hub asks the person for the key on its own page
//! (`crate::agenticff::input`) and answers the AI `needs_input` with the link; the person's answer adds the
//! connection exactly as the screen does (the key checked with the service first, then sealed
//! as `connection:<tenant>:<name>`); the AI's next call sees the connection and the key only as
//! set. Given a Vaultix reference instead, it adds the connection at once, as the screen does.
//!
//! # Owns
//!
//! No table: the requests are `crate::agenticff::input`'s, the connections `super::store`'s.
//!
//! # Serves
//!
//! Nothing of its own: `connection_add` is in `super::mcp`, the page in `crate::agenticff::input::http`,
//! which finishes through the action the module declares (`super::module`).
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `super` (adding, the catalog, the connections' list), `input` (asking, the requests).

mod service;

pub(super) use service::CONNECTION_ADD;
