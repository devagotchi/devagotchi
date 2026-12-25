//! A tenant's own domains (`tenancy_domains`, migration 0067), each under the tenant's row-level
//! security: added, checked, made live as the tenant's `custom` host in `tenancy_hosts`, moved
//! from another tenant that held it, removed; and the one-time codes that hand a browser's sign-in
//! to a tenant's domain (`tenancy_handoffs`). Every change is on the tenant's chain.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row};

use super::model::{Checked, MOST_WAITING};
use crate::commercial::tenancy::hosts::HostKind;
use crate::engine::store::{Store, secs, transaction, unsecs};
use crate::identity::accounts::{account_in, hash, sessions, tenants};

/// How long a hand-off's code works.
pub const HANDOFF_SECS: u64 = 60;

/// A domain as the tenant added it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub host: String,
    pub token: String,
    pub replaces: Option<String>,
    pub checked: Vec<Checked>,
    pub checked_at: Option<u64>,
    pub message: Option<String>,
}

/// What making a domain live did besides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Made {
    /// The tenant that held it before, whose chain says it left.
    pub moved_from: Option<String>,
    /// The tenant's domain it took the place of.
    pub replaced: Option<String>,
}

fn claim(row: &sqlx::any::AnyRow) -> Result<Claim, sqlx::Error> {
    let checked: String = row.try_get("checked")?;
    Ok(Claim {
        host: row.try_get("host")?,
        token: row.try_get("token")?,
        replaces: row.try_get("replaces")?,
        checked: serde_json::from_str(&checked).unwrap_or_default(),
        checked_at: row.try_get::<Option<i64>, _>("checked_at")?.map(unsecs),
        message: row.try_get("message")?,
    })
}

const COLUMNS: &str = "host, token, replaces, checked::text AS checked, checked_at, message";

/// The tenant's domains, oldest first.
pub async fn claims_of(store: &Store, tenant: &str) -> BridgeResult<Vec<Claim>> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM tenancy_domains WHERE tenant_id = $1 ORDER BY created_at, host"
        )))
        .bind(tenant)
        .fetch_all(&mut *c)
        .await?;
        Ok(rows.iter().map(claim).collect::<Result<Vec<_>, _>>()?)
    })
}

/// The tenant's domain `host`, if it added it.
pub async fn claim_of(store: &Store, tenant: &str, host: &str) -> BridgeResult<Option<Claim>> {
    Ok(claims_of(store, tenant)
        .await?
        .into_iter()
        .find(|claim| claim.host == host))
}

/// Whether `host` is the tenant's live domain, in a transaction scoped to it.
async fn live_in(c: &mut AnyConnection, tenant: &str, host: &str) -> Result<bool, sqlx::Error> {
    let found: Option<String> = sqlx::query_scalar(
        "SELECT host FROM tenancy_hosts WHERE tenant_id = $1 AND host = $2 AND kind = 'custom'",
    )
    .bind(tenant)
    .bind(host)
    .fetch_optional(&mut *c)
    .await?;
    Ok(found.is_some())
}

/// A domain a tenant adds.
#[derive(Debug, Clone, Copy)]
pub struct Adding<'a> {
    pub host: &'a str,
    /// What its TXT record is to hold.
    pub token: &'a str,
    /// The tenant's live domain it takes the place of once it checks out.
    pub replaces: Option<&'a str>,
    /// How many domains the tenant's plan gives; none: no limit.
    pub most: Option<u32>,
}

