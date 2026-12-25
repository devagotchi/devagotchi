//! What the operator page reads about each tenant (increment 64, `tenancy/web/operator.rs`): who is
//! waiting to be let in and who is in, with what an operator needs to decide.
//!
//! Which tenants come from `Store::tenants_in` (their ids in one access state, nothing
//! else); each one is then read in the same transaction scoped to that tenant, as its own
//! requests are, so on Postgres row-level security holds every read to one tenant's rows.
//! The home tenant, the operator's own, is left out.

use devagotchi_contracts::BridgeResult;
use sqlx::{AnyConnection, Row};

use crate::commercial::tenancy::access::{self, Access};
use crate::engine::store::{secs, transaction, unsecs};
use crate::engine::system::now_secs;
use crate::identity::accounts::{identities::Linked, *};

/// One tenant as the operator page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantView {
    pub tenant: String,
    pub access: Access,
    /// Its accounts' ids (on a hosted hub, one).
    pub accounts: Vec<String>,
    /// Whether one of its accounts is secured (a passkey or a linked sign-in).
    pub secured: bool,
    /// The sign-ins linked to it: provider, and the address when it is verified.
    pub sign_ins: Vec<Linked>,
    /// The AI app (or `devagotchi login`) whose connect made it, when one did.
    pub made_by: Option<String>,
    /// The last thing it did that the hub keeps: a page, a token, a step in its chain.
    pub last_active: Option<u64>,
    /// AI apps and terminals connected now (each live refresh-token family).
    pub clients: usize,
    /// Its addresses (`tenancy::hosts`), oldest first: its random name, its username.
    pub hosts: Vec<(String, crate::commercial::tenancy::hosts::HostKind)>,
    /// Who its first account is, as far as they said: their name, username and the email they
    /// sign in with (none for an account made on first connect). For staff who may read
    /// customers (`customers:read`) only: the console leaves it out for anyone else.
    pub person: Person,
    /// When its space was made, and since when it is suspended (Cloud Admin's suspend), if it is.
    pub joined_at: u64,
    pub suspended_at: Option<u64>,
}

/// A space's person, by what their account holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Person {
    pub name: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
}

/// `tenant`'s view, inside a transaction scoped to it.
async fn view_in(
    connection: &mut AnyConnection,
    tenant: &str,
    access: Access,
    now: u64,
) -> Result<TenantView, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, provisional, last_active, name, username FROM auth_accounts
         WHERE tenant_id = $1 ORDER BY created_at, id",
    )
    .bind(tenant)
    .fetch_all(&mut *connection)
    .await?;
    let mut accounts = Vec::new();
    let mut secured = false;
    let mut last_active: Option<u64> = None;
    let mut person = Person::default();
    for row in &rows {
        if accounts.is_empty() {
            person.name = row.try_get::<Option<String>, _>(3)?;
            person.username = row.try_get::<Option<String>, _>(4)?;
        }
        accounts.push(row.try_get::<String, _>(0)?);
        secured |= row.try_get::<i64, _>(1)? == 0;
        last_active = last_active.max(row.try_get::<Option<i64>, _>(2)?.map(unsecs));
    }
    let sign_ins = sqlx::query(
        "SELECT provider, email FROM auth_identities WHERE tenant_id = $1
         ORDER BY created_at, provider, subject",
    )
    .bind(tenant)
    .fetch_all(&mut *connection)
    .await?
    .iter()
    .map(|row| {
        Ok(Linked {
            provider: row.try_get(0)?,
            email: row.try_get(1)?,
        })
    })
    .collect::<Result<Vec<_>, sqlx::Error>>()?;
    let made_by: Option<String> = sqlx::query_scalar(
        "SELECT detail FROM tenancy_events WHERE tenant_id = $1
           AND event IN ('client.connected', 'terminal.connected')
         ORDER BY seq LIMIT 1",
    )
    .bind(tenant)
    .fetch_optional(&mut *connection)
    .await?;
    for sql in [
        "SELECT MAX(last_seen) FROM auth_sessions WHERE tenant_id = $1",
        "SELECT MAX(created_at) FROM oauth_tokens WHERE tenant_id = $1",
        // Its own steps: not the hub's or an operator's about it (`tenant.*`).
        "SELECT MAX(at) FROM tenancy_events WHERE tenant_id = $1 AND event NOT LIKE 'tenant.%'",
    ] {
        let latest: Option<i64> = sqlx::query_scalar(sql)
            .bind(tenant)
            .fetch_one(&mut *connection)
            .await?;
        last_active = last_active.max(latest.map(unsecs));
    }
    let clients: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT family) FROM oauth_tokens
         WHERE tenant_id = $1 AND kind = 'refresh' AND used_at IS NULL AND expires_at > $2",
    )
    .bind(tenant)
    .bind(secs(now))
    .fetch_one(&mut *connection)
    .await?;
    let hosts = crate::commercial::tenancy::hosts::store::hosts_in(connection, tenant).await?;
    // The address its password signs in with; else the account's own, as staff who added the
    // customer typed it before they chose a password (POA&M 325).
    if let Some(first) = accounts.first() {
        person.email = sqlx::query_scalar(
            "SELECT COALESCE((SELECT email FROM auth_passwords WHERE account_id = $1),
               (SELECT email FROM auth_accounts WHERE id = $1))",
        )
        .bind(first)
        .fetch_one(&mut *connection)
        .await?;
    }
    // `tenancy_tenants` is the hub's list of tenants, outside row-level security.
    let space = sqlx::query("SELECT created_at, disabled_at FROM tenancy_tenants WHERE id = $1")
        .bind(tenant)
        .fetch_one(&mut *connection)
        .await?;
    let joined_at = unsecs(space.try_get(0)?);
    let suspended_at = space.try_get::<Option<i64>, _>(1)?.map(unsecs);
    Ok(TenantView {
        tenant: tenant.to_string(),
        access,
        accounts,
        secured,
        sign_ins,
        made_by,
        last_active,
        clients: usize::try_from(clients).unwrap_or(0),
        hosts,
        person,
        joined_at,
        suspended_at,
    })
}

impl Accounts {
    /// The tenants in `state` (`access::WAITING` or `access::ADMITTED`), at most `most`,
    /// as the operator page shows them: the longest waiting first, the latest let in first.
    /// The home tenant is the operator's own and is left out.
    pub async fn tenant_views(&self, state: &str, most: u32) -> BridgeResult<Vec<TenantView>> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            let home = tenants::home_in(connection).await?;
            let ids = self
                .store
                .tenants_in(connection, state, i64::from(most) + 1)
                .await?;
            let mut views = Vec::new();
            for tenant in ids.iter().filter(|id| **id != home).take(most as usize) {
                self.store.scope(connection, tenant).await?;
                if let Some((kept, _)) = access::read_in(connection, tenant).await? {
                    views.push(view_in(connection, tenant, kept, now).await?);
                }
            }
            Ok(views)
        })
    }

    /// One tenant's view, as [`Self::tenant_views`] gives it: `None` for the home tenant (the
    /// operator's own, no customer), a tenant with no access row, and an id no tenant has.
    pub async fn tenant_view(&self, tenant: &str) -> BridgeResult<Option<TenantView>> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            if tenants::home_in(connection).await? == tenant {
                return Ok(None);
            }
            self.store.scope(connection, tenant).await?;
            match access::read_in(connection, tenant).await? {
                Some((kept, _)) => Ok(Some(view_in(connection, tenant, kept, now).await?)),
                None => Ok(None),
            }
        })
    }
}

pub mod http;
pub mod model;
pub mod service;

#[cfg(test)]
mod tests;
