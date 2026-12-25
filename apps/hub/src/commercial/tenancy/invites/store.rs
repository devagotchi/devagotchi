//! Invites as Postgres keeps them (`tenancy_invites`, `tenancy_invite_uses`, migrations 0071, 0077
//! and 0079): the hub's own rows, not a tenant's, so no row security; only each code's SHA-256. Every
//! change is an event on the home tenant's chain (`invite.made`, `invite.sent`, `invite.revoked`,
//! `invite.used`). An accepted invite's plan, grant and offers are the tenant's own access
//! (`tenancy::access::store`). The statements added for POA&M 316 and 325 are SeaQuery's (ADR 0023
//! point 3).

use devagotchi_contracts::{BridgeError, BridgeResult};
use sea_query::{Alias, Expr, ExprTrait, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row, any::AnyRow};

use super::model::{InviteOffer, InviteState, InviteUse, Invited};
use crate::commercial::tenancy::access::Basis;
use crate::engine::store::{Failed, Store, secs, transaction, unsecs};
use crate::identity::accounts::tenants;

#[derive(Iden)]
enum TenancyInvites {
    Table,
    Id,
    Hash,
    SentVia,
    SentAt,
    OpenedAt,
    CreatedAt,
}

use TenancyInvites as I;

#[derive(Iden)]
enum TenancyInviteUses {
    Table,
    InviteId,
    AccountId,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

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
    /// The one person it is for, the team's note, its offers, how it went out and when its link
    /// was first opened (POA&M 316).
    pub email: Option<String>,
    pub note: String,
    pub offers: Vec<InviteOffer>,
    pub sent_via: Option<String>,
    pub sent_at: Option<u64>,
    pub opened_at: Option<u64>,
    /// The friendly address it proposes for its space, a label (POA&M 322, migration 0079).
    pub address: Option<String>,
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
            email: self.email.clone(),
            offers: self.offers.clone(),
            address: self.address.clone(),
        }
    }
}

const COLUMNS: &str = "id, hint, label, uses_max, uses, expires_at, plan, basis, cohort, \
grant_ends_at, created_by, created_at, revoked_at, email, note, offers, sent_via, sent_at, \
opened_at, address";

