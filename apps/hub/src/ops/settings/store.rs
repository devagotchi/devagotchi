//! The `/admin` settings as Postgres keeps them (`hub_settings`, migration 0034): read when the
//! hub starts and after each save, written by the settings page. What each setting is and how
//! the values in force are worked out is `crate::engine::config::live`. Each change is on the hub's
//! home tenant's chain, naming the setting and its new value.

use std::collections::BTreeMap;

use devagotchi_contracts::BridgeResult;
use sqlx::Row;

use crate::engine::config::{HubConfig, LiveSettings};
use crate::engine::store::{secs, transaction};
use crate::engine::system::now_secs;
use crate::identity::accounts::{Accounts, tenants};

impl Accounts {
    /// Every saved setting, by key.
    pub async fn hub_settings(&self) -> BridgeResult<BTreeMap<String, String>> {
        transaction!(&self.store, |connection| {
            let rows = sqlx::query("SELECT key, value FROM hub_settings")
                .fetch_all(&mut *connection)
                .await?;
            let mut saved = BTreeMap::new();
            for row in rows {
                saved.insert(row.try_get("key")?, row.try_get("value")?);
            }
            Ok(saved)
        })
    }

    /// Save these settings (key, value as the page shows it), each one audited, in one
    /// transaction: all of them or none.
    pub async fn save_hub_settings(
        &self,
        by: &str,
        changes: &[(String, String)],
    ) -> BridgeResult<()> {
        let now = now_secs();
        let home = self.home_tenant().await?;
        transaction!(&self.store, |connection| {
            for (key, value) in changes {
                sqlx::query(
                    "INSERT INTO hub_settings (key, value, updated_at, updated_by)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value,
                       updated_at = excluded.updated_at, updated_by = excluded.updated_by",
                )
                .bind(key)
                .bind(value)
                .bind(secs(now))
                .bind(by)
                .execute(&mut *connection)
                .await?;
            }
            self.store.scope(connection, &home).await?;
            for (key, value) in changes {
                tenants::record_in(
                    connection,
                    &home,
                    by,
                    "settings.changed",
                    &format!("{key} = {value}"),
                    now,
                )
                .await?;
            }
            Ok(())
        })
    }
}

/// The Vaultix the hub reads connections' secrets from, saved on `/admin` → AI access → Vaultix
/// (connections gateway X5), as `hub_settings` keeps it (`vaultix.*` rows): its address and the
/// hub's machine identity, whose client secret is sealed under the hub's key
/// (`connections::VAULTIX_SEALED_AS`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredVaultix {
    pub url: String,
    pub client_id: String,
    pub sealed_secret: String,
    pub enabled: bool,
}

const VAULTIX_KEYS: [&str; 4] = [
    "vaultix.url",
    "vaultix.client_id",
    "vaultix.sealed_client_secret",
    "vaultix.enabled",
];

impl Accounts {
    /// The Vaultix saved on `/admin`, if one was.
    pub async fn stored_vaultix(&self) -> BridgeResult<Option<StoredVaultix>> {
        let saved = self.hub_settings().await?;
        let Some(url) = saved.get("vaultix.url").cloned() else {
            return Ok(None);
        };
        let text = |key: &str| saved.get(key).cloned().unwrap_or_default();
        Ok(Some(StoredVaultix {
            url,
            client_id: text("vaultix.client_id"),
            sealed_secret: text("vaultix.sealed_client_secret"),
            enabled: text("vaultix.enabled") == "on",
        }))
    }

    /// Save the Vaultix, audited on the home tenant's chain as `vaultix.configured` with its
    /// address, the machine identity's client id and whether it is on: never the secret.
    pub async fn save_vaultix(&self, by: &str, vaultix: &StoredVaultix) -> BridgeResult<()> {
        let now = now_secs();
        let home = self.home_tenant().await?;
        let values = [
            vaultix.url.clone(),
            vaultix.client_id.clone(),
            vaultix.sealed_secret.clone(),
            if vaultix.enabled { "on" } else { "off" }.to_string(),
        ];
        transaction!(&self.store, |connection| {
            for (key, value) in VAULTIX_KEYS.iter().zip(values.iter()) {
                sqlx::query(
                    "INSERT INTO hub_settings (key, value, updated_at, updated_by)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value,
                       updated_at = excluded.updated_at, updated_by = excluded.updated_by",
                )
                .bind(*key)
                .bind(value)
                .bind(secs(now))
                .bind(by)
                .execute(&mut *connection)
                .await?;
            }
            self.store.scope(connection, &home).await?;
            tenants::record_in(
                connection,
                &home,
                by,
                "vaultix.configured",
                &format!(
                    "{} as {}: {}",
                    vaultix.url,
                    vaultix.client_id,
                    if vaultix.enabled { "on" } else { "off" }
                ),
                now,
            )
            .await?;
            Ok(())
        })
    }
}

/// Put the saved settings in force for every holder of `config`, under what the file and the
/// environment pinned. Run when the hub starts and after each save.
pub async fn apply_saved(config: &HubConfig, accounts: &Accounts) -> BridgeResult<LiveSettings> {
    let saved = accounts.hub_settings().await?;
    let settings = LiveSettings::from_config(config).with_saved(&saved, config.pinned());
    config.live_handle().replace(settings.clone());
    Ok(settings)
}
