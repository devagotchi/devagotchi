//! The connected apps' typed endpoints (`.ai/engine/patterns/api.md`), listed in identity's
//! `ENDPOINTS` and mounted by identity's `routes()`:
//!
//! - [`IDENTITY_APPS_LIST`]: the AI apps connected to the signed-in person's account.
//! - [`IDENTITY_APP_SCOPES_SET`]: set one connection's switches; its live tokens are held to
//!   them at once (connect-scopes rule 7).
//! - [`IDENTITY_APP_END`]: end one connection's session now.
//!
//! Who is asking comes from the browser's session, never from the request (G8): a person sees
//! and changes only their own connections, and another's answers as one that is not there. A
//! change comes from this hub's own page only, and is recorded on the account's chain and in
//! the audit (G7).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::{AppChanged, AppEnd, AppScopesSet, AppSwitch, ConnectedApp, ConnectedApps};
use super::store::Connection;
use crate::AppState;
use crate::identity::http::{refuse, unavailable};
use crate::identity::model::{APPS_PATH, Scope};
use crate::identity::service::Scopes;
use crate::identity::{Subject, web::passkeys::HubSignIn};
use crate::ops::audit::AuditEntry;
use crate::ui::web::{
    encode,
    routes::{Who, who},
};

/// What every connected-apps endpoint answers with, each with its `next`.
const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "invalid_request",
    "app_not_found",
    "issuer_unavailable",
];

/// `identity_apps_list`: the person's connected AI apps, each with its switches and when its
/// session ends.
pub const IDENTITY_APPS_LIST: Endpoint = Endpoint {
    name: "identity_apps_list",
    method: HttpMethod::Get,
    path: "/api/v1/identity/apps",
    input: None,
    output: "ConnectedApps",
    refusals: REFUSALS,
    ai: Ai::PersonOnly(
        "account security: the apps that may act for the person are theirs alone to review",
    ),
    gate: None,
};

/// `identity_app_scopes_set`: one connection's switches from now on.
pub const IDENTITY_APP_SCOPES_SET: Endpoint = Endpoint {
    name: "identity_app_scopes_set",
    method: HttpMethod::Post,
    path: "/api/v1/identity/apps/scopes",
    input: Some("AppScopesSet"),
    output: "AppChanged",
    refusals: REFUSALS,
    ai: Ai::PersonOnly("account security: an AI never changes what AI apps may do"),
    gate: None,
};

/// `identity_app_end`: end one connection's session now; its app must connect again.
pub const IDENTITY_APP_END: Endpoint = Endpoint {
    name: "identity_app_end",
    method: HttpMethod::Post,
    path: "/api/v1/identity/apps/end",
    input: Some("AppEnd"),
    output: "AppChanged",
    refusals: REFUSALS,
    ai: Ai::PersonOnly("account security: only the person ends an AI app's session"),
    gate: None,
};

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn not_from_this_hub() -> Response {
    refuse(
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
        "Only this hub's own pages show or change your connected apps.",
        APPS_PATH,
    )
}

fn store_failed(error: &devagotchi_contracts::BridgeError) -> Response {
    tracing::error!(target: "hub", "account store: {}", error.message);
    unavailable()
}

/// The person this browser is signed in to, asked from this hub's own pages only; a change
/// (`changing`) must also carry this hub's origin.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
) -> Result<(std::sync::Arc<HubSignIn>, Subject), Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return Err(not_from_this_hub());
    }
    if changing && !crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Err(not_from_this_hub());
    }
    let Some(hub) = state.passkeys.clone() else {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no accounts of its own, so it connects no apps to one.",
            "Ask the hub's operator how AI apps connect here.",
        ));
    };
    match who(state, headers).await {
        Who::Person(subject) => Ok((hub, subject)),
        Who::SignedOut => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see the AI apps connected to your account.",
            &format!("/auth/login?return_to={}", encode(APPS_PATH)),
        )),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no browser sign-in, so it shows no one's apps.",
            "Ask the hub's operator how AI apps connect here.",
        )),
        Who::Unavailable => Err(unavailable()),
    }
}

/// The time `secs` as RFC 3339, in UTC.
fn at(secs: u64) -> String {
    devagotchi_contracts::utc_rfc3339(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
}

/// A connection as the screen shows it: all five switches, each on when it holds it.
pub(crate) fn shown(connection: &Connection) -> ConnectedApp {
    let held = Scopes::held(&connection.scope).list();
    ConnectedApp {
        id: connection.family.clone(),
        name: connection.name.clone(),
        switches: Scope::ALL
            .into_iter()
            .map(|scope| AppSwitch {
                id: scope,
                label: scope.words().label.to_string(),
                tip: scope.words().tip.to_string(),
                on: held.contains(&scope),
            })
            .collect(),
        active_at: at(connection.active_at),
        session_ends_at: connection.ends_at.map(at),
    }
}

async fn apps_of(hub: &HubSignIn, subject: &Subject) -> Result<ConnectedApps, Response> {
    match hub.accounts().app_connections(&subject.id).await {
        Ok(connections) => Ok(ConnectedApps {
            apps: connections.iter().map(shown).collect(),
        }),
        Err(error) => Err(store_failed(&error)),
    }
}

/// [`IDENTITY_APPS_LIST`].
pub async fn identity_apps_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (hub, subject) = match person(&state, &headers, false).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    match apps_of(&hub, &subject).await {
        Ok(apps) => answer(apps),
        Err(refusal) => refusal,
    }
}

