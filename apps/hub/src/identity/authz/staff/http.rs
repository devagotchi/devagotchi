//! The staff screen's typed endpoints (platform-foundations R4, commercial-launch 3.2): everyone
//! who holds a role, each role with who gave it and when it ends; a role given for good or until a
//! day, and taken away. Seeing them is `staff:read`, changing them `staff:manage`, and nobody gives
//! or takes a role that holds a permission they do not (`Authz::covers`). Each staff member keeps
//! their own account and space: a role is held beside it. Listed in `authz::http::ENDPOINTS`.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::HeaderMap,
    response::Response,
    routing::{get, post},
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{
    STAFF_PATH, allowed, answer, can, changing, endpoint, holds, refused,
};
use crate::identity::authz::model::{
    GrantIn, GrantView, Permission, RevokeIn, RoleChoice, StaffAnswer, StaffPerson,
};

/// `authz_staff_get`: everyone who holds a role, with each role and its end. `staff:read`.
pub const AUTHZ_STAFF_GET: Endpoint = endpoint(
    "authz_staff_get",
    HttpMethod::Get,
    "/api/v1/authz/staff",
    None,
    "StaffAnswer",
);
/// `authz_grant`: give a role, for good or until a day. `staff:manage`.
pub const AUTHZ_GRANT: Endpoint = endpoint(
    "authz_grant",
    HttpMethod::Post,
    "/api/v1/authz/grant",
    Some("GrantIn"),
    "StaffAnswer",
);
/// `authz_revoke`: take a role away. `staff:manage`.
pub const AUTHZ_REVOKE: Endpoint = endpoint(
    "authz_revoke",
    HttpMethod::Post,
    "/api/v1/authz/revoke",
    Some("RevokeIn"),
    "StaffAnswer",
);

/// The staff screen as `me` sees it.
async fn staff_view(state: &AppState, me: &Subject) -> Response {
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let accounts = hub.accounts();
    let authz = accounts.authz();
    let (grants, roles) = match (authz.grants().await, authz.roles().await) {
        (Ok(grants), Ok(roles)) => (grants, roles),
        (Err(error), _) | (_, Err(error)) => return refused(&error, STAFF_PATH),
    };
    let name_of = |id: String| async move {
        match accounts.get(&id).await {
            Ok(Some(account)) if !account.name.is_empty() => account.name,
            _ => id,
        }
    };
    let role_name = |id: &str| {
        roles
            .iter()
            .find(|role| role.row.id == id)
            .map_or_else(|| id.to_string(), |role| role.row.name.clone())
    };
    let now = crate::engine::system::now_secs();
    let mut people: Vec<StaffPerson> = Vec::new();
    for grant in grants {
        let expires_at = grant.expires_at.map(crate::engine::store::unsecs);
        let view = GrantView {
            role_name: role_name(&grant.role),
            role: grant.role,
            granted_by: if grant.granted_by == "server" {
                grant.granted_by
            } else {
                name_of(grant.granted_by).await
            },
            granted_at: crate::engine::store::unsecs(grant.granted_at),
            expired: expires_at.is_some_and(|until| until <= now),
            expires_at,
        };
        match people.last_mut() {
            Some(person) if person.account == grant.account => person.grants.push(view),
            _ => people.push(StaffPerson {
                you: grant.account == me.id,
                name: name_of(grant.account.clone()).await,
                account: grant.account,
                grants: vec![view],
            }),
        }
    }
    let mine = holds(state, &me.id);
    answer(StaffAnswer {
        people,
        roles: roles
            .iter()
            .map(|role| RoleChoice {
                id: role.row.id.clone(),
                name: role.row.name.clone(),
                yours: role.permissions.is_subset(&mine),
            })
            .collect(),
        can_change: can(state, &me.id, Permission::StaffManage),
    })
}

/// [`AUTHZ_STAFF_GET`].
pub async fn authz_staff_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match allowed(&state, &headers, Permission::StaffRead).await {
        Ok(me) => staff_view(&state, &me).await,
        Err(refusal) => refusal,
    }
}

/// [`AUTHZ_GRANT`].
pub async fn authz_grant(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<GrantIn>, JsonRejection>,
) -> Response {
    let (me, input, authz) =
        match changing(&state, &headers, Permission::StaffManage, input, STAFF_PATH).await {
            Ok(both) => both,
            Err(refusal) => return refusal,
        };
    let given = match authz.covers(&holds(&state, &me.id), &input.role) {
        Ok(()) => {
            authz
                .grant(&input.account, &input.role, &me.id, input.until)
                .await
        }
        Err(error) => Err(error),
    };
    match given {
        Ok(()) => staff_view(&state, &me).await,
        Err(error) => refused(&error, STAFF_PATH),
    }
}

/// [`AUTHZ_REVOKE`].
pub async fn authz_revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<RevokeIn>, JsonRejection>,
) -> Response {
    let (me, input, authz) =
        match changing(&state, &headers, Permission::StaffManage, input, STAFF_PATH).await {
            Ok(both) => both,
            Err(refusal) => return refusal,
        };
    let taken = match authz.covers(&holds(&state, &me.id), &input.role) {
        Ok(()) => authz.revoke(&input.account, &input.role, &me.id).await,
        Err(error) => Err(error),
    };
    match taken {
        Ok(_) => staff_view(&state, &me).await,
        Err(error) => refused(&error, STAFF_PATH),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(AUTHZ_STAFF_GET.path, get(authz_staff_get))
        .route(AUTHZ_GRANT.path, post(authz_grant))
        .route(AUTHZ_REVOKE.path, post(authz_revoke))
}
