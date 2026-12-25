//! The hourly pass, and what it counts in memory between passes: fold what was counted, make yesterday's report, send what waits, prune.
//! Nothing here is on a request's path; a failure is said in the log and tried at the next pass.
//!
//! - Off (the deploy turned it off, a development build, CI): no report waits, no count is
//!   kept, and nothing is sent, not even to say it is off.
//! - Nothing is sent until [`FIRST_SEND_AFTER`] past the hub's first start.
//! - Only yesterday's report is made: a day the hub was off, or telemetry was, is never made
//!   later. A report not sent within [`WINDOW_DAYS`] is marked too old and never sent.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::{
    DAY, FIRST_SEND_AFTER, KEEP_REPORTS_DAYS, PASS_EVERY, SEND_TIMEOUT, Status, WINDOW_DAYS,
    day_of, model, store,
};
use crate::{engine::config::HubConfig, engine::store::Store, ops::audit::Audit};

/// What one pass did, for the log and the tests.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Passed {
    pub folded: u64,
    pub made: Option<String>,
    pub sent: Vec<String>,
    pub failed: Vec<String>,
}

/// The client every send uses: no redirect (a report goes where the deploy said, nowhere
/// else), a short timeout, no cookies.
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(SEND_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| error.to_string())
}

/// Start the pass, once a minute after start and then every [`PASS_EVERY`].
pub fn start(config: Arc<HubConfig>, audit: Arc<Audit>) {
    let http = match client() {
        Ok(http) => http,
        Err(why) => {
            tracing::error!(target: "hub", "telemetry: no HTTP client, nothing will be sent: {why}");
            return;
        }
    };
    tokio::spawn(async move {
        let first = tokio::time::Instant::now() + std::time::Duration::from_secs(60);
        let mut ticks = tokio::time::interval_at(first, PASS_EVERY);
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            if let Err(error) =
                pass(&config, &audit, &http, crate::engine::system::now_secs()).await
            {
                tracing::error!(target: "hub", "telemetry: {}", error.message);
            }
        }
    });
}

/// One pass at `now`, as this hub's status says.
pub async fn pass(
    config: &HubConfig,
    audit: &Audit,
    http: &reqwest::Client,
    now: u64,
) -> BridgeResult<Passed> {
    pass_with(super::status(config), config, audit, http, now).await
}

/// One pass at `now` with `status` (a test runs it on, which a development build is not).
pub async fn pass_with(
    status: Status,
    config: &HubConfig,
    audit: &Audit,
    http: &reqwest::Client,
    now: u64,
) -> BridgeResult<Passed> {
    let store = audit.store();
    if status != Status::On {
        audit.telemetry.take();
        store::idle(store).await?;
        return Ok(Passed::default());
    }
    let started = store::started_at(store, now).await?;
    let taken = audit.telemetry.take();
    let folded = match store::fold(store, &taken).await {
        Ok(folded) => folded,
        Err(error) => {
            audit.telemetry.put_back(taken);
            return Err(error);
        }
    };
    let mut passed = Passed {
        folded,
        ..Passed::default()
    };
    let today_start = now - now % DAY;
    let yesterday = day_of(today_start - 1);
    if started < today_start && !store::made(store, &yesterday).await? {
        let report = make(config, store, &yesterday, started, now).await?;
        let body = serde_json::to_string(&report)
            .map_err(|error| BridgeError::new("telemetry", error.to_string()))?;
        if store::keep(store, &yesterday, &report.envelope.id, &body, now).await? {
            passed.made = Some(yesterday);
        }
    }
    let oldest = day_of(today_start.saturating_sub(WINDOW_DAYS * DAY));
    let endpoint = super::endpoint(config);
    if let Some(endpoint) = endpoint.as_deref()
        && now >= started + FIRST_SEND_AFTER
    {
        for waiting in store::waiting(store, &oldest).await? {
            let (sent, answer) = send(http, endpoint, &waiting.body).await;
            store::tried(store, &waiting.day, sent, endpoint, &answer, now).await?;
            if sent {
                passed.sent.push(waiting.day);
            } else {
                tracing::warn!(target: "hub",
                    "telemetry: the report of {} was not taken: {answer}",
                    waiting.day
                );
                passed.failed.push(waiting.day);
            }
        }
    }
    store::prune(
        store,
        &day_of(today_start.saturating_sub((WINDOW_DAYS + 1) * DAY)),
        &day_of(today_start.saturating_sub(KEEP_REPORTS_DAYS * DAY)),
    )
    .await?;
    Ok(passed)
}

/// `day`'s report from what is counted, with a new random id, in this hub's envelope.
pub async fn make(
    config: &HubConfig,
    store: &Store,
    day: &str,
    started: u64,
    now: u64,
) -> BridgeResult<model::Report> {
    let made = model::Made {
        counts: store::counts(store, day).await?,
        machines: crate::machines::devices::Devices::new(store.clone())
            .platforms()
            .await?,
        boards: store::boards(store).await?,
    };
    let tools: BTreeSet<String> = model::declared_tools();
    let mut origin = origin();
    if origin.hub.is_none() {
        origin.hub = Some(store::install_id(store, now).await?);
    }
    origin.edition = Some(edition(config));
    let making = model::Making {
        id: hex::encode(crate::engine::system::random::<16>()),
        day,
        now,
        origin: &origin,
        host: model::this_host(started, now),
    };
    Ok(model::make(making, &made, &tools))
}

