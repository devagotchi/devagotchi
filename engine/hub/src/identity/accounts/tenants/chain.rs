//! A chain event's line in the log, and a test's check that a tenant's event chain is whole.

#[cfg(test)]
use super::*;

/// The line in the hub's log for an event just added to `tenant`'s chain (POA&M 194): `info`,
/// once its transaction commits (`devagotchi_store::after_commit`), with its kind, the tenant,
/// who did it and its place on the chain, and the event's detail, which names what it changed
/// by id. Inside a request the line carries the request's id; the log scrubs any secret or email
/// address from it (`devagotchi_diagnostics::logs::scrub`). A session's opening is logged where
/// every session opens (`sessions::insert_in`), so it is not said twice.
pub(super) fn logged(tenant: &str, actor: &str, event: &str, detail: &str, seq: i64) {
    if event == "session.opened" {
        return;
    }
    let (tenant, actor, kind, detail) = (
        tenant.to_string(),
        actor.to_string(),
        event.to_string(),
        detail.to_string(),
    );
    devagotchi_store::after_commit(move || {
        tracing::info!(
            target: "hub",
            kind = kind.as_str(),
            tenant = tenant.as_str(),
            actor = actor.as_str(),
            seq,
            detail = detail.as_str(),
            "act"
        );
    });
}

#[cfg(test)]
impl Accounts {
    /// Whether `tenant`'s chain is whole: every row's hash is its own, over the row before.
    pub(crate) async fn chain_intact(&self, tenant: &str) -> BridgeResult<bool> {
        let rows = transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            Ok(sqlx::query(
                "SELECT seq, at, actor, event, detail, prev_hash, hash FROM tenancy_events
                 WHERE tenant_id = $1 ORDER BY seq",
            )
            .bind(tenant)
            .fetch_all(&mut *connection)
            .await?)
        })?;
        let mut prev = "0".repeat(64);
        let mut expected = 1i64;
        for row in rows {
            let read = |row: &AnyRow| -> Result<_, sqlx::Error> {
                Ok((
                    row.try_get::<i64, _>(0)?,
                    row.try_get::<i64, _>(1)?,
                    row.try_get::<String, _>(2)?,
                    row.try_get::<String, _>(3)?,
                    row.try_get::<String, _>(4)?,
                    row.try_get::<String, _>(5)?,
                    row.try_get::<String, _>(6)?,
                ))
            };
            let (seq, at, actor, event, detail, prev_hash, hash) =
                read(&row).map_err(store_error)?;
            if seq != expected
                || prev_hash != prev
                || hash != event_hash(&prev, tenant, seq, at, &actor, &event, &detail)
            {
                return Ok(false);
            }
            prev = hash;
            expected += 1;
        }
        Ok(true)
    }
}
