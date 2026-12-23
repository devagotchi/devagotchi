//! Invites as Postgres keeps them (`tenancy_invites`, `tenancy_invite_uses`, migration 0071): the
//! hub's own rows, not a tenant's, so no row security; only each code's SHA-256. Every change is an
//! event on the home tenant's chain (`invite.made`, `invite.revoked`, `invite.used`).

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row, any::AnyRow};

use super::model::{InviteState, InviteUse, Invited};
use crate::identity::accounts::tenants;
use crate::store::{Failed, Store, secs, transaction, unsecs};
use crate::tenancy::access::Basis;

/// One invite as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub id: String,
    pub hint: String,
    pub label: String,
    pub uses_max: Option<u32>,
    pub uses: u32,
    pub expires_at: u64,
    pub plan: Option<String>,
    pub basis: Basis,
    pub cohort: String,
    pub grant_ends_at: Option<u64>,
    pub created_by: String,
    pub created_at: u64,
    pub revoked_at: Option<u64>,
}

impl Stored {
    /// Where it stands at `now`.
    pub fn state(&self, now: u64) -> InviteState {
        if self.revoked_at.is_some() {
            InviteState::Revoked
        } else if self.uses_max.is_some_and(|most| self.uses >= most) {
            InviteState::UsedUp
        } else if self.expires_at <= now {
            InviteState::Expired
        } else {
            InviteState::Live
        }
    }

    /// What it gives its holder.
    pub fn invited(&self) -> Invited {
        Invited {
            id: self.id.clone(),
            plan: self.plan.clone(),
            basis: self.basis,
            cohort: self.cohort.clone(),
            ends_at: self.grant_ends_at,
        }
    }
}

const COLUMNS: &str = "id, hint, label, uses_max, uses, expires_at, plan, basis, cohort, \
grant_ends_at, created_by, created_at, revoked_at";

fn stored_row(row: &AnyRow) -> Result<Stored, sqlx::Error> {
    let count = |value: Option<i32>| value.map(|n| n.max(0) as u32);
    Ok(Stored {
        id: row.try_get(0)?,
        hint: row.try_get(1)?,
        label: row.try_get(2)?,
        uses_max: count(row.try_get(3)?),
        uses: row.try_get::<i32, _>(4)?.max(0) as u32,
        expires_at: row.try_get::<Option<i64>, _>(5)?.map_or(0, unsecs),
        plan: row.try_get(6)?,
        basis: Basis::parse(&row.try_get::<String, _>(7)?).unwrap_or_default(),
        cohort: row.try_get(8)?,
        grant_ends_at: row.try_get::<Option<i64>, _>(9)?.map(unsecs),
        created_by: row.try_get(10)?,
        created_at: unsecs(row.try_get(11)?),
        revoked_at: row.try_get::<Option<i64>, _>(12)?.map(unsecs),
    })
}

/// Record `event` on the home tenant's chain, by `actor`.
async fn chain_in(
    store: &Store,
    connection: &mut AnyConnection,
    actor: &str,
    event: &str,
    detail: &str,
    now: u64,
) -> Result<(), Failed> {
    let home = tenants::home_in(connection).await?;
    store.scope(connection, &home).await?;
    tenants::record_in(connection, &home, actor, event, detail, now).await
}