/// Offers as kept: a JSON array of [`InviteOffer`]; anything else is a damaged row, said so.
pub(crate) fn offers_of(kept: &str) -> Result<Vec<InviteOffer>, sqlx::Error> {
    serde_json::from_str(kept).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

/// Offers as they are kept.
pub(crate) fn kept_offers(offers: &[InviteOffer]) -> String {
    serde_json::to_string(offers).unwrap_or_else(|_| "[]".into())
}

fn stored_row(row: &AnyRow) -> Result<Stored, sqlx::Error> {
    let count = |value: Option<i32>| value.map(|n| Ord::max(n, 0) as u32);
    Ok(Stored {
        id: row.try_get(0)?,
        hint: row.try_get(1)?,
        label: row.try_get(2)?,
        uses_max: count(row.try_get(3)?),
        uses: Ord::max(row.try_get::<i32, _>(4)?, 0) as u32,
        expires_at: row.try_get::<Option<i64>, _>(5)?.map_or(0, unsecs),
        plan: row.try_get(6)?,
        basis: Basis::parse(&row.try_get::<String, _>(7)?).unwrap_or_default(),
        cohort: row.try_get(8)?,
        grant_ends_at: row.try_get::<Option<i64>, _>(9)?.map(unsecs),
        created_by: row.try_get(10)?,
        created_at: unsecs(row.try_get(11)?),
        revoked_at: row.try_get::<Option<i64>, _>(12)?.map(unsecs),
        email: row.try_get(13)?,
        note: row.try_get(14)?,
        offers: offers_of(&row.try_get::<String, _>(15)?)?,
        sent_via: row.try_get(16)?,
        sent_at: row.try_get::<Option<i64>, _>(17)?.map(unsecs),
        opened_at: row.try_get::<Option<i64>, _>(18)?.map(unsecs),
        address: row.try_get(19)?,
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
        insert_in(store, connection, invite, hash).await
    })
}

/// [`insert`], inside the caller's transaction: adding a customer keeps the invite made for them
/// in the transaction that takes it (POA&M 325). Leaves the transaction scoped to the home tenant.
pub(crate) async fn insert_in(
    store: &Store,
    connection: &mut AnyConnection,
    invite: &Stored,
    hash: &str,
) -> Result<(), Failed> {
    sqlx::query(
        "INSERT INTO tenancy_invites (id, hash, hint, label, uses_max, uses, expires_at, plan,
           basis, cohort, grant_ends_at, created_by, created_at, email, note, offers, address)
         VALUES ($1, $2, $3, $4, $5, 0, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)",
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
    .bind(&invite.email)
    .bind(&invite.note)
    .bind(kept_offers(&invite.offers))
    .bind(&invite.address)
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
    .await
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
            "SELECT invite_id, username, tenant_id, used_at, account_id FROM tenancy_invite_uses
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
                    let tenant: String = one.try_get(2)?;
                    let account: String = one.try_get(4)?;
                    let made = accepted_in(store, connection, &tenant, &account).await?;
                    used.push(InviteUse {
                        username: one.try_get(1)?,
                        tenant,
                        used_at: unsecs(one.try_get(3)?),
                        made,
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

/// The invite `account` took, if any: for a customer staff added, the one made for them, whose
/// note and offers their welcome page shows (POA&M 325). The newest when it took several.
pub async fn taken_by(store: &Store, account: &str) -> BridgeResult<Option<Stored>> {
    use TenancyInviteUses as U;
    transaction!(store, |connection| {
        let used = Query::select()
            .column(U::InviteId)
            .from(U::Table)
            .and_where(Expr::col(U::AccountId).eq(account))
            .to_owned();
        let (sql, values) = Query::select()
            .columns(COLUMNS.split(',').map(|column| Alias::new(column.trim())))
            .from(I::Table)
            .and_where(Expr::col(I::Id).in_subquery(used))
            .order_by(I::CreatedAt, Order::Desc)
            .limit(1)
            .build_sqlx(PostgresQueryBuilder);
        Ok(sqlx::query_with(built(sql), values)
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

/// What accepting an invite left on `tenant` for `account`, read back in a transaction scoped to
/// it (the plan's name is the site's, `service::row`'s to fill): `None` when the space is gone.
async fn accepted_in(
    store: &Store,
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
) -> Result<Option<super::model::InviteAccepted>, sqlx::Error> {
    let Some(space) = tenants::store::tenant_in(connection, tenant).await? else {
        return Ok(None);
    };
    store.scope(connection, tenant).await?;
    let Some((access, home)) =
        crate::commercial::tenancy::access::read_in(connection, tenant).await?
    else {
        return Ok(None);
    };
    let offers = crate::commercial::tenancy::access::store::offers_in(connection, tenant)
        .await?
        .map(|taken| taken.offers)
        .unwrap_or_default();
    let addresses = crate::commercial::tenancy::hosts::store::hosts_in(connection, tenant)
        .await?
        .into_iter()
        .map(|(host, _)| host)
        .collect();
    Ok(Some(super::model::InviteAccepted {
        account: account.to_string(),
        space_made_at: space.created_at,
        home,
        admitted: !access.waiting,
        plan: access.plan,
        plan_name: String::new(),
        basis: access.basis.as_str().to_string(),
        cohort: access.cohort,
        ends_at: access.ends_at,
        offers,
        addresses,
    }))
}

/// Note how invite `id` went out, `email` or `link` (shown to staff to hand over), by `by`: on the
/// home tenant's chain too (`invite.sent`).
pub async fn sent(store: &Store, id: &str, via: &str, by: &str, now: u64) -> BridgeResult<()> {
    transaction!(store, |connection| {
        let (sql, values) = Query::update()
            .table(I::Table)
            .values([(I::SentVia, via.into()), (I::SentAt, secs(now).into())])
            .and_where(Expr::col(I::Id).eq(id))
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        chain_in(
            store,
            connection,
            by,
            "invite.sent",
            &format!("{id}: {via}"),
            now,
        )
        .await
    })
}

/// Note that the invite kept under `hash` was opened at `now`, the first time only.
pub async fn opened(store: &Store, hash: &str, now: u64) -> BridgeResult<()> {
    transaction!(store, |connection| {
        let (sql, values) = Query::update()
            .table(I::Table)
            .values([(I::OpenedAt, secs(now).into())])
            .and_where(Expr::col(I::Hash).eq(hash))
            .and_where(Expr::col(I::OpenedAt).is_null())
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        Ok(())
    })
}
