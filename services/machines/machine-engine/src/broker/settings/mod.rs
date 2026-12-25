//! `get_config` and `set_config_value`: the broker's settings, read whole, and its limits and
//! default shell changed while it runs. A changed setting is saved to the broker.json the broker
//! was started from, so a restart keeps it, and applies at once; one that cannot be saved is
//! refused and changes nothing, so what runs is what the file says. The workspace, the exec
//! policy and the grants decide what an agent may do, so only the machine's operator changes
//! them, in broker.json; this refuses them with that reason.
//!
//! `broker_capabilities` reads the same policy for any caller, without the paths and grants
//! `get_config` shows: what this broker is, and the requests it answers under its policy.

use super::{Broker, ExecPolicy, path_string};
use crate::execution::platform::shells;
use crate::trace;
use devagotchi_contracts::*;
use std::path::Path;

/// What a `granted` broker refuses whatever it is asked: settings changes (`set_config`), and
/// the machine's processes and the web (`account_only` in `system.rs`). Its capabilities
/// leave them out.
const GRANTED_REFUSES: [&str; 4] = ["config_set", "process_list", "process_kill", "url_read"];
/// The document jobs, which a broker whose operator switched them off (`documents.enabled`)
/// refuses, so its capabilities leave them out.
const DOCUMENT_REQUESTS: [&str; 9] = [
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

/// broker.json's limits when it leaves them out.
pub(super) fn default_output_limit() -> usize {
    262_144
}
pub(super) fn default_max_operations() -> usize {
    64
}
pub(super) fn default_max_concurrent() -> usize {
    4
}

/// broker.json's `documents` object when it leaves a key out (`config.rs`); the bounds are the
/// contracts' (G3).
pub(super) fn default_documents_enabled() -> bool {
    true
}
pub(super) fn default_documents_deadline_ms() -> u64 {
    default_render_deadline_ms()
}
pub(super) fn default_documents_memory_mib() -> u64 {
    default_render_memory_mib()
}
pub(super) fn default_documents_system_fonts() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limits {
    pub(crate) output_limit_bytes: usize,
    pub(crate) max_operations: usize,
    pub(crate) max_concurrent: usize,
    /// The shell a `command` with no `shell` runs in, by its name in `shells`; `None` for this
    /// OS's default.
    pub(crate) default_shell: Option<&'static str>,
}

impl Limits {
    /// The live limits broker.json starts with, once every bound it sets is in range (the
    /// `documents` object's too, though only a restart changes those) and its default shell is
    /// one of this OS's. A shell removed since is refused when a command would use it.
    pub(crate) fn from_config(config: &super::BrokerConfig) -> BridgeResult<Self> {
        config
            .documents
            .checked()
            .map_err(|message| BridgeError::new("invalid_config", message))?;
        let default_shell = match config.default_shell.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(name) => Some(shells::known(name).ok_or_else(|| {
                BridgeError::new(
                    "invalid_config",
                    format!(
                        "default_shell must be one of {} (it is {name:?})",
                        shells::names().join(", ")
                    ),
                )
            })?),
        };
        Self {
            output_limit_bytes: config.output_limit_bytes,
            max_operations: config.max_operations,
            max_concurrent: config.max_concurrent,
            default_shell,
        }
        .checked()
        .map_err(|message| BridgeError::new("invalid_config", message))
    }

    /// These limits, or what is wrong with them.
    fn checked(self) -> Result<Self, String> {
        if !OUTPUT_LIMIT_BYTES_RANGE.contains(&self.output_limit_bytes) {
            return Err(format!(
                "output_limit_bytes must be {}..={} (it is {})",
                OUTPUT_LIMIT_BYTES_RANGE.start(),
                OUTPUT_LIMIT_BYTES_RANGE.end(),
                self.output_limit_bytes
            ));
        }
        if !MAX_OPERATIONS_RANGE.contains(&self.max_operations) {
            return Err(format!(
                "max_operations must be {}..={} (it is {})",
                MAX_OPERATIONS_RANGE.start(),
                MAX_OPERATIONS_RANGE.end(),
                self.max_operations
            ));
        }
        if !MAX_CONCURRENT_RANGE.contains(&self.max_concurrent) {
            return Err(format!(
                "max_concurrent must be {}..={} (it is {})",
                MAX_CONCURRENT_RANGE.start(),
                MAX_CONCURRENT_RANGE.end(),
                self.max_concurrent
            ));
        }
        if self.max_concurrent > self.max_operations {
            return Err(format!(
                "max_concurrent ({}) must be no greater than max_operations ({})",
                self.max_concurrent, self.max_operations
            ));
        }
        Ok(self)
    }

    /// These limits with `key` set to `value`.
    fn with(self, key: &str, value: Setting) -> Result<Self, String> {
        let mut next = self;
        let number = match value {
            Setting::Shell(shell) => {
                next.default_shell = shell;
                return Ok(next);
            }
            Setting::Number(value) => {
                usize::try_from(value).map_err(|_| format!("{value} is too large"))?
            }
        };
        match key {
            "output_limit_bytes" => next.output_limit_bytes = number,
            "max_operations" => next.max_operations = number,
            "max_concurrent" => next.max_concurrent = number,
            _ => unreachable!("only a changeable key reaches here"),
        }
        next.checked()
    }

    /// `key` as broker.json keeps it; `None` leaves it out (the OS's default shell).
    fn saved(self, key: &str) -> Option<serde_json::Value> {
        match key {
            "output_limit_bytes" => Some(self.output_limit_bytes.into()),
            "max_operations" => Some(self.max_operations.into()),
            "max_concurrent" => Some(self.max_concurrent.into()),
            _ => self.default_shell.map(Into::into),
        }
    }

    /// `key` as a change reports it.
    fn shown(self, key: &str) -> String {
        match (key, self.default_shell) {
            ("default_shell", Some(shell)) => shell.to_owned(),
            ("default_shell", None) => {
                format!("{} (this OS's default)", shells::default_here(None))
            }
            _ => self
                .saved(key)
                .map(|value| value.to_string())
                .unwrap_or_default(),
        }
    }
}

