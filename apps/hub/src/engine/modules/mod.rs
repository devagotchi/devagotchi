//! Modules: how the hub is extended (ADR 0046). A capability declares itself once, in its own
//! front door: its endpoints and routes, its tools, tables and screens, the flag that turns it
//! off, the secrets it keeps and how it says it is well. The hub plugs in what it declares and
//! names nothing inside it.
//!
//! # Owns
//!
//! No table. The list of the hub's own modules (`service::CORE`).
//!
//! # Serves
//!
//! - `GET /api/v1/modules` (`http`), for Cloud Admin › Service › Modules
//!   (`apps/web/src/routes/(ops)/cloud/service/modules/`).
//! - The typed API's list (`engine::api`), the router (`ui::web::http`), the flags
//!   (`ops::flags`), the actions a person finishes (`agenticff::input`) and the vault's inventory
//!   (`engine::database`), which read the modules here instead of naming them.
//!
//! # Settings
//!
//! None of its own: a module's switch is an ops flag (`flags_set`).
//!
//! # Depends on
//!
//! Each module's `MODULE`; the types a declaration is made of, from their owners: `ops::flags`,
//! `agenticff::input`, `engine::database`.

pub(crate) mod http;
pub mod model;
pub mod service;

#[cfg(test)]
mod tests;

pub use model::{Audience, Module, Screen};
