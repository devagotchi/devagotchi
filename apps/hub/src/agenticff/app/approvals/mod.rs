//! The approvals screen of the person's app (`apps/web/src/routes/(space)/agenticff/approvals/`, the
//! address a push and the asks list send the person to: `model::approval_page`): what waits for
//! their yes or no on every board they decide on, and what they approved ahead of time.
//!
//! # Owns
//!
//! No tables: the approvals are tickets on the boards, and what is approved ahead of time is
//! in each board's settings (`devagotchi_agenticff::approval`).
//!
//! # Serves
//!
//! - `agenticff_approvals_list`, `agenticff_approval_decide` and `agenticff_standing_revoke`
//!   (`http`), listed with the app's others in `super::http::ENDPOINTS`.
//!
//! # Settings
//!
//! The person's preferences for approving ahead of time (`identity::preferences`): for how
//! many days, whether steps are offered, and the kinds that always ask them.
//!
//! # Depends on
//!
//! The approvals page's reads (`web::approvals::pending`, `ahead`) and the person's answer
//! (`agenticff::service::decide`, `revoke`), so the page and the app answer alike and audit alike.

pub mod http;
mod service;
