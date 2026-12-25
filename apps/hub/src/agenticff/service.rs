//! What a person does on a board, from either of their screens: the ticket and approvals pages
//! the hub draws (`agenticff/web/`) and the app's (`agenticff/app/http.rs`). Each is the board
//! call the MCP tool for the same intent makes, as the person (`Actor::human`), with that tool's
//! one audit line after it, so a button on either screen and the tool leave the same line
//! (`.ai/engine/patterns/api.md`).
//!
//! - [`act`]: on a ticket, a note, assigning it, delegating it, closing it (undone within
//!   [`UNDO_MS`](crate::agenticff::UNDO_MS)), opening it again, or handing it back to the queue.
//! - [`decide`]: an approval approved or denied, and with "always" approved ahead of time.
//! - [`revoke`]: a step approved ahead of time ended at once.

use std::sync::Arc;

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde::{Deserialize, Serialize};

use crate::{
    AppState,
    agenticff::{
        Actor, Board, EventFilter, Patch, Workflow, actions,
        approval::{ApprovalStatus, MAX_STANDING_DAYS, Standing, Verdict},
        workflow::StateKind,
    },
    identity::Subject,
};

/// Why an act was not done.
#[derive(Debug)]
pub(crate) enum Refused {
    /// The person's tenant waits to be let in (`tenancy/gate.rs`): it writes no board.
    Waiting(BridgeError),
    /// No board of that name that this person reaches.
    UnknownBoard,
    /// On the board, but not as one who may do this; the words say why.
    NotPermitted(String),
    /// The board could not be opened.
    Unavailable(BridgeError),
    /// The board refused it: its code and its words.
    Board(BridgeError),
}

/// A person's act on a ticket, by the ticket page's name for it
/// (`/app/tickets/<project>/<id>/<name>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    /// A note: its kind, its body, and whom it is for or everyone on the ticket.
    Comment,
    /// Assigned to the person.
    Assign,
    /// Assigned to nobody.
    Unassign,
    /// Assigned to an agent by name, with a note saying so.
    Delegate,
    /// Closed at once, to be undone within `UNDO_MS`.
    Close,
    /// A close undone: back where it was.
    Undo,
    /// A closed ticket opened again, in the queue.
    Reopen,
    /// Back to the ready queue, unassigned, for an agent to take.
    Hand,
}

impl Action {
    pub(crate) fn named(name: &str) -> Option<Self> {
        Some(match name {
            "comment" => Self::Comment,
            "assign" => Self::Assign,
            "unassign" => Self::Unassign,
            "delegate" => Self::Delegate,
            "close" => Self::Close,
            "undo" => Self::Undo,
            "reopen" => Self::Reopen,
            "hand" => Self::Hand,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Comment => "comment",
            Self::Assign => "assign",
            Self::Unassign => "unassign",
            Self::Delegate => "delegate",
            Self::Close => "close",
            Self::Undo => "undo",
            Self::Reopen => "reopen",
            Self::Hand => "hand",
        }
    }

    /// The MCP tool for the same intent: the name its audit line carries.
    fn tool(self) -> &'static str {
        match self {
            Self::Comment => "board_note",
            _ => "board_update",
        }
    }

    /// What a request's receipt calls it (`Board::requested`).
    fn operation(self) -> &'static str {
        match self {
            Self::Comment => "add_note",
            Self::Delegate => "delegate",
            Self::Undo => "undo_close",
            _ => "update_task",
        }
    }
}

/// What an act carries: the ticket page's form fields, or the app's input.
#[derive(Deserialize, Serialize, Default)]
pub(crate) struct Act {
    /// The form's retry identity (`web/app/requests.rs`); the app sends none.
    #[serde(skip_serializing)]
    pub(crate) request_id: Option<String>,
    /// The version the person saw: a ticket changed since is refused (`version_conflict`).
    #[serde(default)]
    pub(crate) version: i64,
    #[serde(default)]
    pub(crate) body: String,
    /// A comment's kind (`note`, `question`, `handoff`, `decision`, `review`).
    #[serde(default)]
    pub(crate) kind: String,
    /// Whom a comment is for (a seat, or an AI by name); whom a ticket is delegated to.
    #[serde(default)]
    pub(crate) to: String,
    /// Undo: the state the ticket was closed from; read from its chain when absent.
    #[serde(default)]
    pub(crate) from: String,
}

/// What an act did.
pub(crate) struct Acted {
    /// A close: the state it was closed from, which Undo goes back to.
    pub(crate) from: Option<String>,
    /// The form was sent before, and this is its first answer again.
    pub(crate) replayed: bool,
}

