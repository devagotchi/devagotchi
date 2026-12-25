//! The staff's notes' Postgres: `tenancy_notes` (migration 0080), whose row-level security is the
//! staff's permissions (`devagotchi.authz_can`): every statement here runs in a transaction acting
//! as the staff member who asked (`authz::store::act_as`), so the database itself shows the notes
//! only to staff holding `customers:read`, takes one only from staff holding `customers:manage`
//! writing as themselves, and lets only its author delete it. Each add and delete is a step on the
//! hub's chain (its home tenant's) in the same transaction, never with the note's words. Through
//! SeaQuery (ADR 0023).

use devagotchi_contracts::{BridgeError, BridgeResult};
use sea_query::{Expr, ExprTrait, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::Row as _;

use super::model::NOTES_SHOWN;
use crate::commercial::tenancy::console::customer::store::customer_in;
use crate::engine::store::{Store, secs, transaction, unsecs};
use crate::identity::accounts::tenants;
use crate::identity::authz::store::act_as;

#[derive(Iden)]
enum TenancyNotes {
    Table,
    Id,
    TenantId,
    Author,
    Body,
    CreatedAt,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// One note as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: String,
    pub author: String,
    pub body: String,
    pub created_at: u64,
}

fn unknown_note() -> BridgeError {
    BridgeError::new("unknown_note", "that note is gone: read the page again")
}

/// The notes about `tenant` that `me` may read, the newest first: none at all for an account the
/// staff's permissions do not open them to.
pub async fn list(store: &Store, me: &str, tenant: &str) -> BridgeResult<Vec<Kept>> {
    transaction!(store, |connection| {
        act_as(connection, me).await?;
        let (sql, values) = Query::select()
            .columns([
                TenancyNotes::Id,
                TenancyNotes::Author,
                TenancyNotes::Body,
                TenancyNotes::CreatedAt,
            ])
            .from(TenancyNotes::Table)
            .and_where(Expr::col(TenancyNotes::TenantId).eq(tenant))
            .order_by(TenancyNotes::CreatedAt, Order::Desc)
            .order_by(TenancyNotes::Id, Order::Desc)
            .limit(NOTES_SHOWN)
            .build_sqlx(PostgresQueryBuilder);
        let rows = sqlx::query_with(built(sql), values)
            .fetch_all(&mut *connection)
            .await?;
        let kept = |row: &sqlx::any::AnyRow| -> Result<Kept, sqlx::Error> {
            Ok(Kept {
                id: row.try_get("id")?,
                author: row.try_get("author")?,
                body: row.try_get("body")?,
                created_at: unsecs(row.try_get("created_at")?),
            })
        };
        Ok(rows.iter().map(kept).collect::<Result<Vec<_>, _>>()?)
    })
}

/// Keep note `id` saying `body` about customer `tenant`, by `me`, at `now`; on the hub's chain
/// (`tenant.note_added`). `unknown_tenant` for a space that is no customer's.
pub async fn add(
    store: &Store,
    (me, tenant): (&str, &str),
    id: &str,
    body: &str,
    now: u64,
) -> BridgeResult<()> {
    transaction!(store, |connection| {
        if !customer_in(connection, tenant).await? {
            return Err(
                BridgeError::new("unknown_tenant", "no customer has that space here").into(),
            );
        }
        act_as(connection, me).await?;
        let (sql, values) = Query::insert()
            .into_table(TenancyNotes::Table)
            .columns([
                TenancyNotes::Id,
                TenancyNotes::TenantId,
                TenancyNotes::Author,
                TenancyNotes::Body,
                TenancyNotes::CreatedAt,
            ])
            .values_panic([
                id.into(),
                tenant.into(),
                me.into(),
                body.into(),
                secs(now).into(),
            ])
            .build_sqlx(PostgresQueryBuilder);
        sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?;
        let home = tenants::home_in(connection).await?;
        store.scope(connection, &home).await?;
        let detail = format!("{tenant}: {id}");
        tenants::record_in(connection, &home, me, "tenant.note_added", &detail, now).await
    })
}

/// Delete `me`'s note `id` about `tenant` at `now`; on the hub's chain (`tenant.note_deleted`).
/// `unknown_note` when it is gone, `not_your_note` when someone else wrote it.
pub async fn delete(
    store: &Store,
    (me, tenant): (&str, &str),
    id: &str,
    now: u64,
) -> BridgeResult<()> {
    transaction!(store, |connection| {
        act_as(connection, me).await?;
        let (sql, values) = Query::select()
            .column(TenancyNotes::Author)
            .from(TenancyNotes::Table)
            .and_where(Expr::col(TenancyNotes::Id).eq(id))
            .and_where(Expr::col(TenancyNotes::TenantId).eq(tenant))
            .build_sqlx(PostgresQueryBuilder);
        let author: Option<String> = sqlx::query_with(built(sql), values)
            .fetch_optional(&mut *connection)
            .await?
            .map(|row| row.try_get("author"))
            .transpose()?;
        match author {
            None => return Err(unknown_note().into()),
            Some(author) if author != me => {
                return Err(BridgeError::new(
                    "not_your_note",
                    "only the person who wrote a note deletes it",
                )
                .into());
            }
            Some(_) => {}
        }
        let (sql, values) = Query::delete()
            .from_table(TenancyNotes::Table)
            .and_where(Expr::col(TenancyNotes::Id).eq(id))
            .and_where(Expr::col(TenancyNotes::TenantId).eq(tenant))
            .and_where(Expr::col(TenancyNotes::Author).eq(me))
            .build_sqlx(PostgresQueryBuilder);
        let gone = sqlx::query_with(built(sql), values)
            .execute(&mut *connection)
            .await?
            .rows_affected();
        if gone != 1 {
            return Err(unknown_note().into());
        }
        let home = tenants::home_in(connection).await?;
        store.scope(connection, &home).await?;
        let detail = format!("{tenant}: {id}");
        tenants::record_in(connection, &home, me, "tenant.note_deleted", &detail, now).await
    })
}
