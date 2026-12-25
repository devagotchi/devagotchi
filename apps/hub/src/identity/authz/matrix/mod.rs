//! The access matrix (platform-foundations R3, R4; ADR 0027 point 1): for each typed endpoint,
//! who may call it and the gates after that, declared once as data (`model::TABLE`) for a person
//! to review. `authz::tests::proof` holds the running hub to it over HTTP for every caller and in
//! Postgres, and writes it out as `docs/roles-and-permissions.md`; `devtool/api-codegen` writes
//! each endpoint's decision into the UI's generated client (`needs`), so a page's declared
//! permission is held to what its endpoints check (`apps/web/src/routes/pages.test.ts`).
//!
//! # Owns
//!
//! Nothing stored.
//!
//! # Serves
//!
//! `model::TABLE` and `model::row_of`, to the proof, the published page and the generator
//! (through `crate::engine::api::needs`).
//!
//! # Depends on
//!
//! The permissions (`authz::model`) and each flag's declaring domain.

pub mod model;
