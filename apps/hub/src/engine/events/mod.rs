//! Events: one stream of what happened, per account (ADR 0008), worded once so every surface
//! that shows it (the dashboard, the phone app, an AI app through the plugin, email) says the
//! same: "Machine laptop responded".
//!
//! # Owns
//!
//! In the hub's Postgres: `events_stream` (migration 0059). Each row is one event of one account:
//! its kind, its subject, its words and its link. It is append-only, tenant-scoped by row-level
//! security, ordered by `seq` (a reader's cursor), and every insert notifies `devagotchi_events`.
//! Also the catalog of kinds and their words (`model::Kind`).
//!
//! # Serves
//!
//! - `events_list` (`http`): the signed-in person's events after a cursor, newest last; asked as
//!   `text/event-stream`, live from there (`live`, E3): each event as it is appended, and
//!   `access.changed` when a flag's rules change.
//! - `service::Events::append`: every producer's one way in (sessions-and-events E2).
//!
//! # Settings
//!
//! - None yet. Retention, like visits', comes with E7.
//!
//! # Depends on
//!
//! - `store` for the transaction and the tenant scope.
//! - `web::routes::who` for who is asking.

pub mod http;
pub mod live;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