/// The tenant adds a domain. One it replaces is not counted against its plan. Refused when it
/// holds the domain already (`domain_added`), when it holds as many as its plan gives
/// (`Err(None)`, for the caller to word as the plan's limit), or when too many wait.
pub async fn add(
    store: &Store,
    tenant: &str,
    by: &str,
    adding: Adding<'_>,
    now: u64,
) -> Result<(), Option<BridgeError>> {
    let Adding {
        host,
        token,
        replaces,
        most,
    } = adding;
    let added = transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let held: Vec<(String, Option<String>)> = sqlx::query(
            "SELECT d.host, h.host FROM tenancy_domains d LEFT JOIN tenancy_hosts h
               ON h.host = d.host AND h.tenant_id = d.tenant_id AND h.kind = 'custom'
             WHERE d.tenant_id = $1",
        )
        .bind(tenant)
        .fetch_all(&mut *c)
        .await?
        .iter()
        .map(|row| Ok((row.try_get(0)?, row.try_get(1)?)))
        .collect::<Result<_, sqlx::Error>>()?;
        if held.iter().any(|(held, _)| held == host) {
            return Err(BridgeError::new(
                "domain_added",
                format!("{host} is already on this page: check it, or remove it to start again."),
            )
            .into());
        }
        if let Some(old) = replaces
            && !live_in(c, tenant, old).await?
        {
            return Err(BridgeError::new(
                "invalid_request",
                format!("{old} is not one of this space's live domains, so nothing can take its place."),
            )
            .into());
        }
        let counted = held
            .iter()
            .filter(|(held, _)| Some(held.as_str()) != replaces)
            .count();
        if most.is_some_and(|most| counted >= most as usize) {
            return Ok(false);
        }
        if held.iter().filter(|(_, live)| live.is_none()).count() >= MOST_WAITING {
            return Err(BridgeError::new(
                "domain_waiting",
                format!(
                    "{MOST_WAITING} domains are waiting for their records already: finish or remove one first."
                ),
            )
            .into());
        }
        sqlx::query(
            "INSERT INTO tenancy_domains (tenant_id, host, token, replaces, created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(tenant)
        .bind(host)
        .bind(token)
        .bind(replaces)
        .bind(by)
        .bind(secs(now))
        .execute(&mut *c)
        .await?;
        tenants::record_in(c, tenant, by, "domain.added", host, now).await?;
        Ok(true)
    })
    .map_err(Some)?;
    if added { Ok(()) } else { Err(None) }
}

/// What a check found, kept with the domain.
pub async fn save_check(
    store: &Store,
    tenant: &str,
    host: &str,
    checked: &[Checked],
    message: &str,
    now: u64,
) -> BridgeResult<()> {
    let checked = serde_json::to_string(checked).unwrap_or_else(|_| "[]".into());
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        sqlx::query(
            "UPDATE tenancy_domains SET checked = CAST($3 AS jsonb), checked_at = $4, message = $5
             WHERE tenant_id = $1 AND host = $2",
        )
        .bind(tenant)
        .bind(host)
        .bind(&checked)
        .bind(secs(now))
        .bind(message.chars().take(600).collect::<String>())
        .execute(&mut *c)
        .await?;
        Ok(())
    })
}

/// Both records of the tenant's `host` checked out: it becomes the tenant's `custom` host,
/// taken from another tenant that held it (its proof was this tenant's own token), in place of
/// the domain it replaces. One transaction; each change on the chain it belongs to.
pub async fn make_live(
    store: &Store,
    tenant: &str,
    by: &str,
    host: &str,
    now: u64,
) -> BridgeResult<Made> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let mut made = Made::default();
        if live_in(c, tenant, host).await? {
            return Ok(made);
        }
        let replaces: Option<Option<String>> = sqlx::query_scalar(
            "SELECT replaces FROM tenancy_domains WHERE tenant_id = $1 AND host = $2",
        )
        .bind(tenant)
        .bind(host)
        .fetch_optional(&mut *c)
        .await?;
        let Some(replaces) = replaces else {
            return Err(gone(host).into());
        };
        made.moved_from = sqlx::query_scalar("SELECT devagotchi.release_custom_host($1, $2)")
            .bind(host)
            .bind(tenant)
            .fetch_one(&mut *c)
            .await?;
        sqlx::query(
            "INSERT INTO tenancy_hosts (host, tenant_id, kind, label, suffix, created_at)
             VALUES ($1, $2, $3, NULL, NULL, $4)",
        )
        .bind(host)
        .bind(tenant)
        .bind(HostKind::Custom.as_str())
        .bind(secs(now))
        .execute(&mut *c)
        .await?;
        tenants::record_in(c, tenant, by, "domain.live", host, now).await?;
        if let Some(old) = replaces.filter(|old| old != host) {
            if remove_in(c, tenant, &old).await? {
                tenants::record_in(
                    c,
                    tenant,
                    by,
                    "domain.replaced",
                    &format!("{old} by {host}"),
                    now,
                )
                .await?;
                made.replaced = Some(old);
            }
        }
        if let Some(before) = &made.moved_from {
            // The tenant it left hears of it on its own chain.
            store.scope(c, before).await?;
            tenants::record_in(
                c,
                before,
                by,
                "domain.moved",
                &format!("{host}: proved by another space"),
                now,
            )
            .await?;
            store.scope(c, tenant).await?;
        }
        Ok(made)
    })
}

