//! The paths each part of the product answers under (ADR 0011), and the layer every request
//! passes that serves a path on the name it came on, or sends it to its part's own name once that
//! name is proven.
//!
//! # Owns
//!
//! Nothing in Postgres: the names are `crate::deployment::hosts`'s list.
//!
//! # Serves
//!
//! - `http::route`: the layer, outside the router (inside the tenant layer,
//!   `crate::commercial::tenancy::hosts::http::route`), which also marks the name each request came on
//!   (`crate::deployment::hosts::service::Here`) for every absolute URL the hub writes while serving it.
//! - `model::home`, `model::sent_on`, `model::root_of`: which part a path is, and a name's root.
//!
//! # Settings
//!
//! None: the parts' own names are Cloud Admin › Settings › Domains (`crate::deployment::hosts`).
//!
//! # Depends on
//!
//! `crate::deployment::hosts::service` (the list, the request's name), `crate::commercial::tenancy::hosts` (a tenant's
//! host is left to its own layer), `crate::ui::web::ui_build` (Cloud Admin's first page).

pub mod http;
pub mod model;
pub mod service;
