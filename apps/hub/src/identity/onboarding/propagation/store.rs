//! A person's answer to the offer to make the same login on the suite's other products
//! (`auth_propagation`, migration 0071): under the account's tenant's row security, as its
//! passwords are. Recorded only; nothing is sent from here.

use devagotchi_contracts::BridgeResult;

use crate::engine::store::{Lookup, secs, transaction};
use crate::identity::accounts::Accounts;

/// `account`'s answer for `issuer`, `yes` or `no`, if it gave one.
pub async fn answer_of(
    accounts: &Accounts,
    account: &str,
    issuer: &str,
) -> BridgeResult<Option<String>> {
    let store = accounts.store();
    transaction!(store, |connection| {
        let tenant = store
            .tenant_of(connection, Lookup::Account(account))
            .await?;
        store
            .scope(connection, tenant.as_deref().unwrap_or(""))
            .await?;
        Ok(sqlx::query_scalar(
            "SELECT answer FROM auth_propagation WHERE account_id = $1 AND issuer = $2",
        )
        .bind(account)
        .bind(issuer)
        .fetch_optional(&mut *connection)
        .await?)
    })
}

/// Keep `account`'s `answer` for `issuer`, with the fields saying yes would send, replacing an
/// earlier one; on the account's tenant's chain too.
pub async fn keep(
    accounts: &Accounts,
    account: &str,
    issuer: &str,
    answer: &str,
    fields: &[&str],
    now: u64,
) -> BridgeResult<()> {
    let store = accounts.store();
    transaction!(store, |connection| {
        let tenant = store
            .tenant_of(connection, Lookup::Account(account))
            .await?
            .unwrap_or_default();
        store.scope(connection, &tenant).await?;
        sqlx::query(
            "INSERT INTO auth_propagation (tenant_id, account_id, issuer, answer, fields, answered_at)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (account_id, issuer) DO UPDATE SET answer = excluded.answer,
               fields = excluded.fields, answered_at = excluded.answered_at",
        )
        .bind(&tenant)
        .bind(account)
        .bind(issuer)
        .bind(answer)
        .bind(fields.join(","))
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        crate::identity::accounts::tenants::record_in(
            connection,
            &tenant,
            account,
            "account.propagation",
            &format!("{answer}: {issuer}"),
            now,
        )
        .await?;
        Ok(())
    })
}
