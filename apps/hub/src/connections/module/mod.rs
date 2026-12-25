//! What connections gives the hub as a module (`super::MODULE`): the action a person finishes, the
//! secrets it keeps sealed for the service itself, how it says it is well, and the answer while
//! its switch is off.
//!
//! # Owns
//!
//! No table: what it reads is `super::store`'s.
//!
//! # Serves
//!
//! `crate::engine::modules`, through the declaration; `super::mcp`, the switch.
//!
//! # Settings
//!
//! The switch, `super::model::ON`.
//!
//! # Depends on
//!
//! `super::ask` (finishing an add), `engine::database` (a sealed secret's shape), `agenticff::input`
//! (an action's), `ops::flags`.

mod service;

#[cfg(test)]
mod tests;

pub(super) use service::{ADD, check, vault};
