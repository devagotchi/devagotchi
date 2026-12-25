//! What each machine runs on, as its link's hello last said it (`LinkFrame::Hello.platform`,
//! kept in `machine_devices.platform`, migration 0051): what the telemetry report counts
//! (`crate::ops::telemetry`). Only a value `valid_platform` accepts is kept; anything else, and a
//! link too old to say, leaves what was kept.

use std::collections::BTreeMap;

use devagotchi_contracts::{BridgeResult, valid_platform};
use sqlx::Row;

use super::Devices;
use crate::engine::store::transaction;

/// What the report says for a machine whose link never said its platform.
pub const UNKNOWN_PLATFORM: &str = "unknown";

impl Devices {
    /// Keep the platform `device`'s hello said, when it is one a link may say and differs.
    pub async fn said_platform(&self, device: &str, platform: Option<&str>) -> BridgeResult<()> {
        let Some(platform) = platform.filter(|platform| valid_platform(platform)) else {
            return Ok(());
        };
        transaction!(&self.store, |connection| {
            sqlx::query(
                "UPDATE machine_devices SET platform = $2
                 WHERE name = $1 AND platform IS DISTINCT FROM $2",
            )
            .bind(device)
            .bind(platform)
            .execute(&mut *connection)
            .await?;
            Ok(())
        })
    }

    /// The machines `owner` added, enrolled and not revoked, by platform: what a person's own
    /// feedback summary says (`crate::ops::feedback`), never another account's.
    pub async fn platforms_of(&self, owner: &str) -> BridgeResult<BTreeMap<String, u64>> {
        transaction!(&self.store, |connection| {
            let rows = sqlx::query(
                "SELECT COALESCE(platform, $1) AS platform, COUNT(*) AS machines
                 FROM machine_devices WHERE revoked_at IS NULL AND owner = $2 GROUP BY 1",
            )
            .bind(UNKNOWN_PLATFORM)
            .bind(owner)
            .fetch_all(&mut *connection)
            .await?;
            let mut counted = BTreeMap::new();
            for row in rows {
                let machines: i64 = row.try_get("machines")?;
                counted.insert(row.try_get("platform")?, machines.max(0) as u64);
            }
            Ok(counted)
        })
    }

    /// The machines enrolled and not revoked, by platform ([`UNKNOWN_PLATFORM`] for those
    /// whose link never said).
    pub async fn platforms(&self) -> BridgeResult<BTreeMap<String, u64>> {
        transaction!(&self.store, |connection| {
            let rows = sqlx::query(
                "SELECT COALESCE(platform, $1) AS platform, COUNT(*) AS machines
                 FROM machine_devices WHERE revoked_at IS NULL GROUP BY 1",
            )
            .bind(UNKNOWN_PLATFORM)
            .fetch_all(&mut *connection)
            .await?;
            let mut counted = BTreeMap::new();
            for row in rows {
                let machines: i64 = row.try_get("machines")?;
                counted.insert(row.try_get("platform")?, machines.max(0) as u64);
            }
            Ok(counted)
        })
    }
}
