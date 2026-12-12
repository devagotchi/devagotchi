//! Widgets: what a widget is and who may move one.
//!
//! # Owns
//!
//! `widget_*` tables (migration 0099).
//!
//! # Serves
//!
//! `/widgets` and the MCP tool `widget_move`.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `crate::identity` for who may move one.

mod model;
