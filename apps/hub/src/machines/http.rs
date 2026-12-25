//! Machines' typed endpoints (`.ai/engine/patterns/api.md`), for the add-a-machine screen
//! (`apps/web/src/routes/(space)/machines/add/`): each declared in [`ENDPOINTS`], served by its handler
//! here and mounted from its declaration.
//!
//! - [`MACHINES_ADD`]: add one of the person's machines: `machine_add`'s own answer, the line
//!   for each system and where to approve the code the machine shows (`Hub::machine_added`).
//!   It is the MCP tool `machine_add` too: the screen's button and the AI's tool are one action.
//! - [`MACHINES_LIST`]: the person's machines and where each is now: the MCP tool `machines`'
//!   own answer, for the home dashboard (`apps/web/src/routes/(space)/home/`).
//! - [`MACHINES_READY_GET`]: where that machine is now (`machines::readiness`): not joined,
//!   joined and not connected, connected with its broker silent, or online. The screen asks
//!   again, less often each time, until it is online.
//!
//! Who is asking comes from the browser's session, never from the request (G8). Adding comes
//! from this hub's own page only, and writes the tool's audit line, `machine_add` (G7).

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, AiFacet, BridgeError, Effect, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{
    ADD_PATH, MachineAdd, MachineApprove, MachineRow, MachineWaiting, MachinesAnswer,
    MachinesWaiting,
};
use crate::AppState;
use crate::identity::Subject;
use crate::ui::web::{
    encode,
    routes::{Who, who},
};

/// `machines_add`: one of the person's machines, added: the line for each system and its code.
/// The same action as the MCP tool `machine_add`, which takes the same `MachineAdd`.
pub const MACHINES_ADD: Endpoint = Endpoint {
    name: "machines_add",
    method: HttpMethod::Post,
    path: "/api/v1/machines/add",
    input: Some("MachineAdd"),
    output: "MachineAdded",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "invalid_name",
        "name_taken",
        "machine_limit",
        "plan_limit",
        "early_access",
        "issuer_unavailable",
    ],
    ai: Ai::Tool(AiFacet {
        tool: "machine_add",
        scope: Some("machines.manage"),
        effect: Effect::Write,
        anchor: "machines.add.submit",
    }),
    gate: None,
};

/// `machines_ready_get`: where the person's machine is, by the name they gave it.
pub const MACHINES_READY_GET: Endpoint = Endpoint {
    name: "machines_ready_get",
    method: HttpMethod::Get,
    path: "/api/v1/machines/{name}/ready",
    input: Some("MachineReadyQuery"),
    output: "MachineReady",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may ask where a new machine is; no tool reads its readiness yet",
    ),
    gate: None,
};

/// `machines_list`: the person's machines and where each is now. The same answer as the MCP
/// tool `machines`.
pub const MACHINES_LIST: Endpoint = Endpoint {
    name: "machines_list",
    method: HttpMethod::Get,
    path: "/api/v1/machines",
    input: None,
    output: "MachinesAnswer",
    refusals: &[
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: Ai::Tool(AiFacet {
        tool: "machines",
        scope: Some("machines.read"),
        effect: Effect::Read,
        anchor: "machines.home.list",
    }),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[
    MACHINES_ADD,
    MACHINES_LIST,
    MACHINES_READY_GET,
    MACHINES_WAITING_GET,
    MACHINES_APPROVE,
];

/// `machines_waiting_get`: the machines asking to join that this person asked to add.
pub const MACHINES_WAITING_GET: Endpoint = Endpoint {
    name: "machines_waiting_get",
    method: HttpMethod::Get,
    path: "/api/v1/machines/waiting",
    input: None,
    output: "MachinesWaiting",
    refusals: &[
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly(
        "a machine joins a person's account only when that person approves the code it shows",
    ),
    gate: None,
};

/// `machines_approve`: approve a machine asking to join, with the code it shows. Only a name
/// this person asked to add; anything else is `not_yours`.
pub const MACHINES_APPROVE: Endpoint = Endpoint {
    name: "machines_approve",
    method: HttpMethod::Post,
    path: "/api/v1/machines/approve",
    input: Some("MachineApprove"),
    output: "MachinesWaiting",
    refusals: &[
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
        "invalid_request",
        "wrong_code",
        "not_yours",
    ],
    ai: Ai::PersonOnly(
        "a machine joins a person's account only when that person approves the code it shows",
    ),
    gate: None,
};

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn not_from_this_hub() -> Response {
    refuse(
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
        "Only this hub's own pages add a machine or watch it join.",
        ADD_PATH,
    )
}

/// The person this browser is signed in to, asked from this hub's own pages only; a change
/// (`changing`) must also carry this hub's origin.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
) -> Result<Subject, Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return Err(not_from_this_hub());
    }
    if changing && !crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Err(not_from_this_hub());
    }
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to add a machine to your account.",
            &format!("/auth/login?return_to={}", encode(ADD_PATH)),
        )),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no browser sign-in, so its machines are added by its operator.",
            "Ask your AI to add the machine: machine_add gives it the line.",
        )),
        Who::Unavailable => Err(refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "issuer_unavailable",
            "The hub could not check your sign-in just now.",
            "Try again in a moment.",
        )),
    }
}

