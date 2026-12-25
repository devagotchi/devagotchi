//! The updates domain's decisions: what the Updates screen shows ([`answer`]), and the operator's
//! changes merged into the wish, checked and put on the audit chain ([`set`], [`act`]). The alerts
//! the updater's report raises are `super::alerts`'.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, RwLock};

use serde_json::Value;

use super::model::{Deployed, UpdatesAct, UpdatesAnswer, UpdatesSet};
use super::store::{self, Alerted, Status, Wish};
use crate::AppState;

/// The Updates screen's address, where every refusal and alert leads.
pub(crate) const UPDATES_PATH: &str = "/cloud/settings/updates";
/// The updater runs every 5 minutes; three missed runs and the screen says it has stopped.
pub(crate) const STALE_AFTER: i64 = 15 * 60;

/// What the running hub keeps of its updates: where the control folder is, the alerts standing
/// now, what it last alerted about, and one change to the wish at a time.
#[derive(Default)]
pub struct Updates {
    /// Where the control folder is to be (`store::chosen`), set once; unset, there is none.
    dir: OnceLock<PathBuf>,
    /// The alerts the last check found standing, for `/healthz`'s `operator_alerts`.
    pub(super) standing: RwLock<Vec<Value>>,
    /// What this hub last alerted about: read from its state directory at the first check.
    pub(super) alerted: Mutex<Option<Alerted>>,
    /// What was wrong with `status.json` when the hub last said so, so it says it once.
    pub(super) problem: Mutex<Option<String>>,
    /// Each change reads the wish, merges into it and writes it whole: one at a time.
    writing: tokio::sync::Mutex<()>,
    /// Each push the checks sent, for the tests.
    #[cfg(test)]
    pub(crate) pushed: Mutex<Vec<(Vec<String>, Value)>>,
}

impl Updates {
    /// The running hub's: the folder `env` names (`DEVAGOTCHI_UPDATES_DIR`), else the compose
    /// install's.
    pub fn from_env(env: impl Fn(&str) -> Option<String>) -> Self {
        let updates = Self::default();
        if let Some(dir) = store::chosen(env) {
            let _ = updates.dir.set(dir);
        }
        updates
    }

    /// Share `dir` with an updater, for the tests: once, on a hub that shares none yet.
    #[cfg(test)]
    pub(crate) fn share(&self, dir: &Path) {
        self.dir
            .set(dir.to_path_buf())
            .expect("no folder shared yet");
    }

    /// The control folder, while it is one: none means updates are managed elsewhere.
    pub(crate) fn control_dir(&self) -> Option<PathBuf> {
        self.dir.get().filter(|dir| dir.is_dir()).cloned()
    }

    /// The alerts standing now, as `/healthz` lists them.
    pub fn standing(&self) -> Vec<Value> {
        self.standing.read().expect("updates lock").clone()
    }
}

/// Now, in Unix seconds, as the files keep time.
pub(crate) fn now() -> i64 {
    i64::try_from(crate::engine::system::now_secs()).unwrap_or(i64::MAX)
}

/// The updater's report in `dir`, `None` before its first run or when it does not read.
fn status_in(dir: &Path) -> Option<Status> {
    store::read_status(dir).ok().flatten()
}

/// Everything the Updates screen shows, for someone who may (`can_change`) or may not change it.
pub(crate) fn answer(updates: &Updates, can_change: bool, now: i64) -> UpdatesAnswer {
    let dir = updates.control_dir();
    let status = dir.as_deref().and_then(status_in).unwrap_or_default();
    let wish = dir.as_deref().and_then(store::read_wish);
    answer_of(dir.is_some(), &status, wish.as_ref(), can_change, now)
}

fn answer_of(
    available: bool,
    status: &Status,
    wish: Option<&Wish>,
    can_change: bool,
    now: i64,
) -> UpdatesAnswer {
    let (channel, tag, paused) = match wish {
        Some(wish) => (wish.channel.clone(), wish.tag.clone(), wish.paused),
        None => (
            status.channel.clone().unwrap_or_default(),
            status.tag.clone(),
            status.paused.unwrap_or(false),
        ),
    };
    let tag = tag.filter(|_| channel == "tag");
    let newest = status.newest.clone().filter(|newest| {
        status
            .running
            .as_ref()
            .is_none_or(|running| running.digest != newest.digest)
    });
    let notes = if newest.is_some() {
        status.notes.clone()
    } else {
        Vec::new()
    };
    let done = &status.done;
    let pending = wish
        .map(|wish| {
            [
                ("update_now", &wish.update_now, &done.update_now),
                ("roll_back", &wish.roll_back, &done.roll_back),
                ("backup_now", &wish.backup_now, &done.backup_now),
            ]
            .into_iter()
            .filter(|(_, asked, answered)| asked.is_some() && asked != answered)
            .map(|(act, _, _)| act.to_string())
            .collect()
        })
        .unwrap_or_default();
    UpdatesAnswer {
        available,
        channel,
        tag,
        paused,
        track: status.track.clone(),
        checked_at: status.checked_at,
        updater_stale: status
            .checked_at
            .is_some_and(|checked| now - checked > STALE_AFTER),
        running: status.running.clone(),
        newest,
        roll_back_to: roll_back_to(status),
        pending,
        history: status.history.clone(),
        backups: status.backups.clone(),
        notes,
        can_change,
        server_now: now,
    }
}

