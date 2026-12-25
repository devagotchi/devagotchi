//! Commercial: what a hub that hosts many customers adds: tenancy, organisations, plans and
//! invites (`tenancy`), and the seam the commercial edition plugs into (`extensions`, ADR 0007).
//! The service of ADR 0034's category `commercial`.
//!
//! # Owns
//!
//! `tenancy`'s `tenancy_`, `org_` and `project_` tables; `extensions` none.
//!
//! # Serves
//!
//! The operator's and the organisations' pages and endpoints (`tenancy`); `extensions` serves
//! what the edition mounts through it.
//!
//! # Settings
//!
//! Each sub-domain's, as its front door says.
//!
//! # Depends on
//!
//! The domains each sub-domain names in its front door.
//!
//! Card: `.ai/commercial/README.md`.
pub mod extensions;
pub(crate) mod tenancy;
