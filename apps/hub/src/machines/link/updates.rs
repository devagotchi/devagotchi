//! Updating a machine's build: what it runs, asking it to update, waiting on the report, and the hourly auto-update.

use std::{sync::Arc, time::Duration};

use devagotchi_contracts::{
    BridgeError, BridgeResult, HubFrame, UPDATE_DONE, UPDATE_FAILED, UPDATE_STATES, update_finished,
};

use crate::engine::system::now_secs;
use crate::machines::update::Update;

use super::{Links, UpdateAsked, offline};

impl Links {
    /// The build a connected machine's hello said it runs.
    pub fn build(&self, device: &str) -> Option<String> {
        let sessions = self.sessions.lock().expect("links");
        sessions
            .get(device)
            .and_then(|session| session.build.clone())
    }

    /// The `<os>-<arch>` a connected machine's hello said it runs on.
    pub fn platform(&self, device: &str) -> Option<String> {
        let sessions = self.sessions.lock().expect("links");
        sessions
            .get(device)
            .and_then(|session| session.platform.clone())
    }

    /// Why the build offered cannot update a machine on `platform`: it has no download for it.
    fn lacks(&self, platform: Option<&str>) -> Option<&str> {
        platform
            .and_then(|platform| self.lacking.get(platform))
            .map(String::as_str)
    }

    /// A machine's latest update, if it had one since this hub started.
    pub fn update_of(&self, device: &str) -> Option<Update> {
        self.updates.lock().expect("updates").get(device).cloned()
    }

    /// Ask a connected machine to update to the build this hub hands out, now; with
    /// `force`, without waiting for its running jobs. `subject` and `via` are who asked
    /// (`hub`, `auto` for the hourly round), for the audit.
    pub async fn request_update(
        &self,
        device: &str,
        force: bool,
        subject: &str,
        via: &str,
    ) -> BridgeResult<UpdateAsked> {
        let asked = self.ask_update(device, force);
        let offered = self.offered.clone().unwrap_or_default();
        let (target, outcome) = match &asked {
            Ok(UpdateAsked::Sent) => (format!("{offered} force={force}"), "ok"),
            Ok(UpdateAsked::AlreadyOn(build)) => (format!("{build} already_on"), "ok"),
            Err(error) => (offered, error.code.as_str()),
        };
        self.event(subject, via, "machine.update", device, &target, outcome)
            .await;
        asked
    }

    pub(super) fn ask_update(&self, device: &str, force: bool) -> BridgeResult<UpdateAsked> {
        let version = self.offered.clone().ok_or_else(|| {
            BridgeError::new(
                "no_build",
                "this hub hands out no builds (no downloads), so it has none to update to",
            )
        })?;
        let session = self
            .sessions
            .lock()
            .expect("links")
            .get(device)
            .cloned()
            .ok_or_else(|| offline(device))?;
        if session.container {
            return Err(container_refusal(device, &version));
        }
        let Some(build) = session.build else {
            return Err(BridgeError::new(
                "update_unsupported",
                format!(
                    "{device} runs a link from before machines could update themselves; install it once more by hand"
                ),
            ));
        };
        if build == version {
            return Ok(UpdateAsked::AlreadyOn(build));
        }
        // A build with no download for this machine (a run whose macOS builds never ran): its
        // link would only fail to fetch it, so it is not asked, and is told where to get one.
        if let Some(why) = self.lacks(session.platform.as_deref()) {
            return Err(BridgeError::new(
                "no_build_for_machine",
                format!("{device} stays on {build}: {why}"),
            ));
        }
        session
            .control
            .try_send(HubFrame::Update {
                version: version.clone(),
                force,
            })
            .map_err(|_| offline(device))?;
        let mut updates = self.updates.lock().expect("updates");
        let now = now_secs();
        if !updates
            .get(device)
            .is_some_and(|u| u.running(now) && u.target == version)
        {
            updates.insert(device.to_string(), Update::new(&version, now));
        }
        drop(updates);
        self.update_changed.notify_waiters();
        Ok(UpdateAsked::Sent)
    }

