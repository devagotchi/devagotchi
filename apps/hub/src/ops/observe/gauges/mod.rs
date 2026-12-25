//! Gauges: what the hub reports as a level at each collection rather than as it happens
//! (`.ai/ops/patterns/measurement.md`, the signals table): open MCP sessions, machines linked, the
//! build, the store's pool, and the process (memory, CPU time, open files, threads) and its
//! runtime's live tasks. Registered once an export is set up ([`service::watch`]).

pub mod service;
