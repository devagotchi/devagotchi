//! Plans and prices an operator keeps on the console (operator, 2026-12-11: "UI driven and built
//! like a proper commercial service", "properly integrating with postgres"). Once an operator
//! saves them, they are the hub's plans in place of the site file's: every reader of the site's
//! plans (limits, the default a new customer starts on, the landing page's Plans section, the
//! console) sees them, because the site cell lays them over the site it read
//! (`site::SiteCell::set_plans`).
//!
//! # Owns
//!
//! `tenancy_plans` (migration 0057): each plan as the site file writes it, in order.
//!
//! # Serves
//!
//! `tenancy_plans_get` (staff) and `tenancy_plans_set` (operators), `http.rs`, for the
//! console's Plans tab (`apps/web/src/routes/(cloud)/cloud/plans/`).
//!
//! # Depends on
//!
//! The site's plan rules (`site::plans::check_plans`) and the console's gates
//! (`tenancy::console::http`).

pub mod http;
pub mod model;
pub(crate) mod store;
