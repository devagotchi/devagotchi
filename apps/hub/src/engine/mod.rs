//! Engine: the hub's shared plumbing: the typed API (`api`), the command line (`cli`), its
//! configuration (`config`), the database tools (`database`), the event stream (`events`), the
//! kernel's lexicon (`kernel`), what a capability plugs into (`modules`, ADR 0046), what a call
//! with a key obeys (`outbound`), the Postgres store (`store`), and the clock and random bytes
//! (`system`). The service of ADR 0034's category `engine`.
//!
//! # Owns
//!
//! Each sub-domain's own tables: `store`'s `store_`, `events`' `events_`, `kernel`'s `kernel_`,
//! `database`'s `database_`.
//!
//! # Serves
//!
//! The typed API's list of every domain (`api`), the `devagotchi hub` command line (`cli`) and
//! each sub-domain's endpoints, as its front door says.
//!
//! # Settings
//!
//! The deploy-time config every domain's section is read from (`config`, ADR 0022).
//!
//! # Depends on
//!
//! The domains each sub-domain names in its front door; `devagotchi-store`, `devagotchi-kernel`.
//!
//! Card: `.ai/engine/README.md`.
pub mod api;
pub(crate) mod cli;
pub(crate) mod config;
pub(crate) mod database;
pub(crate) mod events;
pub(crate) mod kernel;
pub mod modules;
pub(crate) mod outbound;
pub(crate) mod store;
pub(crate) mod system;
