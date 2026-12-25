//! AgenticFF's typed endpoints for the person's app (`.ai/engine/patterns/api.md`), drawn phone first
//! in `apps/web/src/routes/(space)/agenticff/`: their boards with the agents at work, one board's
//! tickets, one ticket's story with a note or a close, and the approvals that wait for them.
//! Who is asking comes from the browser's session, never from the request; a read comes only
//! from this hub's own pages, and a change carries this hub's origin too. Every change is the
//! person's act the hub's own pages make (`agenticff::service`), with the same audit line. The
//! JSON task API beside it (`/api/v1/tasks`, `/claim-next`, `/stream`) stays what agents and
//! the command line call.
//!
//! - [`AGENTICFF_BOARDS_LIST`]: every board the person works on, at a glance.
//! - [`AGENTICFF_BOARD_GET`]: one board's tickets and the agents at work on it.
//! - [`AGENTICFF_TICKET_GET`]: one ticket's whole story.
//! - [`AGENTICFF_TICKET_NOTE`]: the person's note on a ticket.
//! - [`AGENTICFF_TICKET_CHANGE`]: the person closing a ticket or opening it again.
//! - The approvals screen's three (`super::approvals::http`), listed here with the others.

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::{
    approvals::http::{
        self as approvals, AGENTICFF_APPROVAL_DECIDE, AGENTICFF_APPROVALS_LIST,
        AGENTICFF_STANDING_REVOKE,
    },
    service::{self, Unread},
};
use crate::{
    AppState,
    agenticff::{
        UNDO_MS,
        model::{NoteAdd, TicketChange},
        service::{self as acts, Act, Action, Refused},
    },
    identity::{Subject, http::refuse},
    ui::web::{
        encode,
        routes::{Who, who},
    },
};

/// A person's own board on their own screen; agents use the board's tools.
const OWN: Ai = Ai::PersonOnly(
    "the person's own view of their boards; agents read and change boards through the board_* tools",
);
/// What a read is refused with.
pub(super) const READ: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "issuer_unavailable",
];

/// `agenticff_boards_list`: every board the person works on, at a glance.
pub const AGENTICFF_BOARDS_LIST: Endpoint = Endpoint {
    name: "agenticff_boards_list",
    method: HttpMethod::Get,
    path: "/api/v1/agenticff/boards",
    input: None,
    output: "BoardsAnswer",
    refusals: READ,
    ai: OWN,
    gate: None,
};

/// `agenticff_board_get`: one board's tickets and the agents at work on it.
pub const AGENTICFF_BOARD_GET: Endpoint = Endpoint {
    name: "agenticff_board_get",
    method: HttpMethod::Get,
    path: "/api/v1/agenticff/boards/{project}",
    input: Some("BoardRef"),
    output: "BoardAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "unknown_board",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: None,
};

/// `agenticff_ticket_get`: one ticket's whole story.
pub const AGENTICFF_TICKET_GET: Endpoint = Endpoint {
    name: "agenticff_ticket_get",
    method: HttpMethod::Get,
    path: "/api/v1/agenticff/boards/{project}/tickets/{id}",
    input: Some("TicketRef"),
    output: "TicketAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "unknown_board",
        "unknown_ticket",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: None,
};

/// `agenticff_ticket_note`: the person's note on a ticket.
pub const AGENTICFF_TICKET_NOTE: Endpoint = Endpoint {
    name: "agenticff_ticket_note",
    method: HttpMethod::Post,
    path: "/api/v1/agenticff/boards/{project}/tickets/{id}/note",
    input: Some("NoteAdd"),
    output: "TicketAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_board",
        "unknown_ticket",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: None,
};

/// `agenticff_ticket_change`: the person closing a ticket or opening it again.
pub const AGENTICFF_TICKET_CHANGE: Endpoint = Endpoint {
    name: "agenticff_ticket_change",
    method: HttpMethod::Post,
    path: "/api/v1/agenticff/boards/{project}/tickets/{id}/change",
    input: Some("TicketChange"),
    output: "TicketAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_board",
        "unknown_ticket",
        "version_conflict",
        "held",
        "undo_too_late",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: None,
};

/// Every endpoint of the app's AgenticFF, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[
    AGENTICFF_BOARDS_LIST,
    AGENTICFF_BOARD_GET,
    AGENTICFF_TICKET_GET,
    AGENTICFF_TICKET_NOTE,
    AGENTICFF_TICKET_CHANGE,
    AGENTICFF_APPROVALS_LIST,
    AGENTICFF_APPROVAL_DECIDE,
    AGENTICFF_STANDING_REVOKE,
];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(AGENTICFF_BOARDS_LIST.path, get(boards_list))
        .route(AGENTICFF_BOARD_GET.path, get(board_get))
        .route(AGENTICFF_TICKET_GET.path, get(ticket_get))
        .route(AGENTICFF_TICKET_NOTE.path, post(ticket_note))
        .route(AGENTICFF_TICKET_CHANGE.path, post(ticket_change))
        .merge(approvals::routes())
}

