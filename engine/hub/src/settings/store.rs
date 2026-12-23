//! The `/admin` settings as Postgres keeps them (`hub_settings`, migration 0034): read when the
//! hub starts and after each save, written by the settings page. What each setting is and how
//! the values in force are worked out is `crate::config::live`. Each change is on the hub's
//! home tenant's chain, naming the setting and its new value.

use std::collections::BTreeMap;

use devagotchi_contracts::BridgeResult;
use sqlx::Row;

use crate::config::{HubConfig, LiveSettings};
use crate::identity::accounts::{Accounts, tenants};
use crate::machines::now_secs;
use crate::store::{secs, transaction};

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

/// The mail server saved on `/admin` → Email, as `hub_settings` keeps it (`mail.*` rows): the
/// address carries no password; the password is sealed under the hub's key (`mail.password`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredMail {
    pub smtp_url: String,
    pub from: String,
    pub per_address_per_hour: u32,
    pub sealed_password: String,
    pub enabled: bool,
}

/// The name the mail password is sealed under.
pub const MAIL_SEALED_AS: &str = "mail.password";
const MAIL_KEYS: [&str; 5] = [
    "mail.smtp_url",
    "mail.from",
    "mail.per_address_per_hour",
    "mail.sealed_password",
    "mail.enabled",
];

impl Accounts {
    /// The mail server saved on `/admin`, if one was.
    pub async fn stored_mail(&self) -> BridgeResult<Option<StoredMail>> {
        let saved = self.hub_settings().await?;
        let Some(smtp_url) = saved.get("mail.smtp_url").cloned() else {
            return Ok(None);
        };
        let text = |key: &str| saved.get(key).cloned().unwrap_or_default();
        Ok(Some(StoredMail {
            smtp_url,
            from: text("mail.from"),
            per_address_per_hour: text("mail.per_address_per_hour").parse().unwrap_or(5),
            sealed_password: text("mail.sealed_password"),
            enabled: text("mail.enabled") == "on",
        }))
    }

    /// Save the mail server, audited as `mail.configured` with its address, sender and
    /// whether it is on: never the password, sealed or not.
    pub async fn save_mail(&self, by: &str, mail: &StoredMail) -> BridgeResult<()> {
        let now = now_secs();
        let home = self.home_tenant().await?;
        let values = [
            mail.smtp_url.clone(),
            mail.from.clone(),
            mail.per_address_per_hour.to_string(),
            mail.sealed_password.clone(),
            if mail.enabled { "on" } else { "off" }.to_string(),
        ];
        transaction!(&self.store, |connection| {
            for (key, value) in MAIL_KEYS.iter().zip(values.iter()) {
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
                "mail.configured",
                &format!(
                    "{} from {}: {}",
                    mail.smtp_url,
                    mail.from,
                    if mail.enabled { "on" } else { "off" }
                ),
                now,
            )
            .await?;
            Ok(())
        })
    }
}

/// The Vaultix the hub reads connections' secrets from, saved on `/admin` → AI access → Vaultix
/// (connections gateway X5), as `hub_settings` keeps it (`vaultix.*` rows): its address and the
/// hub's machine identity, whose client secret is sealed under the hub's key
/// (`connections::vaultix::SEALED_AS`).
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

/// At start: the first-start sign-up rule saved when the install names one ([`SIGN_UP_START_ENV`],
/// [`seed_sign_up`]), then the saved settings over the config file's ([`apply_saved`]).
pub async fn at_start(config: &HubConfig, accounts: &Accounts) -> BridgeResult<LiveSettings> {
    let start = std::env::var(SIGN_UP_START_ENV).ok();
    seed_sign_up(config, accounts, start.as_deref()).await?;
    apply_saved(config, accounts).await
}

/// The variable an install names the sign-up rule a new hosted hub starts with: `closed` for the
/// commercial edition (ADR 0020), saved once when nothing was chosen, changed in Cloud Admin ›
/// Sign-ups after. Not a pin: the saved choice wins from then on.
pub const SIGN_UP_START_ENV: &str = "DEVAGOTCHI_HUB_SIGN_UP_START";

/// Save `start` as who may sign up, when the hub hosts others, `start` names a rule, and nobody has
/// chosen one yet: how a fresh commercial install starts with sign-ups closed. Whether it saved.
pub async fn seed_sign_up(
    config: &HubConfig,
    accounts: &Accounts,
    start: Option<&str>,
) -> BridgeResult<bool> {
    let Some(start) = start.map(str::trim).filter(|start| !start.is_empty()) else {
        return Ok(false);
    };
    if crate::site::SignUp::parse(start).is_none() {
        return Err(devagotchi_contracts::BridgeError::new(
            "invalid_config",
            format!("{SIGN_UP_START_ENV} is open, early_access or closed, not {start:?}"),
        ));
    }
    if !config.hosting().is_hosted()
        || accounts
            .hub_settings()
            .await?
            .contains_key("tenancy.sign_up")
    {
        return Ok(false);
    }
    accounts
        .save_hub_settings("install", &[("tenancy.sign_up".into(), start.into())])
        .await?;
    Ok(true)
}
