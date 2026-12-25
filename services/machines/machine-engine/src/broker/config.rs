//! broker.json: what the operator writes and the broker is opened with. Its limits and default
//! shell are checked, and changed live, in `settings.rs`; the rest (the workspace, the exec
//! policy, the grants and the `documents` object) change only in the file.

use super::settings;
use devagotchi_contracts::{
    MAX_RENDER_DEADLINE_MS, MAX_RENDER_MEMORY_MIB, MIN_RENDER_DEADLINE_MS, MIN_RENDER_MEMORY_MIB,
};
use serde::{Deserialize, Serialize};

/// What a broker will run. `granted` (the default): only the operator's
/// `allowed_executables`, with exact arguments, in the workspace. `account`: anything its
/// own OS account can run, including a `command` line for the machine's shell, in any
/// directory, with the account's environment; the account's permissions are the boundary.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecPolicy {
    #[default]
    Granted,
    Account,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrokerConfig {
    pub workspace: String,
    #[serde(default)]
    pub allowed_executables: Vec<String>,
    #[serde(default)]
    pub exec_policy: ExecPolicy,
    #[serde(default = "settings::default_output_limit")]
    pub output_limit_bytes: usize,
    #[serde(default = "settings::default_max_operations")]
    pub max_operations: usize,
    #[serde(default = "settings::default_max_concurrent")]
    pub max_concurrent: usize,
    /// The shell a `command` with no `shell` runs in, by its name (get_config's `shells`).
    /// Absent: this OS's default. `set_config_value` changes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_shell: Option<String>,
    /// PDF, Excel and Word jobs (`.ai/machines/patterns/documents.md`). Optional: a broker.json
    /// without it gets every default, so files written before documents keep loading.
    #[serde(default)]
    pub documents: DocumentSettings,
    /// Where the machine's root helper listens (root steps, C6). Absent: where the installer's
    /// `--root-helper` puts it; a machine without one takes no root steps. The operator's:
    /// `set_config_value` refuses it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_helper: Option<RootHelperSettings>,
}

/// broker.json's `root_helper` object: where the root helper listens, and who must serve it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootHelperSettings {
    /// The helper's socket (`/run/devagotchi-root-helper/helper.sock` from the installer).
    pub socket: String,
    /// The account that must own the socket and answer on it: root (0). Only tests set another.
    #[serde(default)]
    pub owner_uid: u32,
}

/// Most directories `documents.fonts_dirs` may list.
pub const MAX_FONTS_DIRS: usize = 16;

/// broker.json's `documents` object: the bounds of the render child every document job runs
/// in (pattern D3), and where its fonts come from. The operator's: `set_config_value`
/// refuses it (`SETTING_KEYS`), and a change takes effect when the broker restarts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentSettings {
    /// Whether this machine answers document jobs at all (default true); false switches
    /// them off without a rebuild.
    #[serde(default = "settings::default_documents_enabled")]
    pub enabled: bool,
    /// The longest a render may run, in milliseconds: the default for a request that names
    /// none, and the most one may ask for. `MIN_RENDER_DEADLINE_MS..=MAX_RENDER_DEADLINE_MS`,
    /// default `DEFAULT_RENDER_DEADLINE_MS` (devagotchi-contracts).
    #[serde(default = "settings::default_documents_deadline_ms")]
    pub deadline_ms: u64,
    /// The render child's memory cap, in MiB. `MIN_RENDER_MEMORY_MIB..=MAX_RENDER_MEMORY_MIB`,
    /// default `DEFAULT_RENDER_MEMORY_MIB`.
    #[serde(default = "settings::default_documents_memory_mib")]
    pub memory_mib: u64,
    /// Directories whose packs (`fonts.json` and the faces it lists) add faces to the one
    /// built into the binary, in order; they never replace it (at most [`MAX_FONTS_DIRS`];
    /// default none).
    #[serde(default)]
    pub fonts_dirs: Vec<String>,
    /// Whether the machine's own fonts may fill in what the pack lacks (default true).
    #[serde(default = "settings::default_documents_system_fonts")]
    pub system_fonts: bool,
}

impl Default for DocumentSettings {
    fn default() -> Self {
        Self {
            enabled: settings::default_documents_enabled(),
            deadline_ms: settings::default_documents_deadline_ms(),
            memory_mib: settings::default_documents_memory_mib(),
            fonts_dirs: Vec::new(),
            system_fonts: settings::default_documents_system_fonts(),
        }
    }
}

