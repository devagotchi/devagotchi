//! The alerts the updater's report raises ([`check`], now and every [`CHECK_EVERY`] from
//! [`watch`]): a rollback, a failed update or a failed backup that is the newest stands in
//! `/healthz`'s `operator_alerts`, and each one the hub has not alerted about yet is pushed once to
//! the people who run it, remembered in its state directory so a restart does not repeat it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use crate::clients::mcp::Hub;
use crate::deployment::updates::service::UPDATES_PATH;
use crate::deployment::updates::store::{self, Status};
use crate::engine::config::HubConfig;
use crate::identity::accounts::Accounts;
use crate::identity::authz::model::Permission;

/// How often the hub reads the updater's report.
pub(crate) const CHECK_EVERY: Duration = Duration::from_secs(60);

/// An alert the updater's report raises.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Alert {
    /// A backup's, else an update's.
    backup: bool,
    at: i64,
    code: &'static str,
    title: &'static str,
    body: String,
}

impl Alert {
    fn health(&self) -> Value {
        json!({
            "code": self.code,
            "at": self.at,
            "message": format!("{}: {}", self.title, self.body),
            "next": UPDATES_PATH,
        })
    }

    fn push(&self) -> Value {
        json!({
            "title": self.title,
            "body": self.body,
            "url": UPDATES_PATH,
            "tag": format!("{}-{}", self.code, self.at),
        })
    }
}

/// The alerts `status` stands for: the newest update that deployed, rolled back or failed, when
/// it rolled back or failed; and the newest backup, when it failed.
fn standing(status: &Status) -> Vec<Alert> {
    let mut alerts = Vec::new();
    let newest = status
        .last
        .iter()
        .chain(&status.history)
        .filter(|event| {
            matches!(
                event.outcome.as_str(),
                "deployed" | "rolled_back" | "failed"
            )
        })
        .max_by_key(|event| event.at);
    if let Some(event) = newest {
        let reason = event.reason.clone().filter(|reason| !reason.is_empty());
        match event.outcome.as_str() {
            "rolled_back" => alerts.push(Alert {
                backup: false,
                at: event.at,
                code: "updates.rolled_back",
                title: "An update was rolled back",
                body: reason.unwrap_or_else(|| {
                    "The new version did not answer healthy, so the one before runs again.".into()
                }),
            }),
            "failed" => alerts.push(Alert {
                backup: false,
                at: event.at,
                code: "updates.failed",
                title: "An update failed",
                body: reason.unwrap_or_else(|| {
                    "The updater could not update the hub; what ran before still runs.".into()
                }),
            }),
            _ => {}
        }
    }
    if let Some(backup) = status.backups.iter().max_by_key(|backup| backup.at)
        && !backup.ok
    {
        alerts.push(Alert {
            backup: true,
            at: backup.at,
            code: "updates.backup_failed",
            title: "A backup failed",
            body: backup
                .reason
                .clone()
                .filter(|reason| !reason.is_empty())
                .unwrap_or_else(|| "The last backup did not finish.".into()),
        });
    }
    alerts
}

/// The people who run the hub: its owner, and every account whose roles include `service:manage`.
async fn runners(config: &HubConfig, accounts: Option<&Accounts>) -> Vec<String> {
    let mut people = BTreeSet::new();
    if let Some(owner) = config.owner_id() {
        people.insert(owner.to_string());
    }
    if let Some(accounts) = accounts {
        match accounts.authz().grants().await {
            Ok(grants) => people.extend(grants.into_iter().map(|grant| grant.account).filter(
                |account| {
                    accounts
                        .authz()
                        .can(false, account, Permission::ServiceManage)
                },
            )),
            Err(error) => tracing::error!(target: "hub",
                "updates: who runs the hub, for an alert: {}",
                error.message
            ),
        }
    }
    people.into_iter().collect()
}

/// Read the updater's report: the alerts it stands for go to `/healthz`, and each one this hub
/// has not alerted about yet (by `at`, remembered in `state_dir`) is pushed to the people who
/// run the hub, once.
pub(crate) async fn check(hub: &Hub, accounts: Option<&Accounts>, state_dir: &Path) {
    let updates = &hub.updates;
    let status = match updates.control_dir() {
        Some(dir) => match store::read_status(&dir) {
            Ok(status) => status,
            Err(why) => {
                let mut said = updates.problem.lock().expect("updates lock");
                if said.as_deref() != Some(why.as_str()) {
                    tracing::error!(target: "hub", "updates: the updater's report does not read: {why}");
                    *said = Some(why);
                }
                None
            }
        },
        None => None,
    };
    let alerts = status.as_ref().map(standing).unwrap_or_default();
    *updates.standing.write().expect("updates lock") = alerts.iter().map(Alert::health).collect();
    let (fresh, remember) = {
        let mut known = updates.alerted.lock().expect("updates lock");
        let alerted = known.get_or_insert_with(|| store::read_alerted(state_dir));
        let before = *alerted;
        let mut fresh = Vec::new();
        for alert in alerts {
            let seen = if alert.backup {
                &mut alerted.backup_at
            } else {
                &mut alerted.outcome_at
            };
            if alert.at > *seen {
                *seen = alert.at;
                fresh.push(alert);
            }
        }
        (fresh, (*alerted != before).then_some(*alerted))
    };
    if let Some(alerted) = remember
        && let Err(why) = store::write_alerted(state_dir, &alerted)
    {
        tracing::error!(target: "hub",
            "updates: could not remember an alert, so a restart repeats it: {why}"
        );
    }
    if fresh.is_empty() {
        return;
    }
    let people = runners(&hub.config, accounts).await;
    for alert in fresh {
        let payload = alert.push();
        #[cfg(test)]
        updates
            .pushed
            .lock()
            .expect("updates lock")
            .push((people.clone(), payload.clone()));
        if let (Some(push), false) = (hub.push.clone(), people.is_empty()) {
            let people = people.clone();
            tokio::spawn(async move { push.notify(&people, &payload).await });
        }
    }
}

/// Check the updater's report now and every [`CHECK_EVERY`], while the hub runs.
pub(crate) fn watch(hub: Hub, accounts: Option<Arc<Accounts>>, state_dir: PathBuf) {
    tokio::spawn(async move {
        let mut every = tokio::time::interval(CHECK_EVERY);
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            every.tick().await;
            check(&hub, accounts.as_deref(), &state_dir).await;
        }
    });
}
