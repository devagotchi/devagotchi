//! The steps this helper has started, one file each (`<id>.json`, root's, 0600), written before
//! the command starts: a step id that has a file never runs again, across restarts too. A
//! finished step's answer stays [`ROOT_STEP_KEPT_MS`]; a file goes once its step could no longer
//! start anyway, so forgetting it lets nothing run twice.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use devagotchi_contracts::{
    BridgeError, BridgeResult, OperationState, ROOT_STEP_KEPT_MS, RootStep, RootStepState,
};
use serde::{Deserialize, Serialize};

/// One step, as the journal keeps it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub step: RootStep,
    pub started_at: u64,
    pub ended_at: Option<u64>,
    pub state: RootStepState,
}

fn failed(what: &str, error: std::io::Error) -> BridgeError {
    BridgeError::new("journal", format!("{what}: {error}"))
}

fn file(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.json"))
}

/// Make the journal's directory, root's alone.
pub fn open(dir: &Path) -> BridgeResult<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .create(dir)
        .map_err(|e| failed("the journal's directory", e))
}

/// Record a step before it starts. `Ok(false)` when it already has a record: it started before.
pub fn create(dir: &Path, record: &Record) -> BridgeResult<bool> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut out = match options.open(file(dir, &record.step.id)) {
        Ok(out) => out,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(failed("recording the step", error)),
    };
    let bytes =
        serde_json::to_vec(record).map_err(|e| BridgeError::new("journal", e.to_string()))?;
    out.write_all(&bytes)
        .and_then(|()| out.sync_all())
        .map_err(|e| failed("recording the step", e))?;
    synced(dir)?;
    Ok(true)
}

/// Replace a step's record with how it ended.
pub fn finish(dir: &Path, record: &Record) -> BridgeResult<()> {
    let path = file(dir, &record.step.id);
    let part = path.with_extension("json.part");
    let bytes =
        serde_json::to_vec(record).map_err(|e| BridgeError::new("journal", e.to_string()))?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut out = options
        .open(&part)
        .map_err(|e| failed("finishing the step", e))?;
    out.write_all(&bytes)
        .and_then(|()| out.sync_all())
        .and_then(|()| std::fs::rename(&part, &path))
        .map_err(|e| failed("finishing the step", e))?;
    synced(dir)
}

/// A step's record, if it has one.
pub fn read(dir: &Path, id: &str) -> BridgeResult<Option<Record>> {
    match std::fs::read(file(dir, id)) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| BridgeError::new("journal", format!("{id}: {e}"))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(failed("reading the step", error)),
    }
}

/// At start: a step recorded as running ran when the helper stopped, and what became of it is
/// unknown; it is never started again. Records no step needs any more go.
pub fn settle(dir: &Path, now: u64) -> BridgeResult<()> {
    let entries = std::fs::read_dir(dir).map_err(|e| failed("the journal", e))?;
    for entry in entries {
        let path = entry.map_err(|e| failed("the journal", e))?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(".json.part") {
            std::fs::remove_file(&path).map_err(|e| failed("the journal", e))?;
            continue;
        }
        let Some(id) = name.strip_suffix(".json") else {
            continue;
        };
        let Some(mut record) = read(dir, id)? else {
            continue;
        };
        if record.ended_at.is_none() {
            record.ended_at = Some(now);
            record.state.state = OperationState::Unknown;
            record.state.output = "the root helper stopped while this step ran".into();
            finish(dir, &record)?;
        }
        let kept_until = record
            .ended_at
            .unwrap_or(now)
            .saturating_add(ROOT_STEP_KEPT_MS);
        if kept_until < now && record.step.startable_until < now {
            std::fs::remove_file(&path).map_err(|e| failed("the journal", e))?;
        }
    }
    Ok(())
}

/// Make a new or renamed file in `dir` durable.
fn synced(dir: &Path) -> BridgeResult<()> {
    #[cfg(unix)]
    std::fs::File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(|e| failed("the journal's directory", e))?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}
