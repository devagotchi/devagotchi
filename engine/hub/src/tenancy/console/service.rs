//! The operator console's rows, made from what the accounts store keeps: pure, so the
//! handlers (`http.rs`) hand it what they read.

use super::model::CustomerRow;
use crate::tenancy::operator::TenantView;

/// One customer as the console lists it.
pub(crate) fn customer_row(view: &TenantView, can_change: bool) -> CustomerRow {
    let access = &view.access;
    CustomerRow {
        tenant: view.tenant.clone(),
        waiting: access.waiting,
        since: if access.waiting {
            access.waiting_since
        } else {
            access.admitted_at
        },
        plan: access.plan.clone(),
        basis: access.basis.as_str().to_string(),
        cohort: access.cohort.clone(),
        note: can_change.then(|| access.note.clone()),
        ends_at: access.ends_at,
        secured: view.secured,
        sign_ins: view
            .sign_ins
            .iter()
            .map(|linked| match &linked.email {
                Some(email) => format!("{} ({email})", linked.provider),
                None => linked.provider.clone(),
            })
            .collect(),
        made_by: view.made_by.clone(),
        last_active: view.last_active,
        clients: u32::try_from(view.clients).unwrap_or(u32::MAX),
        hosts: view.hosts.iter().map(|(host, _)| host.clone()).collect(),
    }
}
