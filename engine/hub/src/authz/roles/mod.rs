//! The roles screen: roles and their permissions (platform-foundations R4). Its endpoints are in
//! `http.rs`; making, changing and deleting a role are `Authz`'s operations in `service.rs`, beside
//! the grants in `authz/service.rs`.

pub mod http;
pub mod model;
pub mod service;
