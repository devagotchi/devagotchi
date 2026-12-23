//! Diagnostics every Devagotchi process shares (`.ai/archive/hub-ops/dev-build-and-diagnostics.md`):
//!
//! - [`trace`]: the call a task serves (its request id, whether it is logged at debug level,
//!   and the hops it took), and the debug window dev stats opens.
//! - [`logs`]: each process's JSON-lines log, rotated daily and kept 7 days, and reading it back;
//!   every line scrubbed of secrets and email addresses.
//! - [`console`]: the same lines on standard error, plain on a terminal and JSON otherwise.
//! - [`redact`]: secrets taken out of anything that leaves the machine, counted per rule.
//! - [`bundle`]: the one zip `devagotchi diag export` and the UI's "Export diagnostics" make.
//!
//! No network here: it is linked by `devagotchi mcp` and the broker too.

pub mod bundle;
pub mod console;
pub mod logs;
pub mod redact;
pub mod trace;
