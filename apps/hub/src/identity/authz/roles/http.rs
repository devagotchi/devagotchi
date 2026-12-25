//! The roles screen's typed endpoints (platform-foundations R4; `.ai/engine/patterns/api.md`): every
//! role, built in and the service's own, with its permissions in plain words by area; a role of
//! the service's own made, changed, or deleted once nobody holds it. Seeing them is `staff:read`,
//! changing them `roles:manage`, and nobody makes or changes a role past their own permissions
//! (`Authz`). Listed in `authz::http::ENDPOINTS`.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::HeaderMap,
    response::Response,
    routing::{get, post},
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::model::{
    AreaView, PermissionView, RoleDelete, RoleEdit, RoleMake, RoleView, RolesAnswer,
};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{
    ROLES_PATH, allowed, answer, can, changing, endpoint, holds, names, refused,
};
use crate::identity::authz::model::{Area, Permission};

/// `authz_roles_get`: every role and its permissions, and the permissions by area. `staff:read`.
pub const AUTHZ_ROLES_GET: Endpoint = endpoint(
    "authz_roles_get",
    HttpMethod::Get,
    "/api/v1/authz/roles",
    None,
    "RolesAnswer",
);
/// `authz_role_make`: a role of the service's own. `roles:manage`.
pub const AUTHZ_ROLE_MAKE: Endpoint = endpoint(
    "authz_role_make",
    HttpMethod::Post,
    "/api/v1/authz/roles/make",
    Some("RoleMake"),
    "RolesAnswer",
);
/// `authz_role_edit`: rename one, or change its permissions. `roles:manage`.
pub const AUTHZ_ROLE_EDIT: Endpoint = endpoint(
    "authz_role_edit",
    HttpMethod::Post,
    "/api/v1/authz/roles/edit",
    Some("RoleEdit"),
    "RolesAnswer",
);
/// `authz_role_delete`: delete one nobody holds. `roles:manage`.
pub const AUTHZ_ROLE_DELETE: Endpoint = endpoint(
    "authz_role_delete",
    HttpMethod::Post,
    "/api/v1/authz/roles/delete",
    Some("RoleDelete"),
    "RolesAnswer",
);
/// The roles screen as `me` sees it.
async fn roles_view(state: &AppState, me: &Subject) -> Response {
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let roles = match hub.accounts().authz().roles().await {
        Ok(roles) => roles,
        Err(error) => return refused(&error, ROLES_PATH),
    };
    let areas = Area::ALL
        .into_iter()
        .map(|area| AreaView {
            id: area.id().to_string(),
            label: area.label().to_string(),
            permissions: Permission::ALL
                .into_iter()
                .filter(|permission| permission.area() == area)
                .map(|permission| PermissionView {
                    id: permission.as_str().to_string(),
                    label: permission.label().to_string(),
                    offered: permission.offered(),
                })
                .collect(),
        })
        .collect();
    answer(RolesAnswer {
        roles: roles
            .into_iter()
            .map(|role| RoleView {
                permissions: names(&role.permissions),
                id: role.row.id,
                name: role.row.name,
                description: role.row.description,
                builtin: role.row.builtin,
                holders: role.holders,
            })
            .collect(),
        areas,
        can_change: can(state, &me.id, Permission::RolesManage),
        yours: names(&holds(state, &me.id)),
    })
}

/// [`AUTHZ_ROLES_GET`].
pub async fn authz_roles_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match allowed(&state, &headers, Permission::StaffRead).await {
        Ok(me) => roles_view(&state, &me).await,
        Err(refusal) => refusal,
    }
}

/// [`AUTHZ_ROLE_MAKE`].
pub async fn authz_role_make(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<RoleMake>, JsonRejection>,
) -> Response {
    let (me, input, authz) =
        match changing(&state, &headers, Permission::RolesManage, input, ROLES_PATH).await {
            Ok(both) => both,
            Err(refusal) => return refusal,
        };
    let mine = holds(&state, &me.id);
    let made = authz
        .make_role(
            &me.id,
            &mine,
            &input.name,
            &input.description,
            &input.permissions,
        )
        .await;
    match made {
        Ok(_) => roles_view(&state, &me).await,
        Err(error) => refused(&error, ROLES_PATH),
    }
}

/// [`AUTHZ_ROLE_EDIT`].
pub async fn authz_role_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<RoleEdit>, JsonRejection>,
) -> Response {
    let (me, input, authz) =
        match changing(&state, &headers, Permission::RolesManage, input, ROLES_PATH).await {
            Ok(both) => both,
            Err(refusal) => return refusal,
        };
    let mine = holds(&state, &me.id);
    let edited = authz
        .edit_role(
            &me.id,
            &mine,
            &input.id,
            &input.name,
            &input.description,
            &input.permissions,
        )
        .await;
    match edited {
        Ok(()) => roles_view(&state, &me).await,
        Err(error) => refused(&error, ROLES_PATH),
    }
}

/// [`AUTHZ_ROLE_DELETE`].
pub async fn authz_role_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<RoleDelete>, JsonRejection>,
) -> Response {
    let (me, input, authz) =
        match changing(&state, &headers, Permission::RolesManage, input, ROLES_PATH).await {
            Ok(both) => both,
            Err(refusal) => return refusal,
        };
    let mine = holds(&state, &me.id);
    match authz.delete_role(&me.id, &mine, &input.id).await {
        Ok(()) => roles_view(&state, &me).await,
        Err(error) => refused(&error, ROLES_PATH),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(AUTHZ_ROLES_GET.path, get(authz_roles_get))
        .route(AUTHZ_ROLE_MAKE.path, post(authz_role_make))
        .route(AUTHZ_ROLE_EDIT.path, post(authz_role_edit))
        .route(AUTHZ_ROLE_DELETE.path, post(authz_role_delete))
}
