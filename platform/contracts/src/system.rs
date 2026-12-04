//! The machine itself, beside its files and jobs: the broker's settings (`get_config`,
//! `set_config_value`) and the machine's processes (`list_processes`, `kill_process`).
//!
//! Settings that bound an agent (the workspace, the exec policy and the executable grants)
//! are the machine operator's and change only in broker.json; an agent reads them and may
//! change only the limits and the default shell in [`CHANGEABLE_SETTINGS`]. Processes are the
//! account's, so only a broker that runs what its account can (exec policy `account`) lists or
//! stops them.
//!
//! `broker_capabilities` asks a live broker what it is and what it serves, without paths,
//! grants, environment or secrets: a link that is connected is not yet a broker that answers.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The settings `set_config_value` changes, live and in broker.json.
pub const CHANGEABLE_SETTINGS: [&str; 4] = [
    "output_limit_bytes",
    "max_operations",
    "max_concurrent",
    "default_shell",
];
/// Most processes one `list_processes` returns.
pub const MAX_PROCESS_RESULTS: u32 = 1000;
/// What `output_limit_bytes` may be set to: bytes of output kept per operation.
pub const OUTPUT_LIMIT_BYTES_RANGE: std::ops::RangeInclusive<usize> = 1024..=16 * 1024 * 1024;
/// What `max_operations` may be set to: operations the broker keeps, running or finished.
pub const MAX_OPERATIONS_RANGE: std::ops::RangeInclusive<usize> = 1..=4096;
/// What `max_concurrent` may be set to: operations running at once.
pub const MAX_CONCURRENT_RANGE: std::ops::RangeInclusive<usize> = 1..=64;

/// Every request method this build's broker serves, in `RequestBody`'s order: what
/// `broker_capabilities` starts from before a broker's policy removes what it always refuses.
pub const REQUEST_METHODS: [&str; 37] = [
    "operation_start",
    "operation_get",
    "operation_read",
    "operation_cancel",
    "operation_list",
    "operation_wait",
    "operations_changed",
    "file_read",
    "file_list",
    "file_write",
    "file_edit",
    "file_info",
    "file_mkdir",
    "file_move",
    "file_delete",
    "file_search",
    "config_get",
    "config_set",
    "process_list",
    "process_kill",
    "url_read",
    "operation_input",
    "operation_resize",
    "broker_capabilities",
    "search_start",
    "search_read",
    "search_stop",
    "search_list",
    "pdf_read",
    "pdf_write",
    "pdf_edit",
    "xlsx_read",
    "xlsx_write",
    "xlsx_edit",
    "docx_read",
    "docx_write",
    "docx_edit",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigGetInput {}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapabilitiesInput {}

/// What a live broker is and what it serves, read from its policy alone. Never a local path,
/// a grant, an environment value or a credential, and no permission to run anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrokerCapabilities {
    /// The wire API version the broker speaks.
    pub api_version: u32,
    /// The broker's build.
    pub version: String,
    /// `linux`, `macos` or `windows`, and the CPU architecture.
    pub os: String,
    pub arch: String,
    /// `account`: anything this OS account can run. `granted`: only the operator's grants.
    pub exec_policy: String,
    /// Whether a `command` line runs on the machine's shell (an `account` broker only).
    pub shell_commands: bool,
    /// `account`: files and jobs anywhere the account reaches. `workspace`: only inside the
    /// broker's workspace.
    pub workspace_scope: String,
    /// The request methods this broker answers under its policy; one it always refuses (a
    /// `granted` broker's processes, settings changes and web reads) is left out. Listed is
    /// not granted: the broker still checks each request.
    pub supported_requests: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigSetInput {
    /// `output_limit_bytes`, `max_operations`, `max_concurrent` or `default_shell`;
    /// `telemetry_enabled` takes only 0. Any other key is refused with where it is set or what to
    /// do instead. camelCase is read as snake_case.
    pub key: String,
    /// The new value: a whole number for a limit; for default_shell a name from get_config's
    /// `shells`, or "" for the OS's default.
    pub value: SettingValue,
}

/// A setting's new value: a whole number for a limit, a name for `default_shell`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum SettingValue {
    Number(u64),
    Text(String),
}

