//! A tenant's access as an invite it took leaves it (POA&M 316), through SeaQuery (ADR 0023 point
//! 3): what the invite gives put on the tenant's row (`tenancy_access`, the tenant's own, under
//! row-level security), and the offers it carried kept beside the plan for billing to read
//! (`extensions::HubHandle::offers`). Inside the caller's transaction, scoped to the tenant.

use sea_query::{Expr, ExprTrait, Iden, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use crate::commercial::tenancy::invites::model::{Invited, TenantOffers};
use crate::commercial::tenancy::invites::store::{kept_offers, offers_of};
use crate::engine::store::secs;

#[derive(Iden)]
enum TenancyAccess {
    Table,
    TenantId,
    State,
    AdmittedAt,
    AdmittedBy,
    Plan,
    Basis,
    Cohort,
    EndsAt,
    Note,
    OffersInvite,
    Offers,
}

use TenancyAccess as A;

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// Put `tenant` on what `invited` gives, inside the transaction that spent the invite, scoped to
/// the tenant (an account already here taking an invite to its own address): its plan
/// (`default_plan` when it names none), held standard or comped for its cohort until a day, let in
/// if it waited. Whether the tenant has an access row to change.
pub async fn take_in(
    connection: &mut AnyConnection,
    tenant: &str,
    invited: &Invited,
    default_plan: Option<&str>,
    now: u64,
) -> Result<bool, sqlx::Error> {
    let by = format!("invite {}", invited.id);
    let plan = invited.plan.as_deref().or(default_plan);
    let (sql, values) = Query::update()
        .table(A::Table)
        .values([
            (A::Plan, plan.into()),
            (A::Basis, invited.basis.as_str().into()),
            (A::Cohort, invited.cohort.as_str().into()),
            (A::EndsAt, invited.ends_at.map(secs).into()),
            (A::Note, by.as_str().into()),
        ])
        .and_where(Expr::col(A::TenantId).eq(tenant))
        .build_sqlx(PostgresQueryBuilder);
    let changed = sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?
        .rows_affected();
    let (sql, values) = Query::update()
        .table(A::Table)
        .values([
            (A::State, "admitted".into()),
            (A::AdmittedAt, secs(now).into()),
            (A::AdmittedBy, by.as_str().into()),
        ])
        .and_where(Expr::col(A::TenantId).eq(tenant))
        .and_where(Expr::col(A::State).eq("waiting"))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(&mut *connection)
        .await?;
    Ok(changed == 1)
}

/// Keep the offers invite `invite` carries on `tenant`'s access, inside the transaction that let
/// the tenant take it, scoped to it: what billing reads (`extensions::HubHandle::offers`). An invite
/// with none leaves the tenant's as they were.
pub async fn keep_offers_in(
    connection: &mut AnyConnection,
    tenant: &str,
    invited: &Invited,
) -> Result<(), sqlx::Error> {
    if invited.offers.is_empty() {
        return Ok(());
    }
    let (sql, values) = Query::update()
        .table(A::Table)
        .values([
            (A::OffersInvite, invited.id.as_str().into()),
            (A::Offers, kept_offers(&invited.offers).into()),
        ])
        .and_where(Expr::col(A::TenantId).eq(tenant))
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// The offers `tenant` keeps and the invite they came with, inside a transaction scoped to it;
/// `None` when it took none.
pub async fn offers_in(
    connection: &mut AnyConnection,
    tenant: &str,
) -> Result<Option<TenantOffers>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([A::OffersInvite, A::Offers])
        .from(A::Table)
        .and_where(Expr::col(A::TenantId).eq(tenant))
        .build_sqlx(PostgresQueryBuilder);
    let Some(row) = sqlx::query_with(built(sql), values)
        .fetch_optional(connection)
        .await?
    else {
        return Ok(None);
    };
    let Some(invite) = row.try_get::<Option<String>, _>("offers_invite")? else {
        return Ok(None);
    };
    Ok(Some(TenantOffers {
        invite,
        offers: offers_of(&row.try_get::<String, _>("offers")?)?,
    }))
}
