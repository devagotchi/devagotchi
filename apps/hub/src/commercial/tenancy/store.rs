//! Making a customer's tenant (free-edition R4b2, `.ai/commercial/archive/hosting-split.md`): the one
//! door through which a hosted hub makes a tenant for someone new. Every way a stranger gets an
//! account comes here: connecting an AI with no session (`identity::accounts::tenants`,
//! `start_unsecured_at`), and a first sign-in with a provider or a password
//! (`identity::accounts::identities`). The hub's home tenant, which every hub has, is not made
//! here, and an organisation's tenant is the organisations' own (`orgs`). So the solo build cuts
//! hosting here (R4c): with no door, no path makes a second customer tenant.

use sqlx::AnyConnection;

use crate::commercial::tenancy::{access, access::Access};
use crate::engine::store::{Failed, secs};
use crate::identity::accounts::*;

impl Accounts {
    /// A new customer tenant `tenant`, made `how` it came (`first connect`, or the provider
    /// signed in with): its row; then, scoped to it, its random address on the hub's suffixes
    /// (`hosts`), the first event of its chain, and its access as the site's sign-up is now, or
    /// as its invite gives (`access::begin_in`; while sign-up is closed only an invite makes
    /// one). Inside the transaction that makes the person's account, which it leaves scoped to
    /// the new tenant.
    pub(crate) async fn make_tenant_in(
        &self,
        connection: &mut AnyConnection,
        tenant: &str,
        how: &str,
        invited: Option<&crate::commercial::tenancy::invites::model::Invited>,
        now: u64,
    ) -> Result<Access, Failed> {
        sqlx::query("INSERT INTO tenancy_tenants (id, created_at) VALUES ($1, $2)")
            .bind(tenant)
            .bind(secs(now))
            .execute(&mut *connection)
            .await?;
        self.store.scope(connection, tenant).await?;
        let site = self.site();
        // Its random address. A friendly one its invite proposes is given beside it by the sign-up
        // making it, in this transaction, where its plan includes a username address (ADR 0027's
        // `address.kinds`; `tenancy::invites::address`, POA&M 322).
        crate::commercial::tenancy::hosts::store::assign_random_in(
            connection,
            tenant,
            &self.tenancy.domains,
            &site.names,
            now,
        )
        .await?;
        tenants::record_in(connection, tenant, "hub", "tenant.created", how, now).await?;
        let admission = self.admission();
        access::begin_in(
            connection,
            tenant,
            &site,
            admission,
            invited,
            self.counting,
            now,
        )
        .await
    }
}
