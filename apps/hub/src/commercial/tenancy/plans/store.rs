//! `tenancy_plans`: the operator's plans, read at start and after each save, written whole.

use devagotchi_contracts::{BridgeError, BridgeResult};

use crate::engine::store::{secs, transaction};
use crate::identity::accounts::{Accounts, tenants};
use crate::site::Plan;

impl Accounts {
    /// The plans an operator saved, in order; `None` while none are (the site file's then).
    pub async fn stored_plans(&self) -> BridgeResult<Option<Vec<Plan>>> {
        let rows: Vec<String> = transaction!(&self.store, |connection| {
            Ok(
                sqlx::query_scalar("SELECT plan::text FROM tenancy_plans ORDER BY position, id")
                    .fetch_all(&mut *connection)
                    .await?,
            )
        })?;
        if rows.is_empty() {
            return Ok(None);
        }
        rows.iter()
            .map(|text| {
                serde_json::from_str::<Plan>(text).map_err(|error| {
                    BridgeError::new(
                        "account_store",
                        format!("a saved plan does not read: {error}"),
                    )
                })
            })
            .collect::<BridgeResult<Vec<_>>>()
            .map(Some)
    }

    /// `plans`, in this order, as the hub's plans from now on, by operator `by`: checked as the
    /// site's are (`check_plans`), all of them or none, on the home tenant's chain.
    pub async fn save_plans(&self, by: &str, plans: &[Plan]) -> BridgeResult<()> {
        crate::site::plans::check_plans(plans)
            .map_err(|why| BridgeError::new("invalid_grant", why.replacen("site.json ", "", 1)))?;
        if plans.is_empty() {
            return Err(BridgeError::new("invalid_grant", "keep at least one plan"));
        }
        let bodies = plans
            .iter()
            .map(serde_json::to_string)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| BridgeError::new("account_store", error.to_string()))?;
        let ids = plans
            .iter()
            .map(|plan| plan.id.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let now = crate::engine::system::now_secs();
        let home = self.home_tenant().await?;
        transaction!(&self.store, |connection| {
            sqlx::query("DELETE FROM tenancy_plans")
                .execute(&mut *connection)
                .await?;
            for (position, (plan, body)) in plans.iter().zip(&bodies).enumerate() {
                sqlx::query(
                    "INSERT INTO tenancy_plans (id, position, plan, updated_at, updated_by)
                     VALUES ($1, $2, $3::jsonb, $4, $5)",
                )
                .bind(&plan.id)
                .bind(position as i32)
                .bind(body)
                .bind(secs(now))
                .bind(by)
                .execute(&mut *connection)
                .await?;
            }
            self.store.scope(connection, &home).await?;
            tenants::record_in(connection, &home, by, "plans.saved", &ids, now).await?;
            Ok(())
        })
    }
}

/// The plans an operator keeps on the console, over the site file's, when the hub starts.
pub(crate) async fn apply_saved(
    config: &crate::engine::config::HubConfig,
    accounts: &Accounts,
) -> BridgeResult<()> {
    if let Some(plans) = accounts.stored_plans().await? {
        config.site_cell().set_plans(Some(plans));
    }
    Ok(())
}