/// Who changes a key `set_config_value` is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingOwner {
    /// One of [`CHANGEABLE_SETTINGS`]: changed live and saved to broker.json.
    Agent,
    /// Telemetry: the broker sends nothing on its own, so off (0) is already true and on is
    /// refused.
    AlwaysOff,
    /// The machine's operator: the text says where it is set.
    Operator(&'static str),
    /// Not a setting on this broker: the text says what to do instead.
    Absent(&'static str),
}

const WORKSPACE_IS_THE_OPERATORS: &str = "The machine's operator sets `workspace` in broker.json (the file get_config names as config_file), with `exec_policy` `granted` to keep files and jobs inside it, then restarts the broker. Desktop Commander's allowed directories map to this workspace.";
const POLICY_IS_THE_OPERATORS: &str = "The machine's operator sets `exec_policy` and `allowed_executables` in broker.json (the file get_config names as config_file), then restarts the broker: `granted` runs only the programs listed. There is no list of blocked commands: a broker runs what its policy grants, never less by a deny list.";
const DOCUMENTS_ARE_THE_OPERATORS: &str = "The machine's operator sets the `documents` object (enabled, deadline_ms, memory_mib, fonts_dirs, system_fonts) in broker.json (the file get_config names as config_file), then restarts the broker: it bounds the child every document job runs in.";

/// Every key `set_config_value` knows, by its snake_case name: Devagotchi's own, and Desktop
/// Commander's names for its settings, each mapped to what holds here. A key not listed is
/// not a setting.
pub const SETTING_KEYS: [(&str, SettingOwner); 13] = [
    ("output_limit_bytes", SettingOwner::Agent),
    ("max_operations", SettingOwner::Agent),
    ("max_concurrent", SettingOwner::Agent),
    ("default_shell", SettingOwner::Agent),
    ("telemetry_enabled", SettingOwner::AlwaysOff),
    (
        "workspace",
        SettingOwner::Operator(WORKSPACE_IS_THE_OPERATORS),
    ),
    (
        "allowed_directories",
        SettingOwner::Operator(WORKSPACE_IS_THE_OPERATORS),
    ),
    (
        "exec_policy",
        SettingOwner::Operator(POLICY_IS_THE_OPERATORS),
    ),
    (
        "allowed_executables",
        SettingOwner::Operator(POLICY_IS_THE_OPERATORS),
    ),
    (
        "blocked_commands",
        SettingOwner::Operator(POLICY_IS_THE_OPERATORS),
    ),
    (
        "documents",
        SettingOwner::Operator(DOCUMENTS_ARE_THE_OPERATORS),
    ),
    (
        "file_read_line_limit",
        SettingOwner::Absent(
            "read_file takes `line_count` (1..=5000, default 1000) on each call, within 24 KiB of text; pass a smaller line_count instead.",
        ),
    ),
    (
        "file_write_line_limit",
        SettingOwner::Absent(
            "write_file takes at most 32 KiB per call, whatever the lines; write in parts with mode `append`, or use edit_file for a change.",
        ),
    ),
];

/// `key` as `set_config_value` reads it: camelCase (Desktop Commander's `allowedDirectories`)
/// becomes snake_case, so either spelling finds its entry in [`SETTING_KEYS`].
pub fn setting_name(key: &str) -> String {
    let mut name = String::with_capacity(key.len() + 4);
    for c in key.trim().chars() {
        if c.is_ascii_uppercase() {
            if !name.is_empty() && !name.ends_with('_') {
                name.push('_');
            }
            name.push(c.to_ascii_lowercase());
        } else {
            name.push(c);
        }
    }
    name
}

/// Who changes `key` (either spelling), or `None` for a key that is no setting.
pub fn setting_owner(key: &str) -> Option<SettingOwner> {
    let name = setting_name(key);
    SETTING_KEYS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, owner)| *owner)
}

/// A `set_config_value` refusal: the broker's code and message, and what to do next for a key
/// this broker leaves to its operator or does not have.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigRefusal {
    pub code: String,
    pub message: String,
    /// Where the setting is changed instead, or what to do instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