/// Where the person's projects are in the app.
const PROJECTS: &str = "/agenticff";
/// A note's kinds, as the ticket page offers them.
const NOTE_KINDS: [&str; 5] = ["note", "question", "handoff", "decision", "review"];
/// The longest note, in characters.
const MAX_NOTE: usize = 10_000;

/// What the board's `not_found` means where it is answered.
pub(super) struct Missing {
    pub(super) code: &'static str,
    pub(super) message: &'static str,
}
const NO_TICKET: Missing = Missing {
    code: "unknown_ticket",
    message: "There is no such ticket on this board.",
};

pub(super) fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

pub(super) fn invalid(message: &str, next: &str) -> Response {
    refuse(StatusCode::BAD_REQUEST, "invalid_request", message, next)
}

pub(super) fn unavailable(error: &BridgeError, next: &str) -> Response {
    tracing::error!(target: "hub", "agenticff app: {error}");
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its boards just now. Nothing changed; try again.",
        next,
    )
}

fn unknown_board() -> Response {
    refuse(
        StatusCode::NOT_FOUND,
        "unknown_board",
        "That is not a board you work on here. Pick one from your projects.",
        PROJECTS,
    )
}

/// The person this browser is signed in to, asked from this hub's own pages only; a change
/// must also carry this hub's origin. `here` is where they come back to after signing in.
pub(super) async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
    here: &str,
) -> Result<Subject, Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin")
        || (changing && !crate::ui::web::from_this_hub(headers, &state.hub.config))
    {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Open your projects from this hub's own pages.",
            here,
        ));
    }
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see your projects and what waits for you.",
            &format!("/auth/login?return_to={}", encode(here)),
        )),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub keeps no accounts of its own, so it has no projects to show.",
            "/",
        )),
        Who::Unavailable => Err(unavailable(
            &BridgeError::new("issuer_unavailable", "the session could not be checked"),
            here,
        )),
    }
}

fn unread(unread: Unread) -> Response {
    match unread {
        Unread::UnknownBoard => unknown_board(),
        Unread::UnknownTicket => refuse(
            StatusCode::NOT_FOUND,
            NO_TICKET.code,
            NO_TICKET.message,
            PROJECTS,
        ),
        Unread::Unavailable(error) => unavailable(&error, PROJECTS),
    }
}

/// A person's act refused, in words that say what to do next; `missing` is what the board's
/// `not_found` means here.
pub(super) fn refusal(refused: Refused, missing: &Missing, next: &str) -> Response {
    let error = match refused {
        Refused::Waiting(waiting) => {
            return refuse(
                StatusCode::FORBIDDEN,
                "not_permitted",
                &waiting.message,
                "/account",
            );
        }
        Refused::UnknownBoard => return unknown_board(),
        Refused::NotPermitted(why) => {
            return refuse(StatusCode::FORBIDDEN, "not_permitted", &why, next);
        }
        Refused::Unavailable(error) => return unavailable(&error, next),
        Refused::Board(error) => error,
    };
    let (status, code, message) = match error.code.as_str() {
        "not_found" | "not_an_approval" => (
            StatusCode::NOT_FOUND,
            missing.code,
            missing.message.to_string(),
        ),
        "version_conflict" | "approval_changed" => (
            StatusCode::CONFLICT,
            "version_conflict",
            "It changed since you saw it. Look at it again, then try once more.".to_string(),
        ),
        "use_lease_ops" => (
            StatusCode::CONFLICT,
            "held",
            "An agent holds this ticket now: it closes when the agent finishes or lets it go. Leave it a note meanwhile.".to_string(),
        ),
        "undo_too_late" => (
            StatusCode::CONFLICT,
            "undo_too_late",
            format!(
                "The {} seconds to undo have passed. Open it again instead.",
                UNDO_MS / 1000
            ),
        ),
        "already_decided" => (
            StatusCode::CONFLICT,
            "already_decided",
            "This approval was already answered; nothing changed.".to_string(),
        ),
        "invalid" => (StatusCode::BAD_REQUEST, "invalid_request", error.message),
        "account_store" | "board_store" | "board_damaged" | "board_runtime" => {
            return unavailable(&error, next);
        }
        // The board's own rule (its workflow, its policy, a limit): its words say which.
        _ => (StatusCode::FORBIDDEN, "not_permitted", error.message),
    };
    refuse(status, code, &message, next)
}

