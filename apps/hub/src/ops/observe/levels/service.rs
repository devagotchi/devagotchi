//! The levels with an end time, kept in Postgres and read into memory ([`Levels`]): level 2 for
//! one account, level 3 for the whole hub. Turning one on or off is a step on the home tenant's
//! chain (and, for a customer's level 2, on their own space's chain), in the same transaction.
//! Every [`REFRESH_SECS`] each process reads them again ([`watch`]) and hands them to the log
//! (`devagotchi_diagnostics::trace`: level 2's accounts, level 3's end) and level 1's flag to the
//! export (`observe::export`).

use std::sync::RwLock;
use std::time::Duration;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{ADVANCED_MOST, DEBUG_MOST, Kept, REFRESH_SECS, SERVICE};
use super::store;
use crate::engine::store::{Store, transaction};
use crate::identity::accounts::tenants;

/// How long an ended window is kept, in seconds.
const KEPT_FOR: u64 = 90 * 86_400;

/// The levels this hub's store keeps, and the windows open when they were last read.
#[derive(Default)]
pub struct Levels {
    store: RwLock<Option<Store>>,
    open: RwLock<Vec<Kept>>,
}

/// Why a change was not made.
#[derive(Debug)]
pub enum Refused {
    /// The time asked for is past the level's most.
    TooLong(u64),
    /// No window was on to turn off.
    NotOn,
    Store(BridgeError),
}

impl From<BridgeError> for Refused {
    fn from(error: BridgeError) -> Self {
        Refused::Store(error)
    }
}

impl Levels {
    /// Keep the levels on `store` from now on: the hub's own, where its accounts and their
    /// spaces' chains are.
    pub fn attach(&self, store: Store) {
        *self.store.write().unwrap_or_else(|p| p.into_inner()) = Some(store);
    }

    fn store(&self) -> BridgeResult<Store> {
        self.store
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
            .ok_or_else(|| BridgeError::new("unavailable", "this hub keeps no levels"))
    }

    /// Read the open windows again, and hand them to the log.
    pub async fn refresh(&self, now: u64) -> BridgeResult<()> {
        let store = self.store()?;
        let store = &store;
        let open = transaction!(store, |connection| {
            Ok(store::open(connection, now).await?)
        })?;
        self.know(open);
        Ok(())
    }

    fn know(&self, open: Vec<Kept>) {
        let advanced = open
            .iter()
            .filter(|kept| kept.level == 2)
            .filter_map(|kept| Some((kept.account.clone()?, kept.ends_at.saturating_mul(1000))))
            .collect();
        devagotchi_diagnostics::trace::set_advanced(advanced);
        let debug_until = open
            .iter()
            .filter(|kept| kept.level == 3)
            .map(|kept| kept.ends_at.saturating_mul(1000))
            .max()
            .unwrap_or_default();
        devagotchi_diagnostics::trace::set_debug_until(debug_until);
        *self.open.write().unwrap_or_else(|p| p.into_inner()) = open;
    }

    /// The windows open at `now`, as last read.
    pub fn open(&self, now: u64) -> Vec<Kept> {
        self.open
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .filter(|kept| kept.open(now))
            .cloned()
            .collect()
    }

    /// `account`'s level-2 window open at `now`, if any.
    pub fn advanced_for(&self, account: &str, now: u64) -> Option<Kept> {
        self.open(now)
            .into_iter()
            .find(|kept| kept.level == 2 && kept.account.as_deref() == Some(account))
    }

    /// Whether `account` is at level 2 now.
    pub fn advanced(&self, account: &str) -> bool {
        self.advanced_for(account, crate::engine::system::now_secs())
            .is_some()
    }

    /// The windows that ended, newest first.
    pub async fn ended(&self, now: u64, most: u64) -> BridgeResult<Vec<Kept>> {
        let store = self.store()?;
        let store = &store;
        transaction!(store, |connection| {
            Ok(store::ended(connection, now, most).await?)
        })
    }

    /// Turn level `level` on (for `account` at level 2) by `by` for `seconds` from `now`, a window
    /// already open replaced; or off (`seconds` none). A step on the home tenant's chain, and on
    /// `customer_tenant`'s when it is a customer's level 2. What the chain recorded.
    pub async fn set(
        &self,
        by: &str,
        level: u8,
        account: Option<&str>,
        customer_tenant: Option<&str>,
        seconds: Option<u64>,
        now: u64,
    ) -> Result<String, Refused> {
        let most = if level == 2 {
            ADVANCED_MOST
        } else {
            DEBUG_MOST
        };
        if let Some(seconds) = seconds
            && (seconds == 0 || seconds > most)
        {
            return Err(Refused::TooLong(most));
        }
        let store = self.store()?;
        let store = &store;
        let whom = account.map_or_else(|| "the whole hub".to_string(), str::to_string);
        let (event, detail) = match seconds {
            Some(seconds) => (
                if level == 2 {
                    "observe.advanced_on"
                } else {
                    "observe.debug_on"
                },
                format!(
                    "level {level} for {whom} until {}",
                    crate::ui::web::utc(now + seconds)
                ),
            ),
            None => (
                if level == 2 {
                    "observe.advanced_off"
                } else {
                    "observe.debug_off"
                },
                format!("level {level} for {whom} turned off"),
            ),
        };
        let ended = transaction!(store, |connection| {
            let ended = store::end(connection, level, account, by, now).await?;
            if seconds.is_none() && ended == 0 {
                return Ok(0);
            }
            if let Some(seconds) = seconds {
                store::put(connection, level, account, by, now, now + seconds).await?;
            }
            let home = tenants::home_in(connection).await?;
            store.scope(connection, &home).await?;
            tenants::record_in(connection, &home, by, event, &detail, now).await?;
            if let Some(tenant) = customer_tenant.filter(|tenant| *tenant != home) {
                store.scope(connection, tenant).await?;
                tenants::record_in(connection, tenant, by, event, &detail, now).await?;
            }
            store::prune(connection, now.saturating_sub(KEPT_FOR)).await?;
            Ok(ended + 1)
        })?;
        if ended == 0 {
            return Err(Refused::NotOn);
        }
        self.refresh(now).await?;
        Ok(format!("{event} {detail}"))
    }
}

/// Read the levels again every [`REFRESH_SECS`], and level 1's flag with them, for as long as the
/// hub runs.
pub async fn watch(hub: crate::clients::mcp::Hub) {
    let mut every = tokio::time::interval(Duration::from_secs(REFRESH_SECS));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        every.tick().await;
        if let Err(error) = hub
            .audit
            .diagnostics
            .levels
            .refresh(crate::engine::system::now_secs())
            .await
        {
            tracing::warn!(target: "hub", code = %error.code, "levels: reading them again: {}", error.message);
        }
        let context = crate::ops::flags::model::Context::hub(
            crate::ops::telemetry::service::edition(&hub.config),
            crate::ops::diagnostics::BUILD,
            crate::ops::diagnostics::channel(),
        );
        crate::ops::observe::export::service::set_on(hub.config.flags().on(SERVICE.key, &context));
    }
}
