//! The sign-up fields' decisions (`mod.rs`): the one rule every path reads ([`Accounts::fields_for`]:
//! sign-up, the profile gate, the welcome and profile pages, Add a customer and the claim), which
//! kind of account an account is, the table Cloud Admin shows, and a change checked, kept and put
//! on the home tenant's chain in one transaction. The rows are `store.rs`'s.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{
    AccountField, AccountKind, CHANGED_EVENT, CHANGES_MAX, FieldAsks, FieldCell, FieldChange,
    FieldsRow, Kept, detail_of, kept_of, locked, locked_refusal, resolve,
};
use super::store;
use crate::engine::store::{secs, transaction};
use crate::engine::system::now_secs;
use crate::identity::accounts::{Account, Accounts, tenants};

/// What an account is, for the fields it is asked: its kind, the plan whose customers it is among
/// (`None`: no plan's row applies), and the age its age attestation is held to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileKind {
    pub kind: AccountKind,
    pub plan: Option<String>,
    pub age: u8,
}

impl Accounts {
    /// Every cell staff set.
    pub async fn field_cells(&self) -> BridgeResult<Vec<Kept>> {
        transaction!(&self.store, |connection| {
            Ok(store::all_in(connection).await?)
        })
    }

    /// The one rule: what an account of `kind` is asked, on `plan` for a customer (`None`: only
    /// what every customer is asked), as the code declares it under what staff set.
    pub async fn fields_for(
        &self,
        kind: AccountKind,
        plan: Option<&str>,
    ) -> BridgeResult<FieldAsks> {
        Ok(resolve(&self.field_cells().await?, kind, plan))
    }

    /// What a customer signing up to `plan` is asked (`None`: the site's default plan, as
    /// [`Accounts::age_for_plan`] reads it).
    pub async fn customer_fields(&self, plan: Option<&str>) -> BridgeResult<FieldAsks> {
        let plan = self.plan_or_default(plan);
        self.fields_for(AccountKind::Customer, plan.as_deref())
            .await
    }

    /// `plan`, or the site's default plan's id when none is named.
    pub(crate) fn plan_or_default(&self, plan: Option<&str>) -> Option<String> {
        match plan {
            Some(id) => Some(id.to_string()),
            None => self.site().default_plan().map(|plan| plan.id.clone()),
        }
    }

    /// What `account` is: staff for the hub's owner and anyone holding a staff role, held to 18;
    /// the home tenant's other people every customer's rule, held to 18; a customer on their space's
    /// plan (the site's default when it names none), held to that plan's age.
    pub async fn profile_kind(&self, account: &Account) -> BridgeResult<ProfileKind> {
        use crate::identity::accounts::signup::model::ADULT_AGE;
        if account.owner || self.authz().on_staff(true, false, &account.id) {
            return Ok(ProfileKind {
                kind: AccountKind::Staff,
                plan: None,
                age: ADULT_AGE,
            });
        }
        let home = self.home_tenant().await?;
        if account.tenant == home || account.tenant.is_empty() {
            return Ok(ProfileKind {
                kind: AccountKind::Customer,
                plan: None,
                age: ADULT_AGE,
            });
        }
        let plan = self
            .account_access(&account.id)
            .await?
            .and_then(|access| access.plan);
        Ok(ProfileKind {
            kind: AccountKind::Customer,
            age: self.age_for_plan(plan.as_deref()),
            plan: self.plan_or_default(plan.as_deref()),
        })
    }

    /// What `account` is asked at its profile gate and on its profile page.
    pub async fn fields_of_account(&self, account: &Account) -> BridgeResult<FieldAsks> {
        let kind = self.profile_kind(account).await?;
        self.fields_for(kind.kind, kind.plan.as_deref()).await
    }

