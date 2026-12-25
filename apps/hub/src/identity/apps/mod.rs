//! Connected apps: the AI apps a person connected to their account, and what they do about
//! them later (connect-scopes rule 7): turn a switch on or off, or end a session now.
//!
//! # Owns
//!
//! Nothing of its own: a connection is a token family in `oauth_tokens`, the OAuth server's
//! table, read and changed here (`store`).
//!
//! # Serves
//!
//! `GET /api/v1/identity/apps`, `POST /api/v1/identity/apps/scopes` and
//! `POST /api/v1/identity/apps/end` ([`http`]), for the connected apps screen
//! (`apps/web/src/routes/(space)/apps/`, at `identity::model::APPS_PATH`). An app refused a tool for a
//! switch it lacks is pointed there (`scope_missing`'s `next`).
//!
//! # Depends on
//!
//! `identity::accounts` (the families and the account's chain), `identity::service::Scopes`
//! (the claim), `ops::audit` (the audit line), `web::routes::who` (the session).

pub(crate) mod http;
pub mod model;
pub mod store;
