//! API keys: OAuth is the handshake a person does once; a key is what they hand an agent, a
//! script or a client that cannot do that handshake. Each key belongs to an account, is limited
//! to the scopes, projects and machines the person chose, and ends at a set time. The hub keeps
//! a SHA-256 of it and shows the key once.
//!
//! A key acts for its account's AI, never as the person: it cannot approve anything, and it
//! reaches only the MCP endpoint. A person makes and ends keys from their own signed-in page.
//! `KeyLimits::check` runs in `Hub::call_tool`, the one door every tool passes through, and a
//! tool that has no scope here is refused, so a new tool is closed until it is given one.

use base64::Engine as _;
use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row};

use super::{Accounts, account_columns_a, account_row, hash, now_secs, secs, tenants};
use crate::{
    engine::store::{Failed, transaction},
    identity::auth::Subject,
};

mod access;
#[cfg(test)]
mod corruption_tests;
mod managed;
mod model;
mod revocation;
mod scope;
mod stored;
#[cfg(test)]
mod tests;

pub use model::{ApiKey, DURATIONS, KeyLimits, NewKey};
use model::{MAX_NAMED, invalid};
pub use scope::Scope;
// The scope map's own names, which the hub's tests hold each tool and endpoint to.
#[cfg(test)]
pub use scope::{ALWAYS, scope_for};

const PREFIX: &str = "dgk_";
/// The keys one account may hold at once.
const MAX_LIVE: i64 = 25;

fn fresh_secret() -> String {
    format!(
        "{PREFIX}{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(crate::engine::system::random::<32>())
    )
}

