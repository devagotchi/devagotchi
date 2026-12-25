//! Telemetry: the one report a day a hub sends the project, and the project's hub that takes
//! them (`.ai/ops/archive/telemetry-and-feedback.md`; Desktop Commander parity A11).
//!
//! What a report is, and what it may never hold, is `model`: counts, the build, operating
//! systems and processors, outcome codes, and an id random for that report alone. Never a
//! command, path, file content, name, email or address. The hub sends; the broker, the link and
//! the MCP adapter never do.
//!
//! # Owns
//!
//! In the hub's Postgres (migrations 0051 and 0070): `telemetry_hub` (when the hub first started,
//! and how far the audit chain is counted), `telemetry_install` (this install's random id, which
//! every record the hub emits carries), `telemetry_counts` (each day's counts, folded in once an
//! hour), `telemetry_reports` (each report made, exactly as sent, and what sending did) and, on
//! a receiving hub, `telemetry_received` with the install each came from (`store`). In memory: the calls served since the last
//! pass, by AI client and plugin (`service::Counters`, held on [`crate::ops::audit::Audit`]).
//!
//! # Serves
//!
//! - `/admin/telemetry` for the hub's owner: whether it is on and why, the report as it stands
//!   now, and every report made with what sending it did (`web`); a card on `/admin` links it.
//! - `POST /api/v1/telemetry/reports` on a hub that receives (`http`), its totals on
//!   `/admin/telemetry`, and the installs it hears from on Cloud Admin › Installation › Installs
//!   (`installs`, `GET /api/v1/ops/installs`).
//! - The hourly pass (`service`), started by `serve`.
//!
//! # Settings
//!
//! `telemetry.enabled`, `telemetry.endpoint` and `telemetry.receive`, at deploy only
//! (`crate::engine::config::telemetry`). A development build and a run under CI send nothing.
//!
//! # Depends on
//!
//! `crate::ops::audit` (the chain it counts, the counters), `crate::machines::devices` (each
//! machine's platform), `crate::clients::mcp::Hub::router` (the tool names a report may carry), `crate::engine::config`.

use std::time::Duration;

use crate::engine::config::HubConfig;

pub(crate) mod http;
pub mod installs;
pub mod model;
pub mod service;
mod store;
#[cfg(test)]
mod tests;
pub(crate) mod web;

pub use service::{Counters, PLUGIN_HEADER};

/// Why a hub sends a report, in the words every surface uses (start, `/admin`, docs), with the
/// product's name from the site.
pub fn why(product: &str) -> String {
    WHY.replace("{product}", product)
}

const WHY: &str = "Once a day this hub sends {product} a small report: counts of the tools called and how they ended, the AI apps and plugin versions that called them, how many machines and boards it has, the build and its channel, and the operating systems and processors of the hub and its machines. Never a command, path, file content, name, email or address. Each report carries this install's random id, made when it first started and tied to nothing else, so installs can be counted; never who runs it. Its owner can replace that id with a new one at any time on /admin/telemetry. It is how the free edition is paid for: it shows us what to fix first, and the more hubs send, the better the free limits and features we can offer.";
/// How a deploy turns it off, in the words every surface uses.
pub const HOW_OFF: &str = "A deploy turns it off with DEVAGOTCHI_TELEMETRY=off (or \"telemetry\": {\"enabled\": false} in the hub's config file); docs/telemetry.md says how.";

/// Nothing is sent until a hub has run this long: its owner reads the first report first.
pub const FIRST_SEND_AFTER: u64 = 24 * 3600;
/// A report not sent within this many days of its day is marked too old and never sent.
pub const WINDOW_DAYS: u64 = 7;
/// How often the pass runs.
pub const PASS_EVERY: Duration = Duration::from_secs(3600);
/// How long one send may take.
pub const SEND_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a made report is kept to be shown, sent or not.
pub const KEEP_REPORTS_DAYS: u64 = 90;
/// Seconds in a day.
pub const DAY: u64 = 86_400;

/// Whether this hub sends, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    On,
    /// The deploy turned it off.
    Off,
    /// A development build or a run under CI: nothing is sent.
    Exempt(&'static str),
}

impl Status {
    /// In words, for the start line and `/admin`.
    pub fn words(self) -> String {
        match self {
            Status::On => "on".into(),
            Status::Off => "off (turned off by this hub's deploy)".into(),
            Status::Exempt(why) => format!("not sending ({why})"),
        }
    }
}

/// Where this hub sends its report: its deploy's `telemetry.endpoint`, else the site's
/// `links.telemetry`; `None` when neither names an address a report may go to.
pub fn endpoint(config: &HubConfig) -> Option<String> {
    let endpoint = match &config.telemetry.endpoint {
        Some(endpoint) => endpoint.trim().to_string(),
        None => config.site().link("telemetry")?.trim().to_string(),
    };
    crate::engine::config::telemetry::endpoint_allowed(&endpoint).then_some(endpoint)
}

/// This hub's status: what its config says, its build, whether it runs under CI, and whether
/// it has an address to send to.
pub fn status(config: &HubConfig) -> Status {
    match status_of(
        config.telemetry.enabled,
        crate::ops::diagnostics::BUILD,
        config.telemetry.ci,
    ) {
        Status::On if endpoint(config).is_none() => Status::Exempt("no address to send to"),
        status => status,
    }
}

pub fn status_of(enabled: bool, build: &str, ci: bool) -> Status {
    if !enabled {
        Status::Off
    } else if build == "dev" {
        Status::Exempt("a development build")
    } else if ci {
        Status::Exempt("running under CI")
    } else {
        Status::On
    }
}

/// The UTC day `secs` falls in, as `YYYY-MM-DD`.
pub fn day_of(secs: u64) -> String {
    crate::ui::web::utc(secs).chars().take(10).collect()
}

/// The line `serve` prints at start, so the log says it as plainly as the page.
pub fn start_line(config: &HubConfig) -> String {
    format!(
        "devagotchi hub: telemetry is {}: one report a day to {}, never what anyone typed, read or ran; see /admin/telemetry. {HOW_OFF}",
        status(config).words(),
        endpoint(config).unwrap_or_else(|| "nowhere".into()),
    )
}