fn gone(host: &str) -> BridgeError {
    BridgeError::new(
        "domain_not_found",
        format!("{host} is not on this page: add it first."),
    )
}

/// Remove `host` from the tenant (scope set): its claim and its live host. Whether there was one.
async fn remove_in(c: &mut AnyConnection, tenant: &str, host: &str) -> Result<bool, sqlx::Error> {
    let claims = sqlx::query("DELETE FROM tenancy_domains WHERE tenant_id = $1 AND host = $2")
        .bind(tenant)
        .bind(host)
        .execute(&mut *c)
        .await?
        .rows_affected();
    let hosts = sqlx::query(
        "DELETE FROM tenancy_hosts WHERE tenant_id = $1 AND host = $2 AND kind = 'custom'",
    )
    .bind(tenant)
    .bind(host)
    .execute(&mut *c)
    .await?
    .rows_affected();
    // Its sessions end with it.
    sqlx::query("DELETE FROM auth_sessions WHERE tenant_id = $1 AND host = $2")
        .bind(tenant)
        .bind(host)
        .execute(&mut *c)
        .await?;
    Ok(claims + hosts > 0)
}

/// The tenant removes `host`; refused when it has no such domain.
pub async fn remove(
    store: &Store,
    tenant: &str,
    by: &str,
    host: &str,
    now: u64,
) -> BridgeResult<()> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        if !remove_in(c, tenant, host).await? {
            return Err(gone(host).into());
        }
        tenants::record_in(c, tenant, by, "domain.removed", host, now).await?;
        Ok(())
    })
}

/// Every tenant's live domain, across the hub: what the edge may get a certificate for.
pub async fn custom_hosts(store: &Store) -> BridgeResult<Vec<String>> {
    transaction!(store, |c| {
        Ok(sqlx::query_scalar("SELECT devagotchi.custom_hosts()")
            .fetch_all(&mut *c)
            .await?)
    })
}

/// A one-time code that hands `account`'s sign-in to the tenant's domain `host`, for the browser
/// whose hand-off cookie hashes to `state`.
pub async fn mint(
    store: &Store,
    tenant: &str,
    host: &str,
    account: &str,
    state: &str,
    now: u64,
) -> BridgeResult<String> {
    let code = format!("dgh_{}", hex::encode(crate::engine::system::random::<32>()));
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        sqlx::query("DELETE FROM tenancy_handoffs WHERE tenant_id = $1 AND expires_at <= $2")
            .bind(tenant)
            .bind(secs(now))
            .execute(&mut *c)
            .await?;
        sqlx::query(
            "INSERT INTO tenancy_handoffs (hash, tenant_id, host, account, state, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(hash(&code))
        .bind(tenant)
        .bind(host)
        .bind(account)
        .bind(state)
        .bind(secs(now + HANDOFF_SECS))
        .execute(&mut *c)
        .await?;
        Ok(())
    })?;
    Ok(code)
}

/// Spend `code` on the tenant's domain `host`, for the browser whose cookie hashes to `state`:
/// a session for its account, good on `host` only. `None` when the code is unknown, used,
/// expired, for another domain or another browser, or its account is disabled.
pub async fn redeem(
    store: &Store,
    tenant: &str,
    host: &str,
    code: &str,
    state: &str,
    now: u64,
) -> BridgeResult<Option<String>> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let found = sqlx::query(
            "DELETE FROM tenancy_handoffs WHERE hash = $1 AND tenant_id = $2
             RETURNING host, account, state, expires_at",
        )
        .bind(hash(code))
        .bind(tenant)
        .fetch_optional(&mut *c)
        .await?;
        let Some(row) = found else {
            return Ok(None);
        };
        let (for_host, account, for_state, expires): (String, String, String, i64) = (
            row.try_get(0)?,
            row.try_get(1)?,
            row.try_get(2)?,
            row.try_get(3)?,
        );
        if for_host != host || for_state != state || unsecs(expires) <= now {
            return Ok(None);
        }
        let Some(holder) = account_in(c, &account).await? else {
            return Ok(None);
        };
        if holder.disabled_at.is_some() || holder.tenant != tenant {
            return Ok(None);
        }
        let token = sessions::insert_session(
            c,
            tenant,
            &account,
            None,
            crate::engine::system::random::<32>(),
            now,
        )
        .await?;
        sessions::bind_to_host_in(c, &token, host).await?;
        Ok(Some(token))
    })
}
