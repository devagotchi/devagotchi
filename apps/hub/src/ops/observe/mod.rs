//! Observe: what the hub says about itself while it runs, in one setup
//! (`.ai/ops/patterns/measurement.md`; platform-foundations D6, T1 and F4).
//!
//! - **Its log.** Every event goes to the JSON-lines file a day under `<state>/logs`
//!   (`devagotchi_diagnostics::logs`, which the diagnostics bundle reads) and to standard error:
//!   plain lines on a terminal, JSON lines under systemd or Docker
//!   (`devagotchi_diagnostics::console`). The level is `log.level` with `DEVAGOTCHI_LOG` over it;
//!   each line inside a request carries its id; no secret or email address reaches a line. The
//!   words an operator reads at start-up (the ready line callers wait for) are said as they always
//!   were (`announce`).
//! - **Each request** (`http`): an id (a trusted proxy's `traceparent` or `x-request-id`, else the
//!   trace's own id), a span with the route template, method, status and duration, the id in the
//!   response's `x-request-id`, and `http.server.request.duration`.
//! - **OpenTelemetry**: the instruments always exist. The hub's own reader of them (`measure`)
//!   keeps each minute in its Postgres for Cloud Admin › Service › Health, with no outside
//!   collector; the export (`export`, diagnostic level 1) sends traces, metrics and logs over
//!   OTLP/HTTP to a collector when `otel.endpoint` (`OTEL_EXPORTER_OTLP_ENDPOINT`) is set or a
//!   `telemetry` provider is in use (Cloud Admin › Settings › Providers), paused by the ops flag
//!   `observe.service`. Traces are sampled (`otel.sample`, 10%), metrics never.
//! - **Each request's trace** (`traces`): its spans and log lines, kept as its level says, for
//!   Cloud Admin › Service › A request; **its errors** (`errors`), by code and domain; **the levels**
//!   (`levels`): level 2 for one account, level 3 for the whole hub, each with an end time.
//! - **The signals measured at their owners** (`model` names them): the MCP dispatcher's tool calls,
//!   its open sessions, machines linked, outside calls (`providers::vendor`), errors by code (the
//!   audit chain's refusals), the store's queries, pool and retries (`devagotchi_store::metrics`),
//!   the process and its runtime, and the build.
//!
//! # Owns
//!
//! Through its sub-domains, migration 0074's `observe_minutes`, `observe_hours` (`measure`),
//! `observe_errors` (`errors`), `observe_traces` (`traces`) and `observe_levels` (`levels`). In
//! memory: the instruments, each running request's trace, the open levels.
//!
//! # Serves
//!
//! [`service::begin`] and [`service::running`] to `serve`, the layers [`http::requests`] and
//! [`http::route`] to the router, the recording functions in `service` to the owners above, and
//! Cloud Admin › Service's typed API ([`http::ENDPOINTS`]): `observe_health_get`,
//! `observe_errors_get`, `observe_request_get`, `observe_levels_get`, `observe_advanced_set`,
//! `observe_debug_set`, each for staff by its permission (their release flag, `observe.screens`, was
//! retired on 2026-12-25: the operator sees the service's measurements from the first minute).
//!
//! # Settings
//!
//! `log` and `otel` in the config (`crate::engine::config::observe`), deploy-time; the telemetry provider
//! connected in Cloud Admin.
//!
//! # Depends on
//!
//! `devagotchi_diagnostics` (the lines), `devagotchi_store::metrics`, `crate::ops::providers` (the
//! connected telemetry provider), `crate::engine::config`. OpenTelemetry's SDK and OTLP exporter, on the
//! hub's own HTTP client (`reqwest`, which `deny.toml` allows the hub alone).

pub mod errors;
pub mod export;
pub mod gauges;
pub mod http;
pub mod levels;
pub mod measure;
pub mod model;
pub mod service;
pub mod traces;

#[cfg(test)]
mod tests;
