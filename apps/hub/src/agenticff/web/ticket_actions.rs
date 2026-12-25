//! What the ticket page's forms do (`ticket.rs`): `POST /app/tickets/<project>/<id>/<action>`
//! with `comment`, `assign`, `delegate`, `close`, `undo` or `hand`, each the person's act on the
//! board as the app's buttons do it (`agenticff::service::act`): the board call the MCP tools
//! make, as the person (`Actor::human`), audited as the board tools audit theirs. `delegate`
//! assigns the ticket to an agent by name and leaves that agent a note, so it hears of it on its
//! next call (the inbox banner) and at once when it has a webhook (`wake`).

use axum::{
    Form,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};

use super::ticket::unknown;
use crate::agenticff::service::{self, Act, Action, Refused};
use crate::agenticff::web::approvals::same_origin;
use crate::ui::web::app::{person, requests::redirect, words};
use crate::{
    AppState,
    ui::web::{encode, pages, routes::see_other},
};

/// `POST /app/tickets/<project>/<id>/<action>`: comment, assign, delegate, close, undo or hand.
pub async fn act(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project, id, action)): Path<(String, String, String)>,
    Form(act): Form<Act>,
) -> Response {
    let here = format!("/app/tickets/{}/{}", encode(&project), encode(&id));
    let site = words();
    let copy = &site.messages.app;
    if !same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            &copy.ticket_unknown,
            &copy.not_from_here,
            None,
        );
    }
    let subject = match person(&state, &headers, &here).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    let Some(action) = Action::named(&action) else {
        return unknown();
    };
    let not_changed = |why: &str| see_other(&format!("{here}?done=no&why={}", encode(why)), &[]);
    match service::act(&state, &subject, &project, &id, action, act).await {
        Ok(acted) => {
            let shown = match (action, acted.from) {
                (Action::Close, Some(from)) => format!("done=close&from={}", encode(&from)),
                _ => format!("done={}", action.name()),
            };
            redirect(&format!("{here}?{shown}"), acted.replayed)
        }
        Err(Refused::Waiting(refused)) => not_changed(&refused.message),
        Err(Refused::NotPermitted(why)) => not_changed(&why),
        Err(Refused::UnknownBoard) => unknown(),
        Err(Refused::Unavailable(error)) => {
            tracing::error!(target: "hub", "open ticket action board: {error}");
            crate::ui::web::routes::unavailable()
        }
        // The window closed (by the database's clock): the page says so, as Undo did.
        Err(Refused::Board(error)) if error.code == "undo_too_late" => {
            redirect(&format!("{here}?done=late"), false)
        }
        Err(Refused::Board(error)) => not_changed(&error.message),
    }
}