/// `action` on ticket `id` of board `project`, as `subject`, a person on that board (member or
/// above; a viewer or an agent's role changes nothing here, as the board tools refuse them).
/// Its audit line is written after the store committed: a failed append raises the operator
/// alert and the answer still says what happened (G7, D1).
pub(crate) async fn act(
    state: &AppState,
    subject: &Subject,
    project: &str,
    id: &str,
    action: Action,
    act: Act,
) -> Result<Acted, Refused> {
    if let Some(refused) = state.hub.waiting_refusal(subject) {
        return Err(Refused::Waiting(refused));
    }
    let board = match state.hub.board_access(subject, project) {
        Ok((board, _, role)) if role.is_person() => board,
        Ok((_, _, role)) => {
            return Err(Refused::NotPermitted(format!(
                "{} is {} on this board; a member or above acts on its tickets",
                subject.id,
                role.as_str()
            )));
        }
        Err(error) => return Err(unopened(error)),
    };
    let me = subject.id.clone();
    let ticket = id.to_string();
    let addressed = matches!(action, Action::Comment | Action::Delegate)
        .then(|| act.to.trim().to_string())
        .filter(|to| !to.is_empty());
    let wakes = board.clone();
    let done = tokio::task::spawn_blocking(move || {
        let requested = act
            .request_id
            .as_deref()
            .map(|key| {
                board.requested(
                    &me,
                    key,
                    action.operation(),
                    &(&ticket, action.name(), &act),
                )
            })
            .transpose()?;
        let board = requested.as_ref().unwrap_or(&board);
        let from = apply(board, &Actor::human(&me), &ticket, action, act)?;
        Ok((from, board.hosted().replayed()))
    })
    .await
    .unwrap_or_else(|_| Err(not_answered()));
    if let (Ok((_, false)), Some(to)) = (&done, &addressed) {
        state.hub.wake_recipient(project, wakes, to);
    }
    audited(state, subject, action.tool(), project, id, &done).await;
    done.map(|(from, replayed)| Acted { from, replayed })
        .map_err(Refused::Board)
}

/// One act on the board as the person; for a close, the state it was closed from.
fn apply(
    board: &Board,
    actor: &Actor<'_>,
    id: &str,
    action: Action,
    act: Act,
) -> BridgeResult<Option<String>> {
    let workflow = board.workflow()?;
    let update = |patch: Patch| board.update(actor, id, act.version, patch).map(|_| None);
    let queue = || {
        workflow
            .lanes
            .first()
            .map(|l| l.queue.clone())
            .unwrap_or(workflow.initial_state.clone())
    };
    match action {
        Action::Comment => board
            .add_note(
                actor,
                id,
                &act.kind,
                &act.body,
                Some(act.to.trim()).filter(|to| !to.is_empty()),
                None,
            )
            .map(|_| None),
        Action::Assign => update(Patch {
            assignee: Some(Some(actor.id.to_string())),
            ..Patch::default()
        }),
        Action::Unassign => update(Patch {
            assignee: Some(None),
            ..Patch::default()
        }),
        Action::Delegate => {
            let copy = &crate::ui::web::app::words().messages.app.delegate;
            let to = act.to.trim();
            if !crate::agenticff::valid_name(to) && !(to.starts_with("@agent:") && to.len() <= 256)
            {
                return Err(crate::agenticff::fail("invalid", copy.invalid.clone()));
            }
            // The assignee and the note saying so, in one transaction.
            board
                .delegate(actor, id, act.version, to, &copy.note)
                .map(|_| None)
        }
        Action::Close => {
            let from = if act.from.is_empty() {
                if act.request_id.is_some() {
                    return Err(crate::agenticff::fail(
                        "invalid",
                        "reload the close form before submitting",
                    ));
                }
                board.get(id)?.ticket.state
            } else {
                act.from.clone()
            };
            // Done when the workflow goes there from here, else its first closed state that it does.
            let to = ["done".to_string()]
                .into_iter()
                .chain(
                    workflow
                        .states
                        .iter()
                        .filter(|s| s.kind == StateKind::Done)
                        .map(|s| s.key.clone()),
                )
                .find(|to| workflow.is_done(to) && workflow.allows(&from, to))
                .unwrap_or_else(|| "done".into());
            update(Patch {
                state: Some(to),
                ..Patch::default()
            })
            .map(|_| Some(from))
        }
        // Back where it was, or to the queue when the workflow reopens only there, while the
        // window is open by the database's clock (`HostedBoard::undo_close`).
        Action::Undo => {
            let from = if act.from.is_empty() {
                closed_from(board, &workflow, id)?
            } else {
                act.from.clone()
            };
            board
                .undo_close(actor, id, act.version, &from)
                .map(|_| None)
        }
        Action::Reopen => {
            if !workflow.is_done(&board.get(id)?.ticket.state) {
                return Err(crate::agenticff::fail(
                    "invalid",
                    format!("{id} is open; only a closed ticket opens again"),
                ));
            }
            update(Patch {
                state: Some(queue()),
                ..Patch::default()
            })
        }
        Action::Hand => update(Patch {
            state: Some(queue()),
            assignee: Some(None),
            ..Patch::default()
        }),
    }
}

