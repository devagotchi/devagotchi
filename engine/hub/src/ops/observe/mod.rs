//! Observe: what the hub says about itself while it runs, in one setup
//! (`.ai/patterns/measurement.md`; platform-foundations D6, T1 and F4).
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
//! - **OpenTelemetry** (`service`): traces, metrics and logs over OTLP/HTTP to a collector, off
//!   unless `otel.endpoint` (`OTEL_EXPORTER_OTLP_ENDPOINT`) is set or a `telemetry` provider is in
//!   use (Cloud Admin › Settings › Providers). Traces are sampled (`otel.sample`, 10%), metrics never.
//! - **The signals measured at their owners** (`model` names them): the MCP dispatcher's tool calls,
//!   its open sessions, machines linked, outside calls (`providers::vendor`), errors by code (the
//!   audit chain's refusals), the store's queries, pool and retries (`devagotchi_store::metrics`),
//!   the process and its runtime, and the build.
//!
//! # Owns
//!
//! No tables. In memory: the instruments, once an export is set up.
//!
//! # Serves
//!
//! [`service::start`] to `serve`, the layers [`http::requests`] and [`http::route`] to the router,
//! and the recording functions in `service` to the owners above.
//!
//! # Settings
//!
//! `log` and `otel` in the config (`crate::config::observe`), deploy-time; the telemetry provider
//! connected in Cloud Admin.
//!
//! # Depends on
//!
//! `devagotchi_diagnostics` (the lines), `devagotchi_store::metrics`, `crate::providers` (the
//! connected telemetry provider), `crate::config`. OpenTelemetry's SDK and OTLP exporter, on the
//! hub's own HTTP client (`reqwest`, which `deny.toml` allows the hub alone).

pub mod gauges;
pub(crate) mod http;
pub mod model;
pub mod service;

#[cfg(test)]
mod tests;
