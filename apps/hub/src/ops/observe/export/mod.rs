//! Export: the hub's traces, metrics and logs sent over OTLP to a collector, diagnostic level 1
//! (`.ai/ops/patterns/measurement.md`; platform-foundations D6, T1, F2).
//!
//! Where they go is set at start: `otel.endpoint` (`OTEL_EXPORTER_OTLP_ENDPOINT`) or the telemetry
//! provider in use (Cloud Admin › Settings › Providers); whether they go is the ops flag
//! `observe.service` (`crate::ops::observe::levels::model::SERVICE`), changed by `settings:manage`
//! and heard within the levels' refresh, so the operator pauses and resumes the export without a
//! restart. A target set after the hub started is sent to from its next start.
//!
//! # Owns
//!
//! Nothing stored. In memory: the export's target ([`service::target`]) and the switch.
//!
//! # Serves
//!
//! [`service::providers`], [`service::layers`] and [`service::from_provider`] to
//! `observe::service::start`; [`service::on`] and [`service::target`] to the levels.
//!
//! # Depends on
//!
//! OpenTelemetry's SDK and OTLP exporter on the hub's own HTTP client (`reqwest`, which
//! `deny.toml` allows the hub alone), `crate::ops::providers` (the connected telemetry provider).

pub mod service;