/// [`AGENTICFF_BOARDS_LIST`].
pub async fn boards_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match person(&state, &headers, false, PROJECTS).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    match service::boards(&state, &me).await {
        Ok(boards) => answer(boards),
        Err(error) => unavailable(&error, PROJECTS),
    }
}

/// [`AGENTICFF_BOARD_GET`].
pub async fn board_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project): Path<String>,
) -> Response {
    let me = match person(&state, &headers, false, PROJECTS).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    match service::board(&state, &me, &project).await {
        Ok(board) => answer(board),
        Err(missing) => unread(missing),
    }
}

/// [`AGENTICFF_TICKET_GET`].
pub async fn ticket_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project, id)): Path<(String, String)>,
) -> Response {
    let me = match person(&state, &headers, false, PROJECTS).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    match service::ticket(&state, &me, &project, &id).await {
        Ok(ticket) => answer(ticket),
        Err(missing) => unread(missing),
    }
}

/// [`AGENTICFF_TICKET_NOTE`]: the ticket page's Comment.
pub async fn ticket_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project, id)): Path<(String, String)>,
    input: Result<Json<NoteAdd>, JsonRejection>,
) -> Response {
    let me = match person(&state, &headers, true, PROJECTS).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    let Ok(Json(note)) = input else {
        return invalid(
            "Send the note as its project, id, kind, body and to.",
            PROJECTS,
        );
    };
    if (note.project.as_str(), note.id.as_str()) != (project.as_str(), id.as_str()) {
        return invalid(
            "The note names another ticket than the one it is sent to.",
            PROJECTS,
        );
    }
    if !NOTE_KINDS.contains(&note.kind.as_str()) {
        return invalid(
            "A note is a note, a question, a handoff, a decision or a review.",
            PROJECTS,
        );
    }
    let body = note.body.trim();
    if body.is_empty() || body.chars().count() > MAX_NOTE {
        return invalid("Write the note in 1 to 10,000 characters.", PROJECTS);
    }
    let to = note.to.as_deref().map(str::trim).unwrap_or_default();
    if to.chars().count() > 256 {
        return invalid("Name whom it is for in at most 256 characters.", PROJECTS);
    }
    let act = Act {
        kind: note.kind.clone(),
        body: body.to_string(),
        to: to.to_string(),
        ..Act::default()
    };
    changed(&state, &me, &project, &id, Action::Comment, act).await
}

/// [`AGENTICFF_TICKET_CHANGE`]: the ticket page's Close and its Undo, Assign to me, and
/// opening a closed ticket again or assigning it to nobody.
pub async fn ticket_change(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project, id)): Path<(String, String)>,
    input: Result<Json<TicketChange>, JsonRejection>,
) -> Response {
    let me = match person(&state, &headers, true, PROJECTS).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    let Ok(Json(change)) = input else {
        return invalid(
            "Send the change as its project, id, to and version.",
            PROJECTS,
        );
    };
    if (change.project.as_str(), change.id.as_str()) != (project.as_str(), id.as_str()) {
        return invalid(
            "The change names another ticket than the one it is sent to.",
            PROJECTS,
        );
    }
    let action = match change.to.as_str() {
        "close" => Action::Close,
        "undo_close" => Action::Undo,
        "reopen" => Action::Reopen,
        "assign_me" => Action::Assign,
        "unassign" => Action::Unassign,
        _ => {
            return invalid(
                "A ticket changes to close, undo_close, reopen, assign_me or unassign.",
                PROJECTS,
            );
        }
    };
    let act = Act {
        version: change.version,
        ..Act::default()
    };
    changed(&state, &me, &project, &id, action, act).await
}

/// A person's act on a ticket, answered with the ticket as it is after it.
async fn changed(
    state: &AppState,
    me: &Subject,
    project: &str,
    id: &str,
    action: Action,
    act: Act,
) -> Response {
    if let Err(refused) = acts::act(state, me, project, id, action, act).await {
        return refusal(refused, &NO_TICKET, PROJECTS);
    }
    match service::ticket(state, me, project, id).await {
        Ok(ticket) => answer(ticket),
        Err(unread) => {
            if let Unread::Unavailable(error) = unread {
                tracing::error!(target: "hub", "agenticff app: ticket after a change: {error}");
            }
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "Done, but the hub could not read the ticket back just now. Open it again to see it.",
                PROJECTS,
            )
        }
    }
}
