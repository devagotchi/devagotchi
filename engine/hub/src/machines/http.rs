//! Machines' typed endpoints (`.ai/patterns/api.md`), for the add-a-machine screen
//! (`ui/src/routes/(app)/machines/add/`): each declared in [`ENDPOINTS`], served by its handler
//! here and mounted from its declaration.
//!
//! - [`MACHINES_ADD`]: add one of the person's machines: `machine_add`'s own answer, the line
//!   for each system and where to approve the code the machine shows (`Hub::machine_added`).
//!   It is the MCP tool `machine_add` too: the screen's button and the AI's tool are one action.
//! - [`MACHINES_LIST`]: the person's machines and where each is now: the MCP tool `machines`'
//!   own answer, for the home dashboard (`ui/src/routes/(app)/home/`).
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

use super::model::{ADD_PATH, MachineAdd, MachineRow, MachinesAnswer};
use crate::AppState;
use crate::identity::Subject;
use crate::web::{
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
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[MACHINES_ADD, MACHINES_LIST, MACHINES_READY_GET];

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
    if changing && !crate::web::from_this_hub(headers, &state.hub.config.public_url) {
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
            eprintln!("devagotchi-hub: machines: {}", error.message);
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

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(MACHINES_LIST.path, get(machines_list))
        .route(MACHINES_ADD.path, post(machines_add))
        .route(MACHINES_READY_GET.path, get(machines_ready_get))
}