impl ConfigRefusal {
    /// `error`, refusing `key`, with its next step from [`SETTING_KEYS`]: the one place both
    /// tool surfaces take it from, since the broker's wire refusal carries only code and message.
    pub fn of(error: crate::BridgeError, key: &str) -> Self {
        let next = match (error.code.as_str(), setting_owner(key)) {
            (
                "setting_not_changeable" | "setting_not_supported",
                Some(SettingOwner::Operator(next)),
            )
            | (
                "setting_not_changeable" | "setting_not_supported",
                Some(SettingOwner::Absent(next)),
            ) => Some(next.to_owned()),
            ("setting_not_changeable", None) => Some(format!(
                "set_config_value changes {}; get_config shows every setting.",
                CHANGEABLE_SETTINGS.join(", ")
            )),
            _ => None,
        };
        Self {
            code: error.code,
            message: error.message,
            next,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigView {
    /// The broker.json this broker was started from, when it was started from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_file: Option<String>,
    /// Where a relative path and a job without `cwd` start (canonical).
    pub workspace: String,
    /// `account`: anything this OS account can run. `granted`: only `allowed_executables`.
    pub exec_policy: String,
    /// The programs a `granted` broker runs (canonical paths).
    pub allowed_executables: Vec<String>,
    /// Output kept per job, in bytes.
    pub output_limit_bytes: u64,
    /// Jobs kept, running and finished; the oldest finished one is retired past this.
    pub max_operations: u64,
    /// Jobs running at once.
    pub max_concurrent: u64,
    /// The shells a `command` can run in on this machine, by the name `shell` takes, in the
    /// broker's order. Empty from a broker older than shell choice.
    #[serde(default)]
    pub shells: Vec<String>,
    /// The shell a `command` with no `shell` runs in now: `default_shell` when it is set, else
    /// this OS's default (on Windows that is powershell, with a .sh script or bash line in Git
    /// Bash). Empty from a broker older than shell choice.
    #[serde(default)]
    pub default_shell: String,
    /// The settings `set_config_value` changes.
    pub changeable: Vec<String>,
    /// Jobs held now, and how many of them are running.
    pub operations_held: u64,
    pub operations_running: u64,
    /// `linux`, `macos` or `windows`, and the CPU architecture.
    pub os: String,
    pub arch: String,
    /// The OS account the broker runs as, and its home directory (what `~` means).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<String>,
    /// The broker's build.
    pub version: String,
    /// What the last change did, for `set_config_value`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessListInput {
    /// Only processes whose name or command line contains this (case ignored).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Most processes to return, 1..=1000 (default 200), busiest first.
    #[serde(default = "default_process_results")]
    pub max_results: u32,
}

/// Default for omitted process_results inputs on either tool surface.
pub const DEFAULT_PROCESS_RESULTS: u32 = 200;
pub fn default_process_results() -> u32 {
    DEFAULT_PROCESS_RESULTS
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessInfo {
    pub pid: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_pid: Option<u32>,
    pub name: String,
    /// The command line, cut when very long.
    pub command: String,
    /// Share of one CPU over a short sample (100 is one whole core).
    pub cpu_percent: f64,
    pub memory_bytes: u64,
    /// When it started, ms since the epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at_ms: Option<u64>,
    /// The OS account it runs as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// The Devagotchi job this process belongs to, when it is one of this broker's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// This broker, a process it runs under, or another Devagotchi process (its link, an
    /// adapter): stopping it would cut this connection, so kill_process refuses it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub broker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessPage {
    pub processes: Vec<ProcessInfo>,
    /// Processes that matched, before `max_results`.
    pub matched: u64,
    /// Processes on the machine.
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessKillInput {
    /// The process ID, from list_processes.
    pub pid: u32,
    /// Kill at once (SIGKILL) instead of asking it to stop (SIGTERM). On Windows a process is
    /// always ended at once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub force: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessKilled {
    pub pid: u32,
    pub name: String,
    /// `terminate` or `kill`.
    pub signal: String,
    /// Whether it was gone within a few seconds.
    pub exited: bool,
}

#[cfg(test)]
mod tests;