/// A `set_config_value` value, checked against its key: a whole number for a limit, an
/// installed shell (or the OS's default) for `default_shell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setting {
    Number(u64),
    Shell(Option<&'static str>),
}

impl Setting {
    /// `value` as `key` takes it, or `invalid_request` (`shell_unavailable` for a shell this
    /// machine does not have). Files are looked at here, before the registry lock.
    fn of(key: &str, value: &SettingValue) -> BridgeResult<Self> {
        match (key, value) {
            ("default_shell", SettingValue::Text(name)) if name.trim().is_empty() => {
                Ok(Self::Shell(None))
            }
            ("default_shell", SettingValue::Text(name)) => {
                shells::installed_here(name).map(|shell| Self::Shell(Some(shell)))
            }
            ("default_shell", SettingValue::Number(number)) => Err(BridgeError::new(
                "invalid_request",
                format!(
                    "default_shell takes a shell's name ({}), or \"\" for this OS's default; not the number {number}",
                    shells::names().join(", ")
                ),
            )),
            (_, SettingValue::Number(number)) => Ok(Self::Number(*number)),
            (_, SettingValue::Text(text)) => Err(BridgeError::new(
                "invalid_request",
                format!("{key} takes a whole number, not the text {text:?}"),
            )),
        }
    }
}

impl Broker {
    /// What this broker is and what it answers, from its policy alone: no work admitted, no
    /// journal, roster or change touched. A faulted or closing broker says so instead.
    pub(super) fn capabilities(&self) -> BridgeResult<BrokerCapabilities> {
        {
            let state = self.shared.lock();
            if let Some(error) = &state.persistence_fault {
                return Err(error.clone());
            }
            if state.closing {
                return Err(BridgeError::new(
                    "shutting_down",
                    "The broker is shutting down and admits no work",
                ));
            }
        }
        let account = self.shared.config.exec_policy == ExecPolicy::Account;
        Ok(BrokerCapabilities {
            api_version: API_VERSION,
            version: env!("CARGO_PKG_VERSION").into(),
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            exec_policy: if account { "account" } else { "granted" }.into(),
            shell_commands: account,
            workspace_scope: if account { "account" } else { "workspace" }.into(),
            supported_requests: REQUEST_METHODS
                .iter()
                .filter(|method| account || !GRANTED_REFUSES.contains(method))
                .filter(|method| {
                    self.shared.config.documents.enabled || !DOCUMENT_REQUESTS.contains(method)
                })
                .map(|method| method.to_string())
                .collect(),
        })
    }

    pub(super) fn config_view(&self, changed: Option<String>) -> BridgeResult<ConfigView> {
        let shared = &self.shared;
        let (limits, held, running) = {
            let state = shared.lock();
            (state.limits, state.operations.len(), state.active_count)
        };
        let mut grants = shared
            .executables
            .iter()
            .map(|path| path_string(path))
            .collect::<BridgeResult<Vec<_>>>()?;
        grants.sort();
        Ok(ConfigView {
            config_file: shared
                .config_file
                .as_deref()
                .map(|path| path.display().to_string()),
            workspace: path_string(&shared.workspace)?,
            exec_policy: match shared.config.exec_policy {
                ExecPolicy::Account => "account",
                ExecPolicy::Granted => "granted",
            }
            .into(),
            allowed_executables: grants,
            output_limit_bytes: limits.output_limit_bytes as u64,
            max_operations: limits.max_operations as u64,
            max_concurrent: limits.max_concurrent as u64,
            shells: shells::here().into_iter().map(str::to_owned).collect(),
            default_shell: shells::default_here(limits.default_shell).to_owned(),
            changeable: CHANGEABLE_SETTINGS
                .iter()
                .map(|key| key.to_string())
                .collect(),
            operations_held: held as u64,
            operations_running: running as u64,
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            account: account_name(),
            home: std::env::home_dir().map(|home| home.display().to_string()),
            version: env!("CARGO_PKG_VERSION").into(),
            changed,
        })
    }