    /// Wait up to `within` for `device`'s update to finish; its latest state either way.
    pub async fn wait_update(&self, device: &str, within: Duration) -> Option<Update> {
        let deadline = tokio::time::Instant::now() + within;
        loop {
            let changed = self.update_changed.notified();
            let update = self.update_of(device);
            if update.as_ref().is_none_or(|u| !u.running(now_secs())) {
                return update;
            }
            if tokio::time::timeout_at(deadline, changed).await.is_err() {
                return self.update_of(device);
            }
        }
    }

    /// The link reported a step of its update.
    pub(super) async fn update_reported(&self, device: &str, state: &str, detail: Option<String>) {
        if !UPDATE_STATES.contains(&state) {
            return;
        }
        let (target, newly_failed) = {
            let mut updates = self.updates.lock().expect("updates");
            let entry = updates
                .entry(device.to_string())
                .or_insert_with(|| Update::new("", now_secs()));
            let newly_failed = state == UPDATE_FAILED && entry.state != UPDATE_FAILED;
            entry.state = state.to_string();
            entry.detail = detail.clone().map(|d| d.chars().take(300).collect());
            (entry.target.clone(), newly_failed)
        };
        // Once per failed update: its account's phones hear it.
        if newly_failed {
            self.push_machine(device, "update_failed").await;
        }
        if update_finished(state) {
            // `update_failed` is the word `push_machine` already uses for the same event.
            let outcome = if state == UPDATE_DONE {
                "ok"
            } else {
                "update_failed"
            };
            let target = match &detail {
                Some(detail) => {
                    format!("{target}: {}", detail.chars().take(300).collect::<String>())
                }
                None => target,
            };
            let subject = format!("device:{device}");
            self.event(
                &subject,
                "link",
                "machine.update_status",
                device,
                &target,
                outcome,
            )
            .await;
        }
        self.update_changed.notify_waiters();
    }

    /// A machine connected on `build`: an update that brought it there is done.
    pub(super) async fn connected_on(&self, device: &str, build: Option<&str>) {
        let done = {
            let updates = self.updates.lock().expect("updates");
            updates
                .get(device)
                .is_some_and(|u| u.running(now_secs()) && Some(u.target.as_str()) == build)
        };
        if done {
            self.update_reported(device, UPDATE_DONE, None).await;
        }
    }

    /// Ask each connected machine that is due an update for one (`machines::update::select`),
    /// when `machines.auto_update` is on and this hub hands out a build.
    pub async fn auto_update_now(&self) {
        let (true, Some(version)) = (self.config.live().auto_update, self.offered.as_deref())
        else {
            return;
        };
        // A machine in a container moves with its image; it is never asked. Nor is one this
        // build has no download for: it would fail every hour, and its person hear it each time.
        let live: Vec<(String, Option<String>)> = {
            let sessions = self.sessions.lock().expect("links");
            sessions
                .iter()
                .filter(|(_, s)| !s.container && self.lacks(s.platform.as_deref()).is_none())
                .map(|(name, s)| (name.clone(), s.build.clone()))
                .collect()
        };
        let chosen = {
            let updates = self.updates.lock().expect("updates");
            crate::machines::update::select(&live, version, &updates, now_secs())
        };
        for device in chosen {
            let _ = self.request_update(&device, false, "hub", "auto").await;
        }
    }

    /// Once an hour, for as long as the hub runs: [`Self::auto_update_now`].
    pub async fn auto_update_hourly(self: Arc<Self>) {
        let mut every = tokio::time::interval(crate::machines::update::EVERY);
        loop {
            every.tick().await;
            self.auto_update_now().await;
        }
    }
}

/// Why a machine in a container is not asked to update: its compose file names its image,
/// and that is what moves it (`machines/join/compose.rs`). Nothing is sent to it.
fn container_refusal(device: &str, version: &str) -> BridgeError {
    let image = crate::machines::join::compose::image(version)
        .unwrap_or_else(|| format!("the image of {version}"));
    BridgeError::new(
        "update_unsupported",
        format!(
            "container: {device} runs in Docker and updates with its image, never by itself; set the image in its compose.yml to {image} and run `docker compose up -d --build`"
        ),
    )
}
