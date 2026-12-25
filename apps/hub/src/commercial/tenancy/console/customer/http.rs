//! A customer's page's typed endpoints (`.ai/engine/patterns/api.md`, POA&M 51 and 77), listed with
//! the operator's (`tenancy::operator::http::ENDPOINTS`), one `tenancy` client: Cloud Admin ›
//! Customers › A customer. Each passes the one gate (`crate::identity::authz::http::allowed`) from the hub's
//! own pages: [`TENANCY_CUSTOMER_GET`] everything the page shows, for staff holding
//! `customers:read`; [`TENANCY_SUSPEND`] and [`TENANCY_RESUME`] their space, for staff holding
//! `customers:manage`, each answering the page as it now stands. Their plan is changed with
//! `tenancy_plan_set`, their welcome sent again with `tenancy_welcome_send`.

use std::collections::BTreeMap;

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, BridgeResult, Endpoint, HttpMethod};

use super::model::{
    CUSTOMER_PATH, CustomerAddress, CustomerAnswer, CustomerApp, CustomerMachine, CustomerResume,
    CustomerSuspend, EVENTS_SHOWN,
};
use super::service::{self, Held};
use super::store;
use crate::AppState;
use crate::commercial::tenancy::console::model::PlanChoice;
use crate::commercial::tenancy::console::provision::model::{WELCOME_DAYS, WELCOME_DAYS_DEFAULT};
use crate::commercial::tenancy::invites;
use crate::identity::Subject;
use crate::identity::accounts::{Accounts, valid_account_id};
use crate::identity::authz::http::{allowed, can, refuse};
use crate::identity::authz::model::Permission;

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_reason",
    "unknown_tenant",
    "not_suspendable",
    "own_space",
];

const STAFF_ONLY: Ai = Ai::PersonOnly(
    "the hub's staff: a customer's record, and switching their space off, are a person's, in Cloud Admin",
);