fn not_yours() -> Response {
    refuse(
        StatusCode::NOT_FOUND,
        "app_not_found",
        "That app is not connected to your account any more: its session ended, or it was never yours.",
        APPS_PATH,
    )
}

fn invalid(rejection: &JsonRejection, shape: &str) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &format!("{} The answer is `{shape}`.", rejection.body_text()),
        APPS_PATH,
    )
}

/// The change's line on the account's chain and in the audit, then the apps as they are now.
async fn recorded(
    state: &AppState,
    hub: &HubSignIn,
    subject: &Subject,
    (event, tool): (&str, &str),
    line: String,
) -> Response {
    if let Some(tenant) = &subject.tenant
        && let Err(error) = hub
            .accounts()
            .record(tenant, &subject.id, event, &line)
            .await
    {
        // The change is made; its chain line is not, and the person is told so by the 503.
        return store_failed(&error);
    }
    let entry = AuditEntry {
        subject: &subject.id,
        via: subject.via,
        tool,
        broker: "",
        operation_id: &line,
        outcome: "ok",
    };
    if let Err(error) = state.hub.audit.record(&entry).await {
        tracing::error!(target: "hub", "identity: audit: {error}");
    }
    match apps_of(hub, subject).await {
        Ok(apps) => answer(AppChanged {
            recorded: line,
            apps,
        }),
        Err(refusal) => refusal,
    }
}

/// The connection `id` of `subject`'s, by its name, or the refusal that it is not theirs.
async fn theirs(hub: &HubSignIn, subject: &Subject, id: &str) -> Result<String, Response> {
    match hub.accounts().app_connections(&subject.id).await {
        Ok(connections) => connections
            .into_iter()
            .find(|connection| connection.family == id)
            .map(|connection| connection.name)
            .ok_or_else(not_yours),
        Err(error) => Err(store_failed(&error)),
    }
}

/// [`IDENTITY_APP_SCOPES_SET`].
pub async fn identity_app_scopes_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<AppScopesSet>, JsonRejection>,
) -> Response {
    let (hub, subject) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let input = match input {
        Ok(Json(input)) => input,
        Err(rejection) => return invalid(&rejection, "{id, scopes: [scope]}"),
    };
    let name = match theirs(&hub, &subject, &input.id).await {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    let switched = hub
        .accounts()
        .switch_app_connection(&subject.id, &input.id, |held| {
            Scopes::held(held).switched(&input.scopes).claim()
        })
        .await;
    match switched {
        Ok(Some(_)) => {}
        Ok(None) => return not_yours(),
        Err(error) => return store_failed(&error),
    }
    // The switches decide the app's tool list: its open sessions list the tools again.
    state.hub.sessions.tools_changed(Some(&subject.id));
    let now = Scopes::held("").switched(&input.scopes).list();
    let line = format!(
        "{name}: {}",
        if now.is_empty() {
            "every switch off".to_string()
        } else {
            now.iter()
                .map(|scope| scope.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        }
    );
    recorded(
        &state,
        &hub,
        &subject,
        ("client.switches", IDENTITY_APP_SCOPES_SET.name),
        line,
    )
    .await
}

/// [`IDENTITY_APP_END`].
pub async fn identity_app_end(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<AppEnd>, JsonRejection>,
) -> Response {
    let (hub, subject) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let input = match input {
        Ok(Json(input)) => input,
        Err(rejection) => return invalid(&rejection, "{id}"),
    };
    let name = match theirs(&hub, &subject, &input.id).await {
        Ok(name) => name,
        Err(refusal) => return refusal,
    };
    match hub
        .accounts()
        .end_app_connection(&subject.id, &input.id)
        .await
    {
        Ok(true) => {}
        Ok(false) => return not_yours(),
        Err(error) => return store_failed(&error),
    }
    recorded(
        &state,
        &hub,
        &subject,
        ("client.disconnected", IDENTITY_APP_END.name),
        format!("{name}: session ended"),
    )
    .await
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(IDENTITY_APPS_LIST.path, get(identity_apps_list))
        .route(IDENTITY_APP_SCOPES_SET.path, post(identity_app_scopes_set))
        .route(IDENTITY_APP_END.path, post(identity_app_end))
}
