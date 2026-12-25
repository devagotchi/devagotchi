//! What a tenant's plan lets it hold: setting a tenant's plan and how it holds it (the
//! operator; `model.rs`), the room left on it, and the plan a tenant is on (`site/plans.rs`):
//! a comped plan that has ended reads as the site's default plan.

use std::{collections::BTreeSet, sync::Mutex};

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row};

use super::{Access, Grant, read_in};
use crate::engine::store::{Failed, secs, transaction};
use crate::engine::system::now_secs;
use crate::identity::accounts::*;
use crate::site::{Plan, Site};

impl Accounts {
    /// An operator puts `tenant` on `plan` (a plan the site lists), held as before
    /// (`Basis::Standard`): the tests' way to set a plan; the operator's form sets a grant.
    #[cfg(test)]
    pub async fn set_plan(&self, tenant: &str, plan: &str, operator: &str) -> BridgeResult<()> {
        self.set_grant(tenant, &Grant::standard(plan), operator)
            .await
    }

    /// An operator puts `tenant` on `grant`'s plan, held as it says (comped for a cohort until
    /// a day, say), recorded in its chain and the home tenant's.
    pub async fn set_grant(&self, tenant: &str, grant: &Grant, operator: &str) -> BridgeResult<()> {
        self.known_plan(&grant.plan)?;
        grant.check()?;
        let now = now_secs();
        let plan = grant.line();
        let plan = plan.as_str();
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            let changed = sqlx::query(
                "UPDATE tenancy_access SET plan = $2, basis = $3, cohort = $4, note = $5, ends_at = $6
                 WHERE tenant_id = $1",
            )
            .bind(tenant)
            .bind(&grant.plan)
            .bind(grant.basis.as_str())
            .bind(&grant.cohort)
            .bind(&grant.note)
            .bind(grant.ends_at.map(secs))
            .execute(&mut *connection)
            .await?
            .rows_affected();
            if changed == 0 {
                return Err(
                    BridgeError::new("unknown_tenant", format!("no tenant {tenant} here")).into(),
                );
            }
            tenants::record_in(connection, tenant, operator, "tenant.plan", plan, now).await?;
            // Everyone in the space reads what their plan includes again.
            let people: Vec<String> =
                sqlx::query_scalar("SELECT id FROM auth_accounts WHERE tenant_id = $1")
                    .bind(tenant)
                    .fetch_all(&mut *connection)
                    .await?;
            for person in &people {
                crate::engine::events::store::append_in(
                    connection,
                    tenant,
                    person,
                    &crate::engine::events::service::AccessWhy::Plan.happened(),
                    now,
                )
                .await?;
            }
            let home = tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            tenants::record_in(
                connection,
                &home,
                operator,
                "tenant.plan",
                &format!("{tenant}: {plan}"),
                now,
            )
            .await
        })
    }

    /// Refuse a new AI connection for `tenant` once it has as many live ones (each refresh
    /// family is one) as its plan's `clients`. Inside a transaction scoped to it.
    pub(crate) async fn room_on_the_plan(
        &self,
        connection: &mut AnyConnection,
        tenant: &str,
        now: u64,
    ) -> Result<(), Failed> {
        let Some((access, _)) = read_in(connection, tenant).await? else {
            return Ok(());
        };
        let Some(plan) = self.plan_of(tenant, &access) else {
            return Ok(());
        };
        let crate::site::Cap::AtMost(most) = plan.cap("clients") else {
            return Ok(());
        };
        let live: i64 = sqlx::query(
            "SELECT COUNT(DISTINCT family) FROM oauth_tokens
             WHERE tenant_id = $1 AND kind = 'refresh' AND used_at IS NULL AND expires_at > $2",
        )
        .bind(tenant)
        .bind(secs(now))
        .fetch_one(&mut *connection)
        .await?
        .try_get(0)?;
        let live = usize::try_from(live).unwrap_or(0);
        if live >= most as usize {
            let site = self.site();
            return Err(BridgeError::new(
                devagotchi_contracts::GateRefusal::PlanLimit.code(),
                site.limit_message(&plan, "clients", most, live, &self.public_url),
            )
            .into());
        }
        Ok(())
    }

    pub(super) fn known_plan(&self, plan: &str) -> BridgeResult<()> {
        if self.site().plan(plan).is_none() {
            return Err(BridgeError::new(
                "unknown_plan",
                format!("site.json lists no plan {plan:?}"),
            ));
        }
        Ok(())
    }

    /// The plan `tenant`, kept on `access`, is on as the site is now: its plan, else the
    /// site's default plan (said in the log once per tenant and plan id).
    pub fn plan_of(&self, tenant: &str, access: &Access) -> Option<Plan> {
        plan_for(&self.site(), tenant, access)
    }
}

/// The plan a tenant kept on `access` is on in `site`; a comped plan that has ended is the
/// default plan, and a plan id the site no longer lists is too, said in the log once per
/// tenant and plan id.
pub fn plan_for(site: &Site, tenant: &str, access: &Access) -> Option<Plan> {
    static SAID: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());
    if super::model::ended(access.basis, access.ends_at, now_secs()) {
        return site.default_plan().cloned();
    }
    let (plan, fell_back) = site.plan_for(access.plan.as_deref());
    if fell_back {
        let kept = access.plan.clone().unwrap_or_default();
        let first = SAID
            .lock()
            .map(|mut said| said.insert((tenant.to_string(), kept.clone())))
            .unwrap_or(false);
        if first {
            tracing::warn!(
                target: "hub", "tenant {tenant} is on plan {kept:?}, which site.json no longer lists; holding it to the default plan {:?}",
                plan.map(|plan| plan.id.as_str()).unwrap_or("")
            );
        }
    }
    plan.cloned()
}