    /// The table Cloud Admin shows: every customer, the customers of each of the site's plans,
    /// staff; each cell as set, as in force and why it is locked.
    pub async fn fields_table(&self) -> BridgeResult<Vec<FieldsRow>> {
        let kept = self.field_cells().await?;
        let site = self.site();
        let plain = crate::site::Ctx::new(&site);
        let row = |kind: AccountKind, plan: Option<(&str, String)>, age: u8| FieldsRow {
            kind,
            cells: AccountField::ALL
                .into_iter()
                .map(|field| {
                    let id = plan.as_ref().map(|(id, _)| *id);
                    FieldCell {
                        field,
                        ask: kept_of(&kept, kind, id, field).or_else(|| {
                            id.is_none().then(|| FieldAsks::default_for(kind).of(field))
                        }),
                        asks: resolve(&kept, kind, id).of(field),
                        locked: locked(kind, field).map(|(_, why)| why),
                    }
                })
                .collect(),
            plan: plan.as_ref().map(|(id, _)| id.to_string()),
            plan_name: plan.map(|(_, name)| name),
            age,
        };
        let mut rows = vec![row(AccountKind::Customer, None, self.age_for_plan(None))];
        for plan in &site.info.plans {
            let name = plain.plain(&plan.name);
            let age = self.age_for_plan(Some(&plan.id));
            rows.push(row(AccountKind::Customer, Some((&plan.id, name)), age));
        }
        rows.push(row(
            AccountKind::Staff,
            None,
            crate::identity::accounts::signup::model::ADULT_AGE,
        ));
        Ok(rows)
    }

    /// Keep `changes` as staff member `by` set them, all or none: each checked (a locked field is
    /// refused `field_locked`, a plan the site does not offer `unknown_plan`, anything else not
    /// understood `invalid_request`), each that changes something kept and on the home tenant's
    /// chain (`identity.fields_changed`, who and what). A base row's cell set to the code's own
    /// default, or a plan's put back, is cleared, so only what staff changed is kept. How many
    /// changed.
    pub async fn set_fields(&self, by: &str, changes: &[FieldChange]) -> BridgeResult<usize> {
        self.check_changes(changes)?;
        let now = now_secs();
        let home = self.home_tenant().await?;
        transaction!(&self.store, |connection| {
            let kept = store::all_in(connection).await?;
            let mut done = Vec::new();
            for change in changes {
                let plan = change.plan.as_deref();
                let before = kept_of(&kept, change.kind, plan, change.field);
                // A base row asks the code's own default when nothing is kept for it.
                let default = plan
                    .is_none()
                    .then(|| FieldAsks::default_for(change.kind).of(change.field));
                let ask = change.ask.filter(|ask| Some(*ask) != default);
                if before == ask {
                    continue;
                }
                match ask {
                    Some(ask) => {
                        let cell = Kept {
                            kind: change.kind,
                            plan: change.plan.clone(),
                            field: change.field,
                            ask,
                        };
                        store::put_in(connection, &cell, by, secs(now)).await?;
                    }
                    None => store::clear_in(connection, change.kind, plan, change.field).await?,
                }
                done.push(change);
            }
            self.store.scope(connection, &home).await?;
            for change in &done {
                let detail = detail_of(change);
                tenants::record_in(connection, &home, by, CHANGED_EVENT, &detail, now).await?;
            }
            Ok(done.len())
        })
    }

    /// Each change in `changes` checked before anything is written.
    fn check_changes(&self, changes: &[FieldChange]) -> BridgeResult<()> {
        let invalid = |why: &str| Err(BridgeError::new("invalid_request", why));
        if changes.len() > CHANGES_MAX {
            return invalid("Too many changes at once. Nothing was changed.");
        }
        let site = self.site();
        let mut seen = std::collections::BTreeSet::new();
        for change in changes {
            if !seen.insert((change.kind, change.plan.clone(), change.field)) {
                return invalid("Each field is changed once per row. Nothing was changed.");
            }
            if let Some((_, why)) = locked(change.kind, change.field) {
                return Err(locked_refusal(change.field, why));
            }
            match (&change.plan, change.kind) {
                (Some(_), AccountKind::Staff) => {
                    return invalid(
                        "Staff are on no plan: their fields are one row. Nothing was changed.",
                    );
                }
                (Some(plan), AccountKind::Customer) if site.plan(plan).is_none() => {
                    return Err(BridgeError::new(
                        "unknown_plan",
                        format!("The site offers no plan {plan:?}. Nothing was changed."),
                    ));
                }
                (None, _) if change.ask.is_none() => {
                    return invalid(
                        "Say Required, Asked or Not asked for each field. Nothing was changed.",
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }
}