/// The state ticket `id` was last closed from, as its chain records it: what Undo goes back to
/// when nothing carries it (the app's Undo). Empty when the chain holds no close, and then the
/// store reopens it in the workflow's first state.
fn closed_from(board: &Board, workflow: &Workflow, id: &str) -> BridgeResult<String> {
    let updates = board.events_matching(&EventFilter {
        ticket: Some(id.to_string()),
        action_prefix: Some(actions::TICKET_UPDATED.to_string()),
        descending: true,
        limit: Some(50),
        ..EventFilter::default()
    })?;
    Ok(updates
        .iter()
        .find_map(|event| {
            let to = event.data.get("to")?.as_str()?;
            let from = event.data.get("from")?.as_str()?;
            workflow.is_done(to).then(|| from.to_string())
        })
        .unwrap_or_default())
}

/// The board `project` names on which `subject` decides approvals: a person on it
/// (`Hub::approval_board`), from a tenant that is let in.
pub(crate) fn decider(
    state: &AppState,
    subject: &Subject,
    project: &str,
) -> Result<Arc<Board>, Refused> {
    if let Some(refused) = state.hub.waiting_refusal(subject) {
        return Err(Refused::Waiting(refused));
    }
    state
        .hub
        .approval_board(subject, project)
        .map_err(|error| match error.code.as_str() {
            "humans_only" => Refused::NotPermitted(error.message),
            _ => unopened(error),
        })
}

/// A person's answer to one approval.
pub(crate) struct Answer {
    pub(crate) verdict: Verdict,
    /// The version the person saw: an approval changed since is refused (`approval_changed`).
    pub(crate) version: i64,
    pub(crate) note: String,
    /// "Approve and allow": this exact step ahead of time for this many days as well, unless
    /// the person set its kind to always ask them.
    pub(crate) allow_days: Option<u32>,
}

/// `subject` answers approval `id` on board `project`: approved or denied, and with
/// `allow_days` the same exact step approved ahead of time, in one transaction.
pub(crate) async fn decide(
    state: &AppState,
    subject: &Subject,
    project: &str,
    id: &str,
    answer: Answer,
) -> Result<ApprovalStatus, Refused> {
    let board = decider(state, subject, project)?;
    let preferences = crate::identity::web::me::of(state, subject).await;
    let me = subject.id.clone();
    let wanted = id.to_string();
    let result = tokio::task::spawn_blocking(move || {
        let actor = Actor::human(&me);
        let version = answer.version;
        // Whether it has a kind is the store's to read; the preference is the person's.
        match answer.allow_days {
            Some(days) if answer.verdict == Verdict::Approved => {
                let asked = board.approval_status(&wanted)?;
                if asked
                    .kind
                    .as_deref()
                    .is_some_and(|kind| preferences.always_asks(kind))
                {
                    board.decide_approval(&actor, &wanted, version, answer.verdict, &answer.note)
                } else {
                    board
                        .decide_and_allow(
                            &actor,
                            &wanted,
                            version,
                            &answer.note,
                            days.min(MAX_STANDING_DAYS),
                        )
                        .map(|(decided, _)| decided)
                }
            }
            _ => board.decide_approval(&actor, &wanted, version, answer.verdict, &answer.note),
        }
    })
    .await
    .unwrap_or_else(|_| Err(not_answered()));
    let target = match &result {
        Ok(decided) => format!("{id} {}", decided.status),
        Err(_) => id.to_string(),
    };
    audited(state, subject, "approval_decide", project, &target, &result).await;
    result.map_err(Refused::Board)
}

/// `subject` ends the standing approval `id` on board `project` at once.
pub(crate) async fn revoke(
    state: &AppState,
    subject: &Subject,
    project: &str,
    id: &str,
) -> Result<Standing, Refused> {
    let board = decider(state, subject, project)?;
    let me = subject.id.clone();
    let standing = id.to_string();
    let result =
        tokio::task::spawn_blocking(move || board.revoke_standing(&Actor::human(&me), &standing))
            .await
            .unwrap_or_else(|_| Err(not_answered()));
    audited(state, subject, "approval_revoke", project, id, &result).await;
    result.map_err(Refused::Board)
}

/// Why a board named for a person did not open: not theirs, or not answering.
fn unopened(error: BridgeError) -> Refused {
    match error.code.as_str() {
        "unknown_board" | "not_granted" => Refused::UnknownBoard,
        _ => Refused::Unavailable(error),
    }
}

/// A board call that never came back (its blocking task ended).
pub(crate) fn not_answered() -> BridgeError {
    BridgeError::new("board_store", "the board did not answer")
}

/// One audit line for a person's write, after it (rule 12, G7): `tool` is the MCP tool for the
/// same intent, the project the place, `target` what it touched.
pub(crate) async fn audited<T>(
    state: &AppState,
    subject: &Subject,
    tool: &str,
    project: &str,
    target: &str,
    result: &BridgeResult<T>,
) {
    let outcome = match result {
        Ok(_) => "ok",
        Err(error) => error.code.as_str(),
    };
    state
        .hub
        .record_completion(subject, tool, project, target, outcome)
        .await;
}