impl DocumentSettings {
    /// These settings, or what is wrong with them, named as broker.json names them.
    pub(crate) fn checked(&self) -> Result<(), String> {
        let deadlines = MIN_RENDER_DEADLINE_MS..=MAX_RENDER_DEADLINE_MS;
        if !deadlines.contains(&self.deadline_ms) {
            return Err(format!(
                "documents.deadline_ms must be {}..={} (it is {})",
                deadlines.start(),
                deadlines.end(),
                self.deadline_ms
            ));
        }
        let memory = MIN_RENDER_MEMORY_MIB..=MAX_RENDER_MEMORY_MIB;
        if !memory.contains(&self.memory_mib) {
            return Err(format!(
                "documents.memory_mib must be {}..={} (it is {})",
                memory.start(),
                memory.end(),
                self.memory_mib
            ));
        }
        if self.fonts_dirs.len() > MAX_FONTS_DIRS {
            return Err(format!(
                "documents.fonts_dirs lists at most {MAX_FONTS_DIRS} directories (it lists {})",
                self.fonts_dirs.len()
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use devagotchi_contracts::{DEFAULT_RENDER_DEADLINE_MS, DEFAULT_RENDER_MEMORY_MIB};

    /// A broker.json from before documents (the shape `devagotchi start` writes).
    const BEFORE_DOCUMENTS: &str = r#"{
        "workspace": "/home/someone/work",
        "allowed_executables": [],
        "exec_policy": "account",
        "output_limit_bytes": 262144,
        "max_operations": 64,
        "max_concurrent": 4
    }"#;

    #[test]
    fn a_broker_json_from_before_documents_still_loads_with_every_default() {
        let config: BrokerConfig = serde_json::from_str(BEFORE_DOCUMENTS).unwrap();
        assert_eq!(config.documents, DocumentSettings::default());
        assert!(config.documents.enabled);
        assert_eq!(config.documents.deadline_ms, DEFAULT_RENDER_DEADLINE_MS);
        assert_eq!(config.documents.memory_mib, DEFAULT_RENDER_MEMORY_MIB);
        assert!(config.documents.fonts_dirs.is_empty());
        assert!(config.documents.system_fonts);
        assert_eq!(config.documents.checked(), Ok(()));
        let minimal: BrokerConfig = serde_json::from_str(r#"{"workspace": "/w"}"#).unwrap();
        assert_eq!(minimal.documents, DocumentSettings::default());
    }

    #[test]
    fn a_partial_documents_object_keeps_the_defaults_it_leaves_out() {
        let mut value: serde_json::Value = serde_json::from_str(BEFORE_DOCUMENTS).unwrap();
        value["documents"] = serde_json::json!({"memory_mib": 2048, "fonts_dirs": ["/fonts"]});
        let config: BrokerConfig = serde_json::from_value(value).unwrap();
        assert_eq!(config.documents.memory_mib, 2048);
        assert_eq!(config.documents.fonts_dirs, ["/fonts"]);
        assert_eq!(config.documents.deadline_ms, DEFAULT_RENDER_DEADLINE_MS);
        assert!(config.documents.enabled);
    }

    #[test]
    fn an_unknown_documents_key_is_refused() {
        let mut value: serde_json::Value = serde_json::from_str(BEFORE_DOCUMENTS).unwrap();
        value["documents"] = serde_json::json!({"deadline_seconds": 120});
        let error = serde_json::from_value::<BrokerConfig>(value).unwrap_err();
        assert!(error.to_string().contains("deadline_seconds"), "{error}");
    }

    #[test]
    fn documents_settings_outside_their_ranges_are_refused_by_name() {
        let with = |edit: fn(&mut DocumentSettings)| {
            let mut settings = DocumentSettings::default();
            edit(&mut settings);
            settings.checked()
        };
        assert!(
            with(|s| s.deadline_ms = MAX_RENDER_DEADLINE_MS + 1)
                .unwrap_err()
                .contains("documents.deadline_ms")
        );
        assert!(
            with(|s| s.deadline_ms = MIN_RENDER_DEADLINE_MS - 1)
                .unwrap_err()
                .contains("documents.deadline_ms")
        );
        assert!(
            with(|s| s.memory_mib = MIN_RENDER_MEMORY_MIB - 1)
                .unwrap_err()
                .contains("documents.memory_mib")
        );
        assert!(
            with(|s| s.fonts_dirs = vec![String::new(); MAX_FONTS_DIRS + 1])
                .unwrap_err()
                .contains("documents.fonts_dirs")
        );
        assert_eq!(with(|s| s.memory_mib = MAX_RENDER_MEMORY_MIB), Ok(()));
    }
}
