//! The operator's plan form for a tenant let in (increment 362): how it holds its plan
//! (standard, comped for a cohort until a day, or paid; `tenancy/access/model.rs`), the fields
//! that set it, and the grant a posted form asks for (`operator::plan`).

use serde::Deserialize;

use crate::{
    commercial::tenancy::{
        access::{Basis, Grant, model},
        operator::TenantView,
    },
    site::{Ctx, Site},
    ui::web::pages::{self, escape},
};

/// The rest of a let-in tenant's plan form: how it holds the plan, its cohort, when a comped
/// plan ends and why; then, under the form, how it holds it now.
pub(super) fn fields(site: &Site, view: &TenantView) -> (String, String) {
    let copy = &site.messages.operator.grant;
    let access = &view.access;
    let bases: String = Basis::ALL
        .iter()
        .map(|basis| {
            let chosen = if *basis == access.basis {
                " selected"
            } else {
                ""
            };
            let word = escape(copy.word(*basis));
            format!(
                "<option value=\"{}\"{chosen}>{word}</option>",
                basis.as_str()
            )
        })
        .collect();
    let ends = access.ends_at.map(model::date_of).unwrap_or_default();
    let fields = format!(
        " <select name=\"basis\" aria-label=\"{}\">{bases}</select>\
 <input name=\"cohort\" value=\"{}\" size=\"16\" aria-label=\"{}\">\
 <input name=\"ends\" type=\"date\" value=\"{ends}\" aria-label=\"{}\">\
 <input name=\"note\" value=\"{}\" size=\"20\" aria-label=\"{}\">",
        escape(&copy.basis),
        escape(&access.cohort),
        escape(&copy.cohort),
        escape(&copy.ends),
        escape(&access.note),
        escape(&copy.note),
    );
    let ctx = Ctx::new(site)
        .with("cohort", access.cohort.clone())
        .with("ends", ends);
    let now = crate::engine::system::now_secs();
    let held = match access.basis {
        Basis::Comped if model::ended(access.basis, access.ends_at, now) => {
            ctx.plain(&copy.comped_ended)
        }
        Basis::Comped if access.ends_at.is_some() => ctx.plain(&copy.comped_until),
        Basis::Comped => ctx.plain(&copy.comped_open),
        basis => copy.word(basis).to_string(),
    };
    (
        fields,
        format!("<p class=\"meta grant\">{}</p>", escape(&held)),
    )
}

#[derive(Deserialize)]
pub struct PlanChange {
    pub(super) tenant: String,
    plan: String,
    /// How it is held, its cohort, when a comped plan ends (`YYYY-MM-DD`) and why. A form
    /// without them changes the plan alone, held as standard.
    #[serde(default)]
    basis: Option<String>,
    #[serde(default)]
    cohort: String,
    #[serde(default)]
    ends: String,
    #[serde(default)]
    note: String,
}

/// The grant the operator console's plan change asks for (`tenancy/console/`): as [`grant_of`].
pub(crate) fn grant_from(
    set: crate::commercial::tenancy::console::model::PlanSet,
) -> Result<Grant, devagotchi_contracts::BridgeError> {
    grant_of(PlanChange {
        tenant: set.tenant,
        plan: set.plan,
        basis: set.basis,
        cohort: set.cohort,
        ends: set.ends,
        note: set.note,
    })
}

/// The grant a plan form asks for: refused when its basis is not one, or it is comped and its
/// end is not a date. Only a comped plan ends, so the end a row still shows is dropped when the
/// operator moves it to standard or paid.
pub(super) fn grant_of(change: PlanChange) -> Result<Grant, devagotchi_contracts::BridgeError> {
    let invalid = |why: String| devagotchi_contracts::BridgeError::new("invalid_grant", why);
    let basis = change.basis.as_deref().unwrap_or("standard");
    let basis = Basis::parse(basis)
        .ok_or_else(|| invalid(format!("{basis:?} is not standard, comped or paid")))?;
    let ends_at = match change.ends.trim() {
        _ if basis != Basis::Comped => None,
        "" => None,
        date => Some(model::day_start(date).ok_or_else(|| {
            let site = pages::site();
            invalid(
                Ctx::new(&site)
                    .with("ends", date)
                    .plain(&site.messages.operator.grant.bad_date),
            )
        })?),
    };
    Ok(Grant {
        plan: change.plan,
        basis,
        cohort: change.cohort.trim().to_string(),
        note: change.note.trim().to_string(),
        ends_at,
    })
}
