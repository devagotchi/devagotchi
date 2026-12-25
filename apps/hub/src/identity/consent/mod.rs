//! Consent: what a person sees and chooses before an AI app connects to their account. The
//! approval screen is the UI's (`apps/web/src/routes/(access)/oauth/authorize/`); the hub serves it on
//! `GET /oauth/authorize` once the request checks out (`web/oauth.rs`).
//!
//! # Owns
//!
//! Nothing stored: an approval becomes an authorization code (`accounts::oauth`).
//!
//! # Serves
//!
//! The consent JSON's wire types and the answer they carry (`model`), for
//! `GET /api/v1/identity/consent` (`identity::http`); the form the screen posts is read back
//! by `web::consent` and `web::ai_session`.
//!
//! # Depends on
//!
//! `identity::model` (the switches' words, what an app can never do), `identity::service`
//! (`Scopes`), `config` (the session lengths).

pub mod model;

pub use model::*;
