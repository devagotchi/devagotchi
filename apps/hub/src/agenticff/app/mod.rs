//! AgenticFF in the person's app: their boards with the agents at work on them, one board's
//! tickets, one ticket's whole story with a note or a close, and the approvals that wait for
//! them, as typed endpoints the app's screens (`apps/web/src/routes/(space)/agenticff/`) are drawn from,
//! phone first. The shapes are `crate::agenticff::model`'s.
//!
//! # Owns
//!
//! No tables: every answer is read from the boards (`devagotchi-agenticff`), and every change is
//! a person's act on one (`agenticff::service`), the same as the hub's own ticket and approvals
//! pages make (`agenticff/web/`).
//!
//! # Serves
//!
//! - Its typed API (`http::ENDPOINTS`, under `/api/v1/agenticff/`), mounted with AgenticFF's
//!   pages (`agenticff::web::routes`): who is asking comes from the browser's session, a read
//!   only from this hub's pages and a change only with this hub's origin. The approvals
//!   screen's endpoints are its sub-domain's (`approvals`).
//!
//! # Settings
//!
//! None of its own: each board's workflow and settings, and the person's preferences for
//! approving ahead of time (`identity::preferences`, on their page).
//!
//! # Depends on
//!
//! `crate::agenticff` (the board resolver `Hub::board_access`, the approvals pages' reads and
//! `agenticff::service` for every change), `crate::identity` (who is asking, their preferences)
//! and the audit through `agenticff::service`.

pub(crate) mod approvals;
pub mod http;
pub(crate) mod service;
