//! What the hub measures, by name (OpenTelemetry's semantic conventions where they have one, the
//! product's own under `devagotchi.`), the bounded values its labels take, and where an export
//! goes.

use base64::Engine;
use devagotchi_providers::{Auth, Connect, Provider, fill};

use crate::engine::config::OtelConfig;

/// Each HTTP route's time (`http.route`, `http.request.method`, `http.response.status_code`).
pub const HTTP_SERVER: &str = "http.server.request.duration";
/// Each call to a vendor's API (`server.address`, `http.response.status_code`).
pub const HTTP_CLIENT: &str = "http.client.request.duration";
/// Each MCP tool call (`tool`, `outcome`, `surface`, and `via`: `hub` when the hub answered it
/// itself, `machine` when it went to a machine).
pub const MCP_TOOL: &str = "devagotchi.mcp.tool.duration";
/// The MCP sessions open now (`client`).
pub const MCP_SESSIONS: &str = "devagotchi.mcp.sessions";
/// Machines linked now (`state`).
pub const LINK_MACHINES: &str = "devagotchi.link.machines";
/// Refusals and failures by their code (`code`, `domain`).
pub const ERRORS: &str = "devagotchi.errors";
/// 1, with the build's `version`, `channel` and `edition`.
pub const BUILD_INFO: &str = "devagotchi.build.info";
/// The process: memory in use, CPU time, open files, threads, and the runtime's live tasks.
pub const PROCESS_MEMORY: &str = "process.memory.usage";
pub const PROCESS_CPU: &str = "process.cpu.time";
pub const PROCESS_FILES: &str = "process.unix.file_descriptor.count";
pub const PROCESS_THREADS: &str = "process.thread.count";
pub const RUNTIME_TASKS: &str = "devagotchi.runtime.tasks";
/// The store's (`devagotchi_store::metrics`): each query's time, the wait for a connection, the
/// pool's connections and the transactions run again.
pub const DB_QUERY: &str = "db.client.operation.duration";
pub const DB_WAIT: &str = "db.client.connection.wait_time";
pub const DB_POOL: &str = "db.client.connection.count";
pub const DB_RETRIES: &str = "devagotchi.store.retries";
/// The levels Health reads at their latest minute (the CPU's time beside them, a counter).
pub const LEVELS: [&str; 6] = [
    PROCESS_MEMORY,
    PROCESS_CPU,
    PROCESS_FILES,
    PROCESS_THREADS,
    RUNTIME_TASKS,
    DB_POOL,
];
/// Every metric Health reads.
pub const HEALTH: [&str; 12] = [
    HTTP_SERVER,
    HTTP_CLIENT,
    MCP_TOOL,
    DB_QUERY,
    DB_WAIT,
    DB_POOL,
    DB_RETRIES,
    PROCESS_MEMORY,
    PROCESS_CPU,
    PROCESS_FILES,
    PROCESS_THREADS,
    RUNTIME_TASKS,
];

/// Buckets of the duration histograms, in seconds: a millisecond to a minute, with the
/// objectives' thresholds (300 ms, 500 ms, 1 s) among them, so a share under one is counted, never
/// guessed.
pub const SECONDS: [f64; 15] = [
    0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.3, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0,
];

/// What a label value outside its vocabulary is counted as.
pub const OTHER: &str = "other";

/// A code (an outcome, a refusal) as a label: lowercase, digits, `_` and `.`, at most 48, else
/// [`OTHER`]; the same rule the daily report's outcomes follow, so the set stays the code's own.
pub fn code(value: &str) -> &str {
    if crate::ops::telemetry::model::plain_name(value) {
        value
    } else {
        OTHER
    }
}

/// The domain an audited action belongs to: its tool's prefix (`account.claim_code` is
/// `account`), or `mcp` for an MCP tool's plain name.
pub fn domain(tool: &str) -> &str {
    match tool.split_once('.') {
        Some((prefix, _)) => code(prefix),
        None => "mcp",
    }
}

/// Whether an audit outcome is a refusal or a failure: anything but `ok` and `running`.
pub fn is_error(outcome: &str) -> bool {
    !matches!(outcome, "ok" | "running")
}

/// Where the hub's traces, metrics and logs go, and what goes with each export.
#[derive(Clone, PartialEq)]
pub struct Export {
    /// The collector's base; `/v1/traces`, `/v1/metrics` and `/v1/logs` go after it.
    pub endpoint: String,
    /// The headers each export carries (a vendor's key among them): never printed.
    pub headers: Vec<(String, String)>,
    /// The share of traces kept.
    pub sample: f64,
    /// Where it was set, for the start line: `config` or the provider's name.
    pub from: String,
}

impl std::fmt::Debug for Export {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Export({} from {}, {} headers)",
            self.endpoint,
            self.from,
            self.headers.len()
        )
    }
}

impl Export {
    /// The config's (or the environment's) endpoint, if it sets one.
    pub fn from_config(otel: &OtelConfig) -> Option<Export> {
        let endpoint = otel
            .endpoint
            .as_deref()?
            .trim()
            .trim_end_matches('/')
            .to_string();
        Some(Export {
            endpoint,
            headers: otel.headers.clone(),
            sample: otel.sample,
            from: "config".into(),
        })
    }

    /// A connected telemetry provider's: its entry's endpoint and headers filled with its
    /// credentials. Refused for an entry that is not OTLP, or one whose auth OTLP cannot carry.
    pub fn from_provider(
        provider: &Provider,
        credentials: &std::collections::BTreeMap<String, String>,
        sample: f64,
    ) -> Result<Export, String> {
        let Connect::Otlp { endpoint, auth } = &provider.connect else {
            return Err(format!("{} is not reached over OTLP", provider.name));
        };
        let missing = |which: String| format!("the {} account has no {which}", provider.name);
        let mut headers = Vec::new();
        match auth {
            None => {}
            Some(Auth::Headers { headers: fields }) => {
                for field in fields {
                    headers.push((
                        field.name.to_ascii_lowercase(),
                        fill(&field.value, credentials).map_err(missing)?,
                    ));
                }
            }
            Some(Auth::Bearer { credential }) => headers.push((
                "authorization".into(),
                format!("Bearer {}", fill(credential, credentials).map_err(missing)?),
            )),
            Some(Auth::Basic { username, password }) => {
                let pair = format!(
                    "{}:{}",
                    fill(username, credentials).map_err(missing)?,
                    fill(password, credentials).map_err(missing)?
                );
                headers.push((
                    "authorization".into(),
                    format!(
                        "Basic {}",
                        base64::engine::general_purpose::STANDARD.encode(pair)
                    ),
                ));
            }
            Some(_) => {
                return Err(format!(
                    "{}'s credentials do not go with an OTLP export",
                    provider.name
                ));
            }
        }
        let endpoint = fill(endpoint, credentials).map_err(missing)?;
        if !endpoint.starts_with("https://") {
            return Err(format!("{}'s endpoint is not https://", provider.name));
        }
        Ok(Export {
            endpoint: endpoint.trim_end_matches('/').to_string(),
            headers,
            sample,
            from: provider.name.clone(),
        })
    }

    /// The address one signal (`traces`, `metrics`, `logs`) is sent to.
    pub fn url(&self, signal: &str) -> String {
        format!("{}/v1/{signal}", self.endpoint)
    }
}
