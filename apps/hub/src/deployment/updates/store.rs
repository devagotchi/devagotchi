//! The files of the updates domain ([the plan](../../../../../.ai/deployment/plans/operator-controlled-updates.md),
//! "The handshake"): where the control folder the hub shares with the host's updater is, the
//! updater's `status.json` read as far as it can be, the operator's `wish.json` read and written
//! whole (a temporary file in the same folder, renamed into place), and what the hub last alerted
//! about, kept in its own state directory so a restart does not alert again.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::model::{BackupRecord, ChangeNote, Deployed, UpdateEvent};

/// Names the control folder, set at deploy.
pub const UPDATES_ENV: &str = "DEVAGOTCHI_UPDATES_DIR";
/// Where the compose install mounts the control folder into the hub's container
/// (`deploy/compose/install.sh`): used when the environment names none, on Unix.
pub const DEFAULT_DIR: &str = "/var/lib/devagotchi-updates";

const STATUS: &str = "status.json";
const WISH: &str = "wish.json";
/// In the hub's state directory: the newest outcome and backup it alerted about.
const ALERTED: &str = "updates-alerted.json";

/// How many of each list the hub keeps from `status.json`, as the handshake bounds them.
const HISTORY: usize = 50;
const BACKUPS: usize = 20;
const NOTES: usize = 50;

/// Where the control folder is to be: [`UPDATES_ENV`] from `env` when it names one, else
/// [`DEFAULT_DIR`] on Unix. It is used only while it is a folder (`service::Updates`).
pub(crate) fn chosen(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env(UPDATES_ENV)
        .map(|dir| dir.trim().to_string())
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| cfg!(unix).then(|| PathBuf::from(DEFAULT_DIR)))
}

/// The nonces the updater has answered, by act.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Done {
    pub update_now: Option<String>,
    pub roll_back: Option<String>,
    pub backup_now: Option<String>,
}

/// What the updater reported in `status.json`, as far as it could be read: a field of the wrong
/// shape is left out, and so is an entry of a list, never the whole report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Status {
    pub checked_at: Option<i64>,
    pub track: Option<String>,
    pub channel: Option<String>,
    pub tag: Option<String>,
    pub paused: Option<bool>,
    pub running: Option<Deployed>,
    pub newest: Option<Deployed>,
    /// The version that ran before what runs, skipping bad ones: what a roll back deploys.
    pub previous: Option<Deployed>,
    pub last: Option<UpdateEvent>,
    pub done: Done,
    pub history: Vec<UpdateEvent>,
    pub backups: Vec<BackupRecord>,
    pub notes: Vec<ChangeNote>,
}

/// `status.json` in `dir`: `Ok(None)` before the updater's first run, `Err` with why when it is
/// not a JSON object.
pub(crate) fn read_status(dir: &Path) -> Result<Option<Status>, String> {
    let path = dir.join(STATUS);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("{} is not JSON: {error}", path.display()))?;
    if !value.is_object() {
        return Err(format!("{} is not a JSON object", path.display()));
    }
    Ok(Some(status_of(&value)))
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_string)
}

fn one<T: DeserializeOwned>(value: &Value, key: &str) -> Option<T> {
    let field = value.get(key).filter(|field| !field.is_null())?;
    serde_json::from_value(field.clone()).ok()
}

fn many<T: DeserializeOwned>(value: &Value, key: &str, most: usize) -> Vec<T> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .take(most)
                .collect()
        })
        .unwrap_or_default()
}

fn status_of(value: &Value) -> Status {
    let done = value.get("done").cloned().unwrap_or(Value::Null);
    Status {
        checked_at: value.get("checked_at").and_then(Value::as_i64),
        track: text(value, "track"),
        channel: text(value, "channel"),
        tag: text(value, "tag"),
        paused: value.get("paused").and_then(Value::as_bool),
        running: one(value, "running"),
        newest: one(value, "newest"),
        previous: one(value, "previous"),
        last: one(value, "last"),
        done: Done {
            update_now: text(&done, "update_now"),
            roll_back: text(&done, "roll_back"),
            backup_now: text(&done, "backup_now"),
        },
        history: many(value, "history", HISTORY),
        backups: many(value, "backups", BACKUPS),
        notes: many(value, "notes", NOTES),
    }
}

/// `wish.json`: the operator's choices, each act a nonce the updater answers once.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Wish {
    pub channel: String,
    pub tag: Option<String>,
    pub paused: bool,
    pub update_now: Option<String>,
    pub roll_back: Option<String>,
    pub backup_now: Option<String>,
    /// The account that wrote it.
    pub by: String,
    pub at: i64,
}

/// The wish in `dir`, when there is one that reads; one that does not is as if there were none.
pub(crate) fn read_wish(dir: &Path) -> Option<Wish> {
    let bytes = std::fs::read(dir.join(WISH)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// A file written whole beside where it goes, not yet in place: [`Staged::put`] renames it there;
/// dropped, it is removed.
pub(crate) struct Staged {
    temp: PathBuf,
    target: PathBuf,
}

impl Staged {
    /// Put it in place, replacing what was there in one step.
    pub(crate) fn put(self) -> Result<(), String> {
        std::fs::rename(&self.temp, &self.target)
            .map_err(|error| format!("{}: {error}", self.target.display()))
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        // After `put` it is gone already; a temporary file that stayed is removed.
        let _ = std::fs::remove_file(&self.temp);
    }
}

fn random_hex() -> Result<String, String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(hex::encode(bytes))
}

/// A new nonce: an act asked once.
pub(crate) fn nonce() -> Result<String, String> {
    random_hex()
}

/// `bytes` written to a new temporary file in `dir`, flushed to disk, to go to `name`.
fn stage(dir: &Path, name: &str, bytes: &[u8]) -> Result<Staged, String> {
    let temp = dir.join(format!(".{name}.{}.tmp", random_hex()?));
    let failed = |error: std::io::Error| format!("{}: {error}", temp.display());
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(failed)?;
    let staged = Staged {
        temp: temp.clone(),
        target: dir.join(name),
    };
    file.write_all(bytes).map_err(failed)?;
    file.sync_all().map_err(failed)?;
    Ok(staged)
}

/// `wish` written beside `wish.json` in `dir`, for [`Staged::put`].
pub(crate) fn stage_wish(dir: &Path, wish: &Wish) -> Result<Staged, String> {
    let mut bytes = serde_json::to_vec_pretty(wish).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    stage(dir, WISH, &bytes)
}

/// The newest outcome and the newest backup the hub alerted about, by their `at`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Alerted {
    pub outcome_at: i64,
    pub backup_at: i64,
}

/// What the hub alerted about, from its state directory; nothing before its first alert.
pub(crate) fn read_alerted(state_dir: &Path) -> Alerted {
    std::fs::read(state_dir.join(ALERTED))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Remember what the hub alerted about, in its state directory.
pub(crate) fn write_alerted(state_dir: &Path, alerted: &Alerted) -> Result<(), String> {
    let bytes = serde_json::to_vec(alerted).map_err(|error| error.to_string())?;
    stage(state_dir, ALERTED, &bytes)?.put()
}
