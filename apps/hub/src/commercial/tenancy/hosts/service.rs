//! A person taking a username for their tenant's address, where their plan gives one: the plan
//! is the site's, or a hosted edition's (`crate::commercial::extensions::PlanPolicy`, key `usernames`).

use devagotchi_contracts::{BridgeError, BridgeResult};

use crate::{clients::mcp::Hub, engine::store::Store, identity::Subject};

impl Hub {
    /// Where the plans are, when `subject`'s plan gives no username (`usernames` is `0`); `None`
    /// when it may take one. A plan that leaves `usernames` out gives one, as a hub with no
    /// plans does.
    pub(crate) fn username_plans(&self, subject: &Subject) -> Option<String> {
        match self.plan_cap(subject, "usernames") {
            Some((_, cap)) if !super::model::username_included(cap) => {
                Some(self.config.site().plans_url(&self.config.public_url))
            }
            _ => None,
        }
    }

    /// `subject` takes `label` on `suffix` as its tenant's username (`store::take_username`),
    /// when this hub gives addresses and its plan gives a username.
    pub(crate) async fn take_username(
        &self,
        store: &Store,
        subject: &Subject,
        label: &str,
        suffix: &str,
    ) -> BridgeResult<String> {
        let domains = &self.config.tenancy.domains;
        let tenant = subject
            .tenant
            .as_deref()
            .filter(|_| self.config.multi_tenant() && !domains.is_empty())
            .ok_or_else(|| BridgeError::new("no_addresses", "this hub gives no addresses"))?;
        let site = self.config.site();
        if let Some(plans) = self.username_plans(subject) {
            let refusal = crate::site::Ctx::new(&site)
                .with("plans", plans)
                .plain(&site.messages.address.paid);
            return Err(BridgeError::new(
                devagotchi_contracts::GateRefusal::PlanLimit.code(),
                refusal,
            ));
        }
        super::store::take_username(
            store,
            tenant,
            label,
            suffix,
            domains,
            &site.names,
            crate::engine::system::now_secs(),
        )
        .await
    }
}
