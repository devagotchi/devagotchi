//! Approving ahead of time from `/approvals`: what each board the person decides on approves
//! ahead of time now and what they keep approving (`ahead`, also the app's list), taking one of
//! those offers (`grant`), and ending one at once (`revoke`, the app's too:
//! `agenticff::service::revoke`). Each is a person's act from this hub's own page, one store
//! call, one audit line.

use axum::{
    Form,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use super::{Ahead, refused_page, same_origin};
use crate::{
    AppState,
    agenticff::{
        Actor,
        approval::{Standing, Suggestion},
        service::{self, Refused, audited, not_answered},
    },
    identity::{Subject, preferences::Preferences},
    ui::web::{
        pages,
        routes::{Who, not_set_up, see_other, unavailable, who},
    },
};

#[derive(Deserialize)]
pub struct Grant {
    project: String,
    kind: String,
    #[serde(default)]
    target: Option<String>,
    what: String,
}

#[derive(Deserialize)]
pub struct Revoke {
    project: String,
    id: String,
}

/// On every board `subject` decides on: what is approved ahead of time there now, and what
/// the person keeps approving.
pub(crate) async fn ahead(
    state: &AppState,
    subject: &Subject,
    preferences: &Preferences,
) -> devagotchi_contracts::BridgeResult<Vec<Ahead>> {
    let boards = state.hub.approval_boards(subject)?;
    let preferences = preferences.clone();
    tokio::task::spawn_blocking(move || {
        let mut all = Vec::new();
        for (project, board) in boards {
            let standing: Vec<Standing> = board.live_standing()?;
            let suggestions: Vec<Suggestion> = if preferences.offer_ahead {
                board
                    .suggestions()?
                    .into_iter()
                    .filter(|s| !preferences.always_asks(&s.kind))
                    .collect()
            } else {
                Vec::new()
            };
            if !standing.is_empty() || !suggestions.is_empty() {
                all.push(Ahead {
                    project,
                    standing,
                    suggestions,
                });
            }
        }
        Ok(all)
    })
    .await
    .map_err(|error| devagotchi_contracts::BridgeError::new("board_store", error.to_string()))?
}

/// The person signed in to this browser, for a change to what is approved ahead of time from
/// this hub's own page. The page that answers instead otherwise.
async fn here(state: &AppState, headers: &HeaderMap) -> Result<Subject, Response> {
    if !same_origin(headers, &state.hub.config) {
        return Err(pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Change this from the approvals page itself.",
            Some(("/approvals", "Approvals")),
        ));
    }
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(see_other("/auth/login?return_to=/approvals", &[])),
        Who::Unavailable => Err(unavailable()),
        Who::NotSetUp => Err(not_set_up()),
    }
}

/// "Approve automatically for 30 days": a suggestion taken.
pub async fn grant(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Grant>,
) -> Response {
    let subject = match here(&state, &headers).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    let board = match service::decider(&state, &subject, &form.project) {
        Ok(board) => board,
        Err(refused) => return refused_page(refused),
    };
    let preferences = crate::identity::web::me::of(&state, &subject).await;
    if preferences.always_asks(&form.kind) {
        return pages::message(
            StatusCode::CONFLICT,
            "Not changed",
            "You set this kind of step to always ask you. Change that on your page first.",
            Some(("/app/me", "Your page")),
        );
    }
    let days = preferences.allow_days;
    // A browser sends a multi-line field with CRLF; the command was stored with LF.
    let what = form.what.replace("\r\n", "\n");
    let id = subject.id.clone();
    let project = form.project.clone();
    let result = tokio::task::spawn_blocking(move || {
        board.grant_standing(
            &Actor::human(&id),
            &form.kind,
            form.target.as_deref().filter(|t| !t.is_empty()),
            &what,
            days,
        )
    })
    .await
    .unwrap_or_else(|_| Err(not_answered()));
    let target = result.as_ref().map(|s| s.id.clone()).unwrap_or_default();
    audited(
        &state,
        &subject,
        "approval_allow",
        &project,
        &target,
        &result,
    )
    .await;
    match result {
        Ok(_) => see_other("/approvals?ahead=granted", &[]),
        Err(error) if error.code == "board_store" => unavailable(),
        Err(error) => pages::message(
            StatusCode::CONFLICT,
            "Not changed",
            &error.message,
            Some(("/approvals", "Back to approvals")),
        ),
    }
}

/// "Stop": a standing authorization ended at once.
pub async fn revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Revoke>,
) -> Response {
    let subject = match here(&state, &headers).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    match service::revoke(&state, &subject, &form.project, &form.id).await {
        Ok(_) => see_other("/approvals?ahead=revoked", &[]),
        Err(Refused::Board(error)) if error.code == "board_store" => unavailable(),
        Err(Refused::Board(error)) => pages::message(
            StatusCode::CONFLICT,
            "Not changed",
            &error.message,
            Some(("/approvals", "Back to approvals")),
        ),
        Err(refused) => refused_page(refused),
    }
}
