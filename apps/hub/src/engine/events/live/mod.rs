//! The account's stream, live (sessions-and-events E3, ADR 0017 point 4): `events_list` asked as
//! `text/event-stream` stays open and sends each event of the account as it is appended, woken by
//! Postgres's `NOTIFY` (`devagotchi_events`, every append's hint), from the cursor it was asked
//! for (`after`, or the browser's `Last-Event-ID` when it reconnects). One listener per hub
//! process ([`Live::serve`]) hands every hint to the open streams through a broadcast channel;
//! each stream reads its own account's rows itself, scoped to its tenant, so a hint names ids
//! only and nothing crosses a tenant.
//!
//! A change to a flag's rules (`devagotchi_flags_changed`) concerns everyone and is kept on no
//! account's stream: every open stream is sent one `access.changed` for it, with no `id`, so a
//! reconnect resumes from the account's last kept event (ADR 0027 point 2: the UI reads the one
//! answer again).

//!
//! # Owns
//!
//! Nothing stored: the hints are Postgres's `NOTIFY`, the events the account's own rows.
//!
//! # Serves
//!
//! - `service::Live`, one per hub process, held by its config (`HubConfig::live`) and started at
//!   `serve` (`Live::serve`).
//! - `service::watch`: `events_list` asked as `text/event-stream` (`events::http`).
//!
//! # Depends on
//!
//! The events' store and catalog, the flags' change channel (`flags::service::CHANGED`).

pub mod service;