/// `tenancy_customer_get`: everything a customer's page shows. `customers:read`.
pub const TENANCY_CUSTOMER_GET: Endpoint = Endpoint {
    name: "tenancy_customer_get",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/customers/{tenant}",
    input: Some("CustomerQuery"),
    output: "CustomerAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_suspend`: a customer's space suspended: nobody signs in, its addresses answer
/// nothing, nothing runs. `customers:manage`.
pub const TENANCY_SUSPEND: Endpoint = Endpoint {
    name: "tenancy_suspend",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/suspend",
    input: Some("CustomerSuspend"),
    output: "CustomerAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_resume`: a suspended space runs again, as it did. `customers:manage`.
pub const TENANCY_RESUME: Endpoint = Endpoint {
    name: "tenancy_resume",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/resume",
    input: Some("CustomerResume"),
    output: "CustomerAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

fn unknown_tenant() -> BridgeError {
    BridgeError::new("unknown_tenant", "no customer has that space here")
}

/// A refusal of the page's, with its status; the store failing as `unavailable`.
fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_request" | "invalid_reason" => StatusCode::BAD_REQUEST,
        "unknown_tenant" => StatusCode::NOT_FOUND,
        "not_suspendable" | "own_space" => StatusCode::CONFLICT,
        _ => {
            tracing::error!(target: "hub", "a customer's page: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    refuse(status, &error.code, &error.message, CUSTOMER_PATH)
}

/// The names of the accounts among `ids`, by id: who acted on a space's chain.
async fn names_of(
    accounts: &Accounts,
    ids: impl IntoIterator<Item = String>,
) -> BridgeResult<BTreeMap<String, String>> {
    let mut names = BTreeMap::new();
    for id in ids {
        if names.contains_key(&id) || !valid_account_id(&id) {
            continue;
        }
        if let Some(account) = accounts.get(&id).await? {
            names.insert(id, account.name);
        }
    }
    Ok(names)
}

/// What `tenant`'s machines and AI apps are, and what it holds against its plan's limits.
async fn holdings(
    state: &AppState,
    accounts: &Accounts,
    view: &crate::commercial::tenancy::operator::TenantView,
) -> BridgeResult<(Held, Vec<CustomerMachine>, Vec<CustomerApp>)> {
    let links = &state.hub.links;
    let mut held = Held {
        clients: view.clients,
        hosts: view.hosts.iter().map(|(_, kind)| *kind).collect(),
        ..Held::default()
    };
    let (mut machines, mut apps) = (Vec::new(), Vec::new());
    for account in &view.accounts {
        held.projects += state.hub.boards.account_boards(account)?.len();
        held.machines += links.held(account).await?;
        for device in links.owned_by(account).await? {
            if device.revoked_at.is_some() {
                continue;
            }
            machines.push(CustomerMachine {
                name: service::machine_name(&device.name),
                system: links.platform(&device.name),
                online: links.connected(&device.name),
                last_seen: links.last_seen(&device.name),
                joined_at: device.enrolled_at,
                build: links.build(&device.name),
            });
        }
        for app in accounts.app_connections(account).await? {
            apps.push(CustomerApp {
                name: app.name,
                active_at: app.active_at,
                ends_at: app.ends_at,
            });
        }
    }
    Ok((held, machines, apps))
}

/// Everything `tenant`'s page shows `me`: `unknown_tenant` for a space that is no customer's.
pub(crate) async fn customer_of(
    state: &AppState,
    me: &Subject,
    tenant: &str,
) -> BridgeResult<CustomerAnswer> {
    let hub = (state.passkeys.as_ref())
        .ok_or_else(|| BridgeError::new("unavailable", "this hub has no accounts"))?;
    let accounts = hub.accounts();
    let view = accounts
        .tenant_view(tenant)
        .await?
        .ok_or_else(unknown_tenant)?;
    let can_change = can(state, &me.id, Permission::CustomersManage);
    let now = crate::engine::system::now_secs();
    let account = view.accounts.first().cloned();
    let sign_ins = match &account {
        Some(account) => Some(store::sign_ins(accounts.store(), tenant, account, now).await?),
        None => None,
    };
    let site = accounts.site();
    let plan = crate::commercial::tenancy::access::plan_for(&site, tenant, &view.access);
    let (held, machines, apps) = holdings(state, accounts, &view).await?;
    let history = store::plan_history(accounts.store(), tenant).await?;
    let events = accounts.events(tenant, EVENTS_SHOWN).await?;
    let taken = match &account {
        Some(account) => invites::store::taken_by(accounts.store(), account).await?,
        None => None,
    };
    let actors = (history.iter().chain(events.iter()))
        .map(|event| event.actor.clone())
        .chain(taken.iter().map(|invite| invite.created_by.clone()));
    let names = names_of(accounts, actors.collect::<Vec<_>>()).await?;
    let invite = taken.map(|invite| {
        let by = (names.get(&invite.created_by).cloned()).unwrap_or(invite.created_by.clone());
        let address =
            (invite.address.as_deref()).and_then(|label| accounts.invite_address_url(label));
        invites::service::row(&site, &invite, Vec::new(), &by, now, address)
    });
    let notes = super::notes::http::notes_of(accounts, &me.id, tenant).await?;
    let plans = (site.info.plans.iter())
        .map(|plan| PlanChoice {
            id: plan.id.clone(),
            name: crate::site::Ctx::new(&site).plain(&plan.name),
            default: plan.default,
        })
        .collect();
    Ok(CustomerAnswer {
        can_change,
        customer: crate::commercial::tenancy::console::service::customer_row(
            &view, can_change, true,
        ),
        account,
        joined_at: view.joined_at,
        password: sign_ins.as_ref().is_some_and(|signs| signs.password),
        passkeys: sign_ins.as_ref().map_or(0, |signs| signs.passkeys),
        added_directly: sign_ins.as_ref().is_some_and(|signs| signs.welcomed),
        welcome_until: sign_ins.as_ref().and_then(|signs| signs.welcome_until),
        addresses: (view.hosts.iter())
            .map(|(host, kind)| CustomerAddress {
                host: host.clone(),
                kind: kind.as_str().to_string(),
            })
            .collect(),
        plans,
        history: (history.into_iter())
            .map(|event| service::event_row(event, &names))
            .collect(),
        limits: service::limits(plan.as_ref(), &held),
        machines,
        apps,
        invite,
        notes,
        events: (events.into_iter())
            .map(|event| service::event_row(event, &names))
            .collect(),
        mail: hub.mail().available(),
        welcome_days: WELCOME_DAYS.to_vec(),
        welcome_days_default: WELCOME_DAYS_DEFAULT,
    })
}

/// Answer with `tenant`'s page as `me` now sees it.
async fn page(state: &AppState, me: &Subject, tenant: &str) -> Response {
    match customer_of(state, me, tenant).await {
        Ok(answer) => (
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(answer),
        )
            .into_response(),
        Err(error) => refused(&error),
    }
}

/// [`TENANCY_CUSTOMER_GET`].
pub async fn tenancy_customer_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant): Path<String>,
) -> Response {
    match allowed(&state, &headers, Permission::CustomersRead).await {
        Ok(me) => page(&state, &me, &tenant).await,
        Err(refusal) => refusal,
    }
}

/// The staff member behind a suspension's change and their input, or the refusal; never their own
/// space.
async fn changing<T>(
    state: &AppState,
    headers: &HeaderMap,
    input: Result<Json<T>, JsonRejection>,
    tenant: impl Fn(&T) -> &str,
) -> Result<(Subject, T), Response> {
    let me = allowed(state, headers, Permission::CustomersManage).await?;
    let Json(input) = input.map_err(|rejection| {
        refused(&BridgeError::new("invalid_request", rejection.body_text()))
    })?;
    if me.tenant.as_deref() == Some(tenant(&input)) {
        return Err(refused(&BridgeError::new(
            "own_space",
            "your own space is not suspended from here: another staff member does that",
        )));
    }
    if state.passkeys.is_none() {
        return Err(crate::ui::web::routes::unavailable());
    }
    Ok((me, input))
}

/// [`TENANCY_SUSPEND`].
pub async fn tenancy_suspend(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<CustomerSuspend>, JsonRejection>,
) -> Response {
    let (me, input) = match changing(&state, &headers, input, |input| &input.tenant).await {
        Ok(changing) => changing,
        Err(refusal) => return refusal,
    };
    let reason = match service::reason(&input.reason) {
        Ok(reason) => reason,
        Err(error) => return refused(&error),
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let now = crate::engine::system::now_secs();
    let store = hub.accounts().store();
    if let Err(error) = store::suspend(store, &input.tenant, &me.id, &reason, now).await {
        return refused(&error);
    }
    page(&state, &me, &input.tenant).await
}

/// [`TENANCY_RESUME`].
pub async fn tenancy_resume(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<CustomerResume>, JsonRejection>,
) -> Response {
    let (me, input) = match changing(&state, &headers, input, |input| &input.tenant).await {
        Ok(changing) => changing,
        Err(refusal) => return refusal,
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let now = crate::engine::system::now_secs();
    let store = hub.accounts().store();
    if let Err(error) = store::resume(store, &input.tenant, &me.id, now).await {
        return refused(&error);
    }
    page(&state, &me, &input.tenant).await
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(TENANCY_CUSTOMER_GET.path, get(tenancy_customer_get))
        .route(TENANCY_SUSPEND.path, post(tenancy_suspend))
        .route(TENANCY_RESUME.path, post(tenancy_resume))
        .merge(super::notes::http::routes())
}
