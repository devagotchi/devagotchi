//! The hub's updates as Cloud Admin › Settings › Updates shows and steers them: what the host's
//! updater reported (`status.json`) and what the operator asked of it (`wish.json`), in the
//! shared control folder ([the plan](../../../../../.ai/deployment/plans/operator-controlled-updates.md),
//! "The handshake"). Times are Unix seconds.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `updates_get`: everything the Updates screen shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UpdatesAnswer {
    /// Whether this hub shares a control folder with an updater. False: its updates are managed
    /// elsewhere (another installer, a platform), and the screen says so instead of offering
    /// controls.
    pub available: bool,
    /// The channel it follows: `release` (stable releases only), `main` (every push) or `tag`
    /// (one pinned version); the operator's wish when there is one, else what the updater follows.
    pub channel: String,
    /// The pinned version, with `channel: tag`.
    pub tag: Option<String>,
    /// Updates are held: the updater keeps what runs.
    pub paused: bool,
    /// The image and tag the updater follows (`ghcr.io/…:main`).
    pub track: Option<String>,
    /// When the updater last ran.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub checked_at: Option<i64>,
    /// The updater has not run for more than 15 minutes.
    pub updater_stale: bool,
    pub running: Option<Deployed>,
    /// The newest image on the channel, when it is not the one running.
    pub newest: Option<Deployed>,
    /// The version a roll back would deploy now: the one that ran before what runs, skipping
    /// any marked bad. None when there is nothing to roll back to.
    pub roll_back_to: Option<Deployed>,
    /// What the operator asked that the updater has not done yet: `update_now`, `roll_back`,
    /// `backup_now`.
    pub pending: Vec<String>,
    /// Each update and rollback, newest first (50 at most).
    pub history: Vec<UpdateEvent>,
    /// Each backup, newest first (20 at most).
    pub backups: Vec<BackupRecord>,
    /// What `newest` changes over `running`: each commit's title (50 at most).
    pub notes: Vec<ChangeNote>,
    /// Whether this person may change any of it (`service:manage`).
    pub can_change: bool,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub server_now: i64,
}

/// An image the hub runs or could run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Deployed {
    /// `sha256:…`, the image's digest.
    pub digest: String,
    /// The commit it was built from, when its label names one.
    pub revision: Option<String>,
    /// When it started running.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub since: Option<i64>,
}

/// One run of the updater that did something. A `rolled_back` event's `digest` and `revision` are
/// the version it returned to, and its `reason` names the version it undid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UpdateEvent {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: i64,
    /// `deployed`, `unchanged`, `rolled_back`, `failed` or `paused`.
    pub outcome: String,
    pub digest: Option<String>,
    pub revision: Option<String>,
    /// Why, in words, for a rollback or a failure.
    pub reason: Option<String>,
}

/// One backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BackupRecord {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: i64,
    pub ok: bool,
    /// The database dump's size, in bytes.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub db_bytes: Option<i64>,
    /// The state archive's size, in bytes.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub state_bytes: Option<i64>,
    /// Why it failed.
    pub reason: Option<String>,
}

/// One change a newer image brings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ChangeNote {
    pub revision: String,
    /// The commit's title.
    pub title: String,
}

/// `updates_set`: the channel and whether updates are held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct UpdatesSet {
    /// `release`, `main` or `tag`.
    pub channel: String,
    /// With `tag`: the version to pin (`v0.2.0`).
    pub tag: Option<String>,
    pub paused: bool,
}

/// `updates_act`: one thing to do once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct UpdatesAct {
    /// `update_now`, `roll_back` or `backup_now`.
    pub act: String,
}
