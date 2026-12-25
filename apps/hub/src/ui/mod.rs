//! UI: what the hub draws and hands to the app: the server-drawn pages, the shell and the UI's
//! build it serves (`web`), and the knowledge shown beside a screen (`knowledge`). The service of
//! ADR 0034's category `ui`.
//!
//! # Owns
//!
//! None of its own.
//!
//! # Serves
//!
//! Every server-drawn page and the UI's build (`web`), and the knowledge endpoints (`knowledge`).
//!
//! # Settings
//!
//! Each sub-domain's, as its front door says.
//!
//! # Depends on
//!
//! The domains each sub-domain names in its front door.
//!
//! Card: `.ai/ui/README.md`.
pub mod knowledge;
pub mod web;