// Where every record this hub emits comes from (`devagotchi_contracts::Origin`): its install
// id, read once at start ([`know_origin`]), its edition, its build and the build's channel.

/// Read once at start ([`know_origin`]); a reset ([`reset_install`]) changes its id.
static ORIGIN: std::sync::RwLock<Option<devagotchi_contracts::Origin>> =
    std::sync::RwLock::new(None);

/// The edition `config` runs as.
pub fn edition(config: &HubConfig) -> devagotchi_contracts::Edition {
    if config.hosting().is_hosted() {
        devagotchi_contracts::Edition::Hosted
    } else {
        devagotchi_contracts::Edition::SelfHosted
    }
}

/// Read this install's id (made the first time) and keep it with the edition, for every record
/// the hub emits from now on. Once per process; the first answer stands.
pub async fn know_origin(config: &HubConfig, store: &Store, now: u64) -> BridgeResult<()> {
    let hub = store::install_id(store, now).await?;
    let mut known = ORIGIN
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    known.get_or_insert(devagotchi_contracts::Origin {
        hub: Some(hub),
        edition: Some(edition(config)),
        build: crate::ops::diagnostics::BUILD.into(),
        channel: crate::ops::diagnostics::channel().into(),
    });
    Ok(())
}

/// The owner's reset (`/admin/telemetry`, `ops_telemetry_install_reset`): a new random install
/// id for every record made from now on, the reset on the hub's audit chain by `subject`. The
/// reports already made, sent or waiting, keep the id they carry. Returns the new id.
pub async fn reset_install(
    audit: &Audit,
    subject: &str,
    via: &str,
    now: u64,
) -> BridgeResult<String> {
    let id = store::reset_install(audit.store(), now).await?;
    if let Some(known) = ORIGIN
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_mut()
    {
        known.hub = Some(id.clone());
    }
    audit
        .record(&crate::ops::audit::AuditEntry {
            subject,
            via,
            tool: "telemetry.install_reset",
            broker: "",
            operation_id: "",
            outcome: "ok",
        })
        .await?;
    Ok(id)
}

/// Where this hub's records come from: its install id and edition once [`know_origin`] has
/// read them (absent before, as in a test that never starts a hub), its build and channel.
pub fn origin() -> devagotchi_contracts::Origin {
    ORIGIN
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
        .unwrap_or_else(|| devagotchi_contracts::Origin {
            hub: None,
            edition: None,
            build: crate::ops::diagnostics::BUILD.into(),
            channel: crate::ops::diagnostics::channel().into(),
        })
}

/// Post `body` to `endpoint`: whether it was taken (a 2xx answer), and what was answered.
async fn send(http: &reqwest::Client, endpoint: &str, body: &str) -> (bool, String) {
    let sent = http
        .post(endpoint)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await;
    match sent {
        Ok(answer) => {
            let status = answer.status();
            (status.is_success(), status.to_string())
        }
        Err(error) => (false, without_query(&error.to_string())),
    }
}

/// An error's words without any URL query string it quoted.
fn without_query(text: &str) -> String {
    text.split_whitespace()
        .map(|word| word.split('?').next().unwrap_or(word))
        .collect::<Vec<_>>()
        .join(" ")
}

// The calls this hub served since the last pass, by AI client and by plugin, in memory: one
// lock and an addition per call, nothing written on a call's path. The hourly pass folds them
// into `telemetry_counts` (`pass`); a restart loses at most the hour not yet folded.

/// The header the Devagotchi plugin's connection sends with its version
/// (`services/clients/plugins/devagotchi/.claude-plugin/plugin.json`): how the hub knows which plugin calls it.
pub const PLUGIN_HEADER: &str = "x-devagotchi-plugin";
/// What a call from a client that registered no name counts as.
pub const NO_CLIENT: &str = "none";

/// Counts by day, kind (`client` or `plugin`) and key.
pub type Counted = BTreeMap<(String, &'static str, String), u64>;

#[derive(Debug, Default)]
pub struct Counters(Mutex<Counted>);

impl Counters {
    /// A call at `now` from an AI client that registered as `client`, through the plugin of
    /// version `plugin` if its connection said one. A client counts by its family only
    /// (`analytics::funnel::client_family`), and a plugin version that is not a plain build
    /// name is not counted.
    pub fn called(&self, now: u64, client: Option<&str>, plugin: Option<&str>) {
        let day = super::day_of(now);
        let family = client
            .map(crate::ops::analytics::funnel::client_family)
            .unwrap_or(NO_CLIENT);
        let mut counted = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *counted
            .entry((day.clone(), "client", family.to_string()))
            .or_default() += 1;
        if let Some(plugin) = plugin.filter(|plugin| devagotchi_contracts::valid_build_name(plugin))
        {
            *counted
                .entry((day, "plugin", plugin.to_string()))
                .or_default() += 1;
        }
    }

    /// Everything counted, leaving none.
    pub fn take(&self) -> Counted {
        std::mem::take(
            &mut *self
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }

    /// Put back what a pass took and could not write, so the next pass writes it.
    pub fn put_back(&self, taken: Counted) {
        let mut counted = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for (key, count) in taken {
            *counted.entry(key).or_default() += count;
        }
    }

    /// What is counted now, without taking it: the page's "so far today".
    pub fn peek(&self) -> Counted {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}