/// Why a change was refused; nothing was written.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The hub shares no folder with an updater.
    Unavailable,
    /// No wish and no report says which channel the hub follows, so an act cannot keep it.
    NotReported,
    InvalidChannel(String),
    /// The tag channel without a version, or a version that is not one.
    InvalidTag(Option<String>),
    UnknownAct(String),
    NothingToRollBack,
    /// The audit chain did not take the change (logged).
    Audit,
    /// The control folder did not take the wish.
    Write(String),
}

/// A version the tag channel can pin: `v`, a digit, then letters, digits, dots and dashes; 64
/// characters at most.
pub(crate) fn valid_tag(tag: &str) -> bool {
    let bytes = tag.as_bytes();
    bytes.len() <= 64
        && bytes.first() == Some(&b'v')
        && bytes.get(1).is_some_and(u8::is_ascii_digit)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
}

/// What a roll back would deploy now: the version the updater reports ran before what runs
/// (`previous`, bad ones skipped), when something runs and that is another image.
pub(crate) fn roll_back_to(status: &Status) -> Option<Deployed> {
    let running = status.running.as_ref()?;
    status
        .previous
        .clone()
        .filter(|previous| previous.digest != running.digest)
}

/// `input` checked: the channel and, with `tag`, the version.
fn checked(input: &UpdatesSet) -> Result<Option<String>, Refused> {
    match input.channel.as_str() {
        "release" | "main" => Ok(None),
        "tag" => match input.tag.as_deref().map(str::trim) {
            Some(tag) if valid_tag(tag) => Ok(Some(tag.to_string())),
            other => Err(Refused::InvalidTag(other.map(str::to_string))),
        },
        other => Err(Refused::InvalidChannel(other.to_string())),
    }
}

/// The channel and whether updates are held, as `by` set them: merged into the wish, on the
/// audit chain, then put in place.
pub(crate) async fn set(
    state: &AppState,
    by: &str,
    input: &UpdatesSet,
) -> Result<UpdatesAnswer, Refused> {
    let dir = state
        .hub
        .updates
        .control_dir()
        .ok_or(Refused::Unavailable)?;
    let tag = checked(input)?;
    let _one = state.hub.updates.writing.lock().await;
    let mut wish = store::read_wish(&dir).unwrap_or_default();
    wish.channel = input.channel.clone();
    wish.tag = tag;
    wish.paused = input.paused;
    let detail = format!(
        "channel {}{}, {}",
        wish.channel,
        wish.tag
            .as_deref()
            .map(|tag| format!(" {tag}"))
            .unwrap_or_default(),
        if wish.paused { "paused" } else { "not paused" }
    );
    write(state, &dir, wish, by, "updates.changed", &detail).await
}

/// One act asked once, as `by` asked it: a new nonce in the wish, on the audit chain, then put
/// in place.
pub(crate) async fn act(
    state: &AppState,
    by: &str,
    input: &UpdatesAct,
) -> Result<UpdatesAnswer, Refused> {
    let dir = state
        .hub
        .updates
        .control_dir()
        .ok_or(Refused::Unavailable)?;
    if !matches!(
        input.act.as_str(),
        "update_now" | "roll_back" | "backup_now"
    ) {
        return Err(Refused::UnknownAct(input.act.clone()));
    }
    let _one = state.hub.updates.writing.lock().await;
    let status = status_in(&dir);
    if input.act == "roll_back" && status.as_ref().and_then(roll_back_to).is_none() {
        return Err(Refused::NothingToRollBack);
    }
    // Without a wish, the act keeps what the updater follows: its report says what that is.
    let mut wish = match store::read_wish(&dir) {
        Some(wish) => wish,
        None => {
            let status = status.ok_or(Refused::NotReported)?;
            let channel = status.channel.ok_or(Refused::NotReported)?;
            Wish {
                tag: status.tag.filter(|_| channel == "tag"),
                channel,
                paused: status.paused.unwrap_or(false),
                ..Wish::default()
            }
        }
    };
    let nonce = store::nonce().map_err(Refused::Write)?;
    match input.act.as_str() {
        "update_now" => wish.update_now = Some(nonce.clone()),
        "roll_back" => wish.roll_back = Some(nonce.clone()),
        _ => wish.backup_now = Some(nonce.clone()),
    }
    let event = format!("updates.{}", input.act);
    write(state, &dir, wish, by, &event, &nonce).await
}

/// `wish`, by `by` now, staged beside `wish.json`, recorded on the hub's home tenant's chain as
/// `event` with `detail` (as a settings save is), then put in place. Refused with nothing in
/// place when the chain does not take it.
async fn write(
    state: &AppState,
    dir: &Path,
    mut wish: Wish,
    by: &str,
    event: &str,
    detail: &str,
) -> Result<UpdatesAnswer, Refused> {
    wish.by = by.to_string();
    wish.at = now();
    let staged = store::stage_wish(dir, &wish).map_err(Refused::Write)?;
    let Some(hub) = &state.passkeys else {
        return Err(Refused::Audit);
    };
    let accounts = hub.accounts();
    let recorded = match accounts.home_tenant().await {
        Ok(home) => accounts.record(&home, by, event, detail).await,
        Err(error) => Err(error),
    };
    if let Err(error) = recorded {
        tracing::error!(target: "hub", "updates: the audit chain refused {event}: {error}");
        return Err(Refused::Audit);
    }
    staged.put().map_err(Refused::Write)?;
    Ok(answer(&state.hub.updates, true, now()))
}
