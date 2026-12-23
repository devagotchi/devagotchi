//! Measure: the hub's own measurements kept in its own Postgres, so Cloud Admin › Service › Health
//! reads them with no outside collector (`.ai/ops/patterns/measurement.md`; platform-foundations T1, F4).
//!
//! An in-process reader of the hub's OpenTelemetry metrics (`service::Rollups`, a periodic reader
//! every minute, delta temporality) sits beside the export's, whether or not anything is exported:
//! each minute's histograms (count, sum, buckets), counters (their increase) and levels (gauges, the
//! pool) become rows, one a metric and a set of attributes (bounded labels only, rule 4). Each hour
//! once over is rolled up from its minutes, every process's added; minutes are kept 2 days, hours 35
//! days, so the 28-day objectives read from them. Health makes them into requests, errors and
//! latency (p50, p95, p99 from the histograms' buckets, never an average of averages) per route
//! template and per MCP tool, the objectives with their error budgets, the store's queries and pool,
//! outside calls by provider, and the processes.
//!
//! # Owns
//!
//! `observe_minutes` and `observe_hours` (migration 0074).
//!
//! # Serves
//!
//! `observe_health_get` (`http`); `service::Rollups` and `service::run` to `observe::service`.
//!
//! # Depends on
//!
//! OpenTelemetry's SDK (its metric data), the store, `observe::model` (the metrics' names).

pub mod health;
pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
