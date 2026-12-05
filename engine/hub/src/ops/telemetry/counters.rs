//! The calls this hub served since the last pass, by AI client and by plugin, in memory: one
//! lock and an addition per call, nothing written on a call's path. The hourly pass folds them
//! into `telemetry_counts` (`super::sender`); a restart loses at most the hour not yet folded.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// The header the Devagotchi plugin's connection sends with its version
/// (`plugins/devagotchi/.claude-plugin/plugin.json`): how the hub knows which plugin calls it.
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
