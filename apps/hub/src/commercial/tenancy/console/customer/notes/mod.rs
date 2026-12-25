//! The staff's notes about a customer (POA&M 77; the operator console plan's Customers detail,
//! "notes"): on a customer's page, dated lines staff keep about them, each with its author. Staff
//! who may read customers read them; staff who may manage customers add one, and delete their own.
//! The customer never sees them.
//!
//! # Owns
//!
//! In the hub's Postgres: `tenancy_notes` (migration 0080), under row-level security that is the
//! staff's permissions themselves (`devagotchi.authz_can`): a transaction acting as anyone else,
//! the customer included, sees and writes none. Every add and delete is a step on the hub's chain,
//! never with the note's words (`tenant.note_added`, `tenant.note_deleted`).
//!
//! # Serves
//!
//! `tenancy_note_add` and `tenancy_note_delete` (`http.rs`, listed with the operator's in one
//! `tenancy` client), for staff holding `customers:manage`; the notes are listed on the customer's
//! page (`tenancy_customer_get`, `customers:read`).
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `crate::identity::authz` (the gate, and acting as the staff member in the store), `identity::accounts`
//! (the authors' names, the hub's chain), the customer's page (`customer::store`, which spaces are
//! customers').

pub mod http;
pub mod model;
mod store;

#[cfg(test)]
mod tests;