    pub(super) fn set_config(&self, input: ConfigSetInput) -> BridgeResult<ConfigView> {
        // Desktop Commander's names too (`allowedDirectories`); every key has one answer, from
        // the contracts' table (`SETTING_KEYS`), whose `next` the tools add to a refusal.
        let name = setting_name(&input.key);
        let key = name.as_str();
        let refused = |code: &str, reason: String| {
            BridgeError::new(
                code,
                format!(
                    "{reason}; set_config_value changes {}",
                    CHANGEABLE_SETTINGS.join(", ")
                ),
            )
        };
        let owner = match setting_owner(key) {
            None => {
                return Err(refused(
                    "setting_not_changeable",
                    format!("{key} is not a broker setting"),
                ));
            }
            Some(SettingOwner::Operator(_)) => {
                return Err(refused(
                    "setting_not_changeable",
                    format!(
                        "{key} decides what an agent may do here, so only the machine's operator changes it, in broker.json (then restart the broker)"
                    ),
                ));
            }
            Some(SettingOwner::Absent(_)) => {
                return Err(refused(
                    "setting_not_supported",
                    format!("{key} is not a setting on this broker"),
                ));
            }
            Some(owner @ (SettingOwner::Agent | SettingOwner::AlwaysOff)) => owner,
        };
        if self.shared.config.exec_policy == ExecPolicy::Granted {
            return Err(BridgeError::new(
                "setting_not_changeable",
                "This broker runs only granted programs, so its operator keeps every setting; ask them to change broker.json",
            ));
        }
        let value = Setting::of(key, &input.value)?;
        if owner == SettingOwner::AlwaysOff {
            if value != Setting::Number(0) {
                return Err(BridgeError::new(
                    "setting_not_supported",
                    format!(
                        "{key} cannot be turned on: this broker sends no telemetry, and makes no request on its own"
                    ),
                ));
            }
            return self.config_view(Some(format!(
                "{key} is 0: this broker sends no telemetry, so nothing changed"
            )));
        }
        // Under the registry lock, so two changes are saved and applied in one order. Saved
        // first and applied only once saved: the live settings never differ from broker.json.
        let (before, after, saved, shrunk) = {
            let mut state = self.shared.lock();
            let before = state.limits;
            let after = before
                .with(key, value)
                .map_err(|message| BridgeError::new("invalid_request", message))?;
            let saved = match &self.shared.config_file {
                Some(file) => {
                    save(file, key, after.saved(key)).map_err(|error| {
                        BridgeError::new(
                            "config_not_saved",
                            format!(
                                "{key} stays {}: it could not be saved to {}: {error}",
                                before.shown(key),
                                file.display()
                            ),
                        )
                    })?;
                    format!("saved to {}", file.display())
                }
                None => "applies until the broker restarts (it was not started from a broker.json)"
                    .into(),
            };
            state.limits = after;
            // Fewer kept: retire finished jobs down to the new limit now, not one per start.
            // Their keys stay retired; a journal error is returned, not swallowed.
            let shrunk = state.shrink();
            (before, after, saved, shrunk)
        };
        let changed = format!(
            "{key} {} -> {}, {saved}",
            before.shown(key),
            after.shown(key)
        );
        trace::line("settings", &changed);
        // The setting changed (and perhaps some operations retired) either way.
        self.shared.changed();
        shrunk.map_err(|error| {
            BridgeError::new(
                &error.code,
                format!(
                    "{changed}; retiring finished operations down to it stopped: {}",
                    error.message
                ),
            )
        })?;
        self.config_view(Some(changed))
    }
}

/// `key` set to `value` (left out when `None`) in the broker.json at `file`, everything else
/// kept, replaced whole so a crash leaves the old file or the new one, never half of one.
fn save(file: &Path, key: &str, value: Option<serde_json::Value>) -> std::io::Result<()> {
    let text = std::fs::read(file)?;
    let mut config: serde_json::Map<String, serde_json::Value> =
        serde_json::from_slice(&text).map_err(std::io::Error::other)?;
    match value {
        Some(value) => config.insert(key.into(), value),
        None => config.remove(key),
    };
    let mut bytes = serde_json::to_vec_pretty(&config).map_err(std::io::Error::other)?;
    bytes.push(b'\n');
    let next = file.with_extension("json.saving");
    std::fs::write(&next, bytes)?;
    std::fs::set_permissions(&next, std::fs::metadata(file)?.permissions())?;
    std::fs::rename(&next, file)
}

/// The OS account this broker runs as, from the OS itself: a service often has no `USER`.
fn account_name() -> Option<String> {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};
    let me = Pid::from_u32(std::process::id());
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[me]),
        false,
        ProcessRefreshKind::nothing().with_user(UpdateKind::Always),
    );
    let id = system.process(me)?.user_id()?.clone();
    let users = Users::new_with_refreshed_list().ok()?;
    users
        .get_user_by_id(&id)
        .map(|user| user.name().to_string())
}

#[cfg(test)]
mod tests;