/// Adding refused, with what to do next: choose another name, or the account page for a limit.
fn add_refused(error: &BridgeError) -> Response {
    let (status, next) = match error.code.as_str() {
        "invalid_name" | "name_taken" => (StatusCode::BAD_REQUEST, ADD_PATH),
        "machine_limit" | "plan_limit" | "early_access" => (StatusCode::FORBIDDEN, "/account"),
        _ => {
            tracing::error!(target: "hub", "machines: {}", error.message);
            return refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not add the machine just now.",
                "Try again in a moment.",
            );
        }
    };
    refuse(status, &error.code, &error.message, next)
}

/// [`MACHINES_ADD`].
pub async fn machines_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<MachineAdd>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers, true).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let input = match input {
        Ok(Json(input)) => input,
        Err(rejection) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &format!("{} The answer is `{{name}}`.", rejection.body_text()),
                ADD_PATH,
            );
        }
    };
    let name = input.name.trim().to_ascii_lowercase();
    let added = state.hub.machine_added(&subject, &name).await;
    // The tool's line, as `machine_add` writes it: one action, whichever driver called it.
    match state
        .hub
        .recorded(&subject, MACHINES_ADD.audit_name(), "", &name, added)
        .await
    {
        Ok(rmcp::Json(added)) => answer(added),
        Err(rmcp::Json(error)) => add_refused(&error),
    }
}

/// [`MACHINES_READY_GET`]. It changes nothing, and asks the machine's broker the readiness probe.
pub async fn machines_ready_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    let subject = match person(&state, &headers, false).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let name = name.trim().to_ascii_lowercase();
    answer(state.hub.machine_ready(&subject, &name).await)
}

/// [`MACHINES_LIST`].
pub async fn machines_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let subject = match person(&state, &headers, false).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let machines = state.hub.machine_status(&subject).await;
    answer(MachinesAnswer {
        machines: machines.into_iter().map(MachineRow::from).collect(),
    })
}

/// The machines asking to join under a name `subject` asked to add.
pub(crate) async fn waiting_for(
    state: &AppState,
    subject: &Subject,
) -> Result<MachinesWaiting, Response> {
    let failed = |error: BridgeError| {
        tracing::error!(target: "hub", "machines waiting: {}", error.message);
        crate::ui::web::routes::unavailable()
    };
    let Some(hub) = &state.passkeys else {
        return Ok(MachinesWaiting {
            waiting: Vec::new(),
        });
    };
    let asked = state
        .hub
        .links
        .devices()
        .asked_by(&subject.id)
        .await
        .map_err(failed)?;
    let waiting = hub.accounts().waiting_machines().await.map_err(failed)?;
    Ok(MachinesWaiting {
        waiting: waiting
            .into_iter()
            .filter(|(name, _)| asked.contains(&state.hub.stored_name(subject, name)))
            .map(|(name, expires_at)| MachineWaiting { name, expires_at })
            .collect(),
    })
}

/// [`MACHINES_WAITING_GET`].
pub async fn machines_waiting_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let subject = match person(&state, &headers, false).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    match waiting_for(&state, &subject).await {
        Ok(waiting) => answer(waiting),
        Err(refusal) => refusal,
    }
}

/// [`MACHINES_APPROVE`].
pub async fn machines_approve(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<MachineApprove>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers, true).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &rejection.body_text(),
                ADD_PATH,
            );
        }
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let wrong = || {
        refuse(
            StatusCode::BAD_REQUEST,
            "wrong_code",
            "That code does not match a machine waiting to join. Type the code your machine shows now.",
            "/home",
        )
    };
    let pending = match hub.accounts().pending_device(&input.code).await {
        Ok(Some(pending)) => pending,
        Ok(None) => return wrong(),
        Err(_) => return crate::ui::web::routes::unavailable(),
    };
    let Some(name) = pending.machine else {
        return wrong();
    };
    let asked = match state.hub.links.devices().asked_by(&subject.id).await {
        Ok(asked) => asked,
        Err(_) => return crate::ui::web::routes::unavailable(),
    };
    if !asked.contains(&state.hub.stored_name(&subject, &name)) {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_yours",
            "That machine is not one you asked to add. Add it first (Machines, Add a machine), then approve it.",
            ADD_PATH,
        );
    }
    match hub
        .accounts()
        .decide_device(&input.code, &subject.id, true)
        .await
    {
        Ok(true) => {}
        Ok(false) => return wrong(),
        Err(_) => return crate::ui::web::routes::unavailable(),
    }
    match waiting_for(&state, &subject).await {
        Ok(waiting) => answer(waiting),
        Err(refusal) => refusal,
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(MACHINES_WAITING_GET.path, get(machines_waiting_get))
        .route(MACHINES_APPROVE.path, post(machines_approve))
        .route(MACHINES_LIST.path, get(machines_list))
        .route(MACHINES_ADD.path, post(machines_add))
        .route(MACHINES_READY_GET.path, get(machines_ready_get))
}