/// Keep a new invite under `hash`, and record it.
pub async fn insert(store: &Store, invite: &Stored, hash: &str) -> BridgeResult<()> {
    transaction!(store, |connection| {
        sqlx::query(
            "INSERT INTO tenancy_invites (id, hash, hint, label, uses_max, uses, expires_at, plan,
               basis, cohort, grant_ends_at, created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, 0, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(&invite.id)
        .bind(hash)
        .bind(&invite.hint)
        .bind(&invite.label)
        .bind(
            invite
                .uses_max
                .map(|n| i32::try_from(n).unwrap_or(i32::MAX)),
        )
        .bind(secs(invite.expires_at))
        .bind(&invite.plan)
        .bind(invite.basis.as_str())
        .bind(&invite.cohort)
        .bind(invite.grant_ends_at.map(secs))
        .bind(&invite.created_by)
        .bind(secs(invite.created_at))
        .execute(&mut *connection)
        .await?;
        chain_in(
            store,
            connection,
            &invite.created_by,
            "invite.made",
            &invite.id,
            invite.created_at,
        )
        .await?;
        Ok(())
    })
}

/// Every invite, newest first, each with who used it, newest first.
pub async fn list(store: &Store) -> BridgeResult<Vec<(Stored, Vec<InviteUse>)>> {
    transaction!(store, |connection| {
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM tenancy_invites ORDER BY created_at DESC, id"
        )))
        .fetch_all(&mut *connection)
        .await?;
        let uses = sqlx::query(
            "SELECT invite_id, username, tenant_id, used_at FROM tenancy_invite_uses
             ORDER BY used_at DESC, account_id",
        )
        .fetch_all(&mut *connection)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for row in &rows {
            let invite = stored_row(row)?;
            let mut used = Vec::new();
            for one in &uses {
                if one.try_get::<String, _>(0)? == invite.id {
                    used.push(InviteUse {
                        username: one.try_get(1)?,
                        tenant: one.try_get(2)?,
                        used_at: unsecs(one.try_get(3)?),
                    });
                }
            }
            out.push((invite, used));
        }
        Ok(out)
    })
}

/// The invite kept under `hash`, if any.
pub async fn find(store: &Store, hash: &str) -> BridgeResult<Option<Stored>> {
    transaction!(store, |connection| {
        Ok(sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM tenancy_invites WHERE hash = $1"
        )))
        .bind(hash)
        .fetch_optional(&mut *connection)
        .await?
        .as_ref()
        .map(stored_row)
        .transpose()?)
    })
}

/// End invite `id` now, by `by`: whether it was live until now (a spent or revoked one stays
/// as it was).
pub async fn revoke(store: &Store, id: &str, by: &str, now: u64) -> BridgeResult<bool> {
    transaction!(store, |connection| {
        let ended = sqlx::query(
            "UPDATE tenancy_invites SET revoked_at = $1, revoked_by = $2
             WHERE id = $3 AND revoked_at IS NULL",
        )
        .bind(secs(now))
        .bind(by)
        .bind(id)
        .execute(&mut *connection)
        .await?
        .rows_affected()
            > 0;
        if ended {
            chain_in(store, connection, by, "invite.revoked", id, now).await?;
        }
        Ok(ended)
    })
}

fn not_live() -> BridgeError {
    BridgeError::new(
        "invite_invalid",
        "that invite code is not one this service made, or it was used up, expired or revoked",
    )
}

/// Spend one use of the live invite kept under `hash`, inside the sign-up's transaction: what it
/// gives, or `invite_invalid` for a code that is unknown, used up, expired or revoked. The row is
/// locked until the transaction ends, so its last use goes to one person.
pub async fn redeem_in(
    connection: &mut AnyConnection,
    hash: &str,
    now: u64,
) -> Result<Invited, Failed> {
    let found = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM tenancy_invites WHERE hash = $1 FOR UPDATE"
    )))
    .bind(hash)
    .fetch_optional(&mut *connection)
    .await?
    .as_ref()
    .map(stored_row)
    .transpose()?;
    let Some(invite) = found.filter(|invite| invite.state(now) == InviteState::Live) else {
        return Err(not_live().into());
    };
    sqlx::query("UPDATE tenancy_invites SET uses = uses + 1 WHERE id = $1")
        .bind(&invite.id)
        .execute(&mut *connection)
        .await?;
    Ok(invite.invited())
}

/// Record that `account` (of `tenant`, signing up as `username`) used invite `id`, inside the
/// sign-up's transaction, on its chain too. Leaves the transaction scoped to the home tenant.
pub async fn note_use_in(
    store: &Store,
    connection: &mut AnyConnection,
    id: &str,
    account: &str,
    tenant: &str,
    username: &str,
    now: u64,
) -> Result<(), Failed> {
    sqlx::query(
        "INSERT INTO tenancy_invite_uses (invite_id, account_id, tenant_id, username, used_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(account)
    .bind(tenant)
    .bind(username)
    .bind(secs(now))
    .execute(&mut *connection)
    .await?;
    chain_in(
        store,
        connection,
        account,
        "invite.used",
        &format!("{id}: {tenant}"),
        now,
    )
    .await
}