fn hint_of(secret: &str) -> String {
    secret
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

fn key_from_row(row: &sqlx::any::AnyRow) -> Result<ApiKey, sqlx::Error> {
    let at = |name: &str| -> Result<Option<u64>, sqlx::Error> {
        Ok(row
            .try_get::<Option<i64>, _>(name)?
            .map(|value| value.max(0) as u64))
    };
    let (scopes, connections) = stored::scopes_and_connections(row)?;
    Ok(ApiKey {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        hint: row.try_get("hint")?,
        scopes,
        projects: stored::names(row, "projects")?,
        machines: stored::names(row, "machines")?,
        connections,
        agent_id: row.try_get("agent_id")?,
        created_at: at("created_at")?.unwrap_or(0),
        expires_at: at("expires_at")?.unwrap_or(0),
        last_used_at: at("last_used_at")?,
        revoked_at: at("revoked_at")?,
    })
}

macro_rules! key_columns {
    () => {
        "id, name, hint, scopes, projects, machines, connections, agent_id, created_at, expires_at, last_used_at, revoked_at"
    };
}

impl Accounts {
    async fn insert_key(
        &self,
        connection: &mut AnyConnection,
        tenant: &str,
        account: &str,
        new: &NewKey,
        secret: &str,
        now: u64,
    ) -> Result<ApiKey, Failed> {
        if let Some(id) = &new.agent_id {
            super::agents::live_in(connection, tenant, account, id).await?;
        }
        let live: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM auth_api_keys WHERE tenant_id = $1 AND account = $2
             AND revoked_at IS NULL AND expires_at > $3",
        )
        .bind(tenant)
        .bind(account)
        .bind(secs(now))
        .fetch_one(&mut *connection)
        .await?;
        if live >= MAX_LIVE {
            return Err(Failed::Refused(invalid(format!(
                "an account holds at most {MAX_LIVE} live keys; revoke one first"
            ))));
        }
        let key = ApiKey {
            id: format!("key_{}", hex::encode(crate::engine::system::random::<8>())),
            name: new.name.trim().to_string(),
            hint: hint_of(secret),
            scopes: new.scopes.clone(),
            projects: new.projects.clone(),
            machines: new.machines.clone(),
            connections: new.connections.clone(),
            agent_id: new.agent_id.clone(),
            created_at: now,
            expires_at: now + new.hours * 3600,
            last_used_at: None,
            revoked_at: None,
        };
        let json = |value: &[String]| serde_json::to_string(value).expect("names json");
        sqlx::query(
            "INSERT INTO auth_api_keys (tenant_id, id, account, name, hash, hint, scopes, projects,
               machines, created_at, expires_at, agent_id, connections)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(tenant)
        .bind(&key.id)
        .bind(account)
        .bind(&key.name)
        .bind(hash(secret))
        .bind(&key.hint)
        .bind(serde_json::to_string(&key.scopes).expect("scopes json"))
        .bind(json(&key.projects))
        .bind(json(&key.machines))
        .bind(secs(now))
        .bind(secs(key.expires_at))
        .bind(&key.agent_id)
        .bind(json(&key.connections))
        .execute(&mut *connection)
        .await?;
        let mut may: Vec<String> = key.scopes.iter().map(|s| s.as_str().to_string()).collect();
        may.extend(key.connections.iter().map(|c| format!("connection {c}")));
        let detail = format!(
            "{} ({}): {}; ends {}",
            key.id,
            key.name,
            may.join(", "),
            key.expires_at
        );
        tenants::record_in(connection, tenant, account, "api_key.created", &detail, now).await?;
        Ok(key)
    }

    /// A new key for `account`. The key itself is only in this answer.
    pub async fn create_key(
        &self,
        tenant: &str,
        account: &str,
        new: &NewKey,
    ) -> BridgeResult<(ApiKey, String)> {
        new.check()?;
        let now = now_secs();
        let secret = fresh_secret();
        let key = transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            self.insert_key(connection, tenant, account, new, &secret, now)
                .await
        })?;
        Ok((key, secret))
    }

    /// `account`'s keys, newest first.
    pub async fn keys(&self, tenant: &str, account: &str) -> BridgeResult<Vec<ApiKey>> {
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            let rows = sqlx::query(concat!(
                "SELECT ",
                key_columns!(),
                " FROM auth_api_keys WHERE tenant_id = $1 AND account = $2 ORDER BY created_at DESC, id"
            ))
            .bind(tenant)
            .bind(account)
            .fetch_all(&mut *connection)
            .await?;
            let mut keys = Vec::with_capacity(rows.len());
            for row in &rows {
                keys.push(key_from_row(row)?);
            }
            Ok(keys)
        })
    }

    async fn end_key(
        &self,
        connection: &mut AnyConnection,
        tenant: &str,
        account: &str,
        id: &str,
        now: u64,
    ) -> Result<(), Failed> {
        let ended = sqlx::query(
            "UPDATE auth_api_keys SET revoked_at = $1
             WHERE tenant_id = $2 AND account = $3 AND id = $4 AND revoked_at IS NULL",
        )
        .bind(secs(now))
        .bind(tenant)
        .bind(account)
        .bind(id)
        .execute(&mut *connection)
        .await?
        .rows_affected();
        if ended == 0 {
            return Err(Failed::Refused(BridgeError::new(
                "not_found",
                "no such live key on this account",
            )));
        }
        tenants::record_in(connection, tenant, account, "api_key.revoked", id, now).await?;
        Ok(())
    }

    /// End a key and make another with the same limits and the same length as it was given.
    pub async fn rotate_key(
        &self,
        tenant: &str,
        account: &str,
        id: &str,
    ) -> BridgeResult<(ApiKey, String)> {
        let now = now_secs();
        let secret = fresh_secret();
        let key = transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            let row = sqlx::query(concat!(
                "SELECT ",
                key_columns!(),
                " FROM auth_api_keys WHERE tenant_id = $1 AND account = $2 AND id = $3"
            ))
            .bind(tenant)
            .bind(account)
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
            let Some(row) = row else {
                return Err(Failed::Refused(BridgeError::new(
                    "not_found",
                    "no such key on this account",
                )));
            };
            let old = key_from_row(&row)?;
            self.end_key(connection, tenant, account, id, now).await?;
            let new = NewKey {
                name: old.name,
                scopes: old.scopes,
                projects: old.projects,
                machines: old.machines,
                connections: old.connections,
                agent_id: old.agent_id,
                hours: old.expires_at.saturating_sub(old.created_at) / 3600,
            };
            self.insert_key(connection, tenant, account, &new, &secret, now)
                .await
        })?;
        Ok((key, secret))
    }

    /// Who a key acts for and what it was limited to; nothing when it is unknown, revoked or
    /// past its time, or its account can no longer be used.
    pub async fn verify_key(&self, token: &str) -> BridgeResult<Option<(Subject, KeyLimits)>> {
        if !token.starts_with(PREFIX) || token.len() > 128 {
            return Ok(None);
        }
        let now = now_secs();
        let key_hash = hash(token);
        let found = transaction!(&self.store, |connection| {
            let tenant: Option<Option<String>> =
                sqlx::query_scalar("SELECT devagotchi.api_key_tenant($1)")
                    .bind(&key_hash)
                    .fetch_optional(&mut *connection)
                    .await?;
            let Some(tenant) = tenant.flatten() else {
                return Ok(None);
            };
            self.store.scope(connection, &tenant).await?;
            let row = sqlx::query(concat!(
                "SELECT ",
                account_columns_a!(),
                ", k.id AS key_id, k.name AS key_name, k.scopes, k.projects, k.machines, k.connections,
                   k.agent_id
                 FROM auth_api_keys k JOIN auth_accounts a ON a.id = k.account
                 WHERE k.hash = $1 AND k.revoked_at IS NULL AND k.expires_at > $2
                   AND a.disabled_at IS NULL"
            ))
            .bind(&key_hash)
            .bind(secs(now))
            .fetch_optional(&mut *connection)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            let mut account = account_row(&row)?;
            let (scopes, connections) = stored::scopes_and_connections(&row)?;
            let limits = KeyLimits {
                id: row.try_get("key_id")?,
                scopes,
                projects: stored::names(&row, "projects")?,
                machines: stored::names(&row, "machines")?,
                connections,
            };
            let name: String = row.try_get("key_name")?;
            if self.lapsed(&account, now) {
                return Ok(None);
            }
            let agent_id: Option<String> = row.try_get("agent_id")?;
            let principal = if let Some(id) = agent_id {
                match super::agents::live_in(connection, &tenant, &account.id, &id).await {
                    Ok(agent) => Some(agent.principal()),
                    Err(Failed::Refused(error))
                        if matches!(error.code.as_str(), "agent_disabled" | "not_found") =>
                    {
                        return Ok(None);
                    }
                    Err(error) => return Err(error),
                }
            } else {
                None
            };
            tenants::touch(connection, &mut account, now).await?;
            let admitted = self.settle_in(connection, &mut account, now).await?;
            sqlx::query(
                "UPDATE auth_api_keys SET last_used_at = $1 WHERE hash = $2
                 AND (last_used_at IS NULL OR last_used_at < $3)",
            )
            .bind(secs(now))
            .bind(&key_hash)
            .bind(secs(now.saturating_sub(60)))
            .execute(&mut *connection)
            .await?;
            Ok(Some((account, limits, name, admitted, principal)))
        })?;
        Ok(found.map(|(account, limits, name, admitted, principal)| {
            self.announce(admitted);
            let mut subject = self.subject(&account, "key");
            subject.client = Some(name);
            subject.agent = principal;
            (subject, limits)
        }))
    }
}
