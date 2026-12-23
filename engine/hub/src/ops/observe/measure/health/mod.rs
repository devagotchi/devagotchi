//! Health: the rows of a range made into what Cloud Admin › Service › Health shows, and the
//! service's objectives with their error budgets (`.ai/ops/patterns/measurement.md`).
//!
//! # Owns
//!
//! Nothing: it reads what `measure` keeps.
//!
//! # Serves
//!
//! `service::measures` and `service::objectives` to `measure::http`.
//!
//! # Depends on
//!
//! `measure::model` (the rows and the histogram arithmetic), `observe::model` (the metrics' names).

pub mod model;
pub mod service;
