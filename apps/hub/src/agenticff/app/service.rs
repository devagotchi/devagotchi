//! What the app's AgenticFF screens are drawn from (`super::http`): the person's boards at a
//! glance, one board's tickets and one ticket's whole story (the approvals: `super::approvals`).
//! Each is read from the boards as the board tools read them, opened for the person by the one
//! resolver (`Hub::board_access`), and shaped as `agenticff::model` says.

use std::{cmp::Reverse, collections::HashMap, sync::Arc};

use devagotchi_contracts::{BridgeError, BridgeResult};

use crate::{
    AppState,
    agenticff::{
        Board, Event, EventFilter, Filter, Note, Ticket, UNDO_MS, Workflow, approval,
        model::{
            AgentAtWork, ApprovalParts, BoardAnswer, BoardSummary, BoardsAnswer, EventView,
            NoteView, TicketAnswer, TicketCard, TicketDetail, TicketLink,
        },
        service::not_answered,
    },
    commercial::tenancy::orgs::Role,
    identity::Subject,
};

/// The most tickets a board's screen lists.
const MAX_TICKETS: usize = 500;
/// The most events a ticket's story lists.
const MAX_EVENTS: usize = 200;
const DAY_MS: i64 = 86_400_000;

/// Why a board or a ticket was not read.
pub(crate) enum Unread {
    /// No board of that name that this person reaches.
    UnknownBoard,
    /// No ticket of that id on the board.
    UnknownTicket,
    /// The board could not be read.
    Unavailable(BridgeError),
}

/// The hub's clock, which the screens count heartbeats and the undo window against.
pub(super) fn now() -> i64 {
    (crate::agenticff::system_clock())()
}

/// A board read, on a blocking worker: the board's calls are synchronous.
pub(super) async fn blocking<T: Send + 'static>(
    read: impl FnOnce() -> BridgeResult<T> + Send + 'static,
) -> BridgeResult<T> {
    tokio::task::spawn_blocking(read)
        .await
        .unwrap_or_else(|_| Err(not_answered()))
}

/// The board `project` names for `subject`, and what they are on it.
fn open(state: &AppState, subject: &Subject, project: &str) -> Result<(Arc<Board>, Role), Unread> {
    match state.hub.board_access(subject, project) {
        Ok((board, _, role)) => Ok((board, role)),
        Err(error) if matches!(error.code.as_str(), "unknown_board" | "not_granted") => {
            Err(Unread::UnknownBoard)
        }
        Err(error) => Err(Unread::Unavailable(error)),
    }
}

/// Every board `subject` works on, at a glance, in the resolver's order (`Hub::board_names`):
/// the account's own first, then the shared ones and its organisations'.
pub(crate) async fn boards(state: &AppState, subject: &Subject) -> BridgeResult<BoardsAnswer> {
    let now = now();
    let names = names(state, subject).await?;
    let mut boards = Vec::new();
    for project in state.hub.board_names(subject)? {
        let (board, role) = match open(state, subject, &project) {
            Ok(opened) => opened,
            // Its grant ended between the two reads.
            Err(Unread::UnknownBoard | Unread::UnknownTicket) => continue,
            Err(Unread::Unavailable(error)) => return Err(error),
        };
        let decides = state.hub.person_decides(role);
        let glance = blocking(move || Glance::read(&board, decides)).await?;
        let name = names
            .get(&project)
            .cloned()
            .unwrap_or_else(|| project.clone());
        boards.push(glance.summary(project, name, now));
    }
    Ok(BoardsAnswer {
        boards,
        server_now: now,
    })
}

/// One board: its summary, and its tickets, open ones first by priority (the board's own order)
/// then the most recently closed, up to [`MAX_TICKETS`].
pub(crate) async fn board(
    state: &AppState,
    subject: &Subject,
    project: &str,
) -> Result<BoardAnswer, Unread> {
    let now = now();
    let (board, role) = open(state, subject, project)?;
    let names = names(state, subject).await.map_err(Unread::Unavailable)?;
    let decides = state.hub.person_decides(role);
    let glance = blocking(move || Glance::read(&board, decides))
        .await
        .map_err(Unread::Unavailable)?;
    let (open, mut closed): (Vec<&Ticket>, Vec<&Ticket>) = glance
        .tickets
        .iter()
        .partition(|ticket| !glance.workflow.is_done(&ticket.state));
    closed.sort_by_key(|ticket| Reverse(ticket.closed_at));
    let tickets = open
        .into_iter()
        .chain(closed)
        .take(MAX_TICKETS)
        .map(card)
        .collect();
    let name = names
        .get(project)
        .cloned()
        .unwrap_or_else(|| project.to_string());
    Ok(BoardAnswer {
        head_seq: glance.head.as_ref().map_or(0, |event| event.seq),
        board: glance.summary(project.to_string(), name, now),
        tickets,
        server_now: now,
        you: you(subject),
    })
}

/// The person as the board names them: every act of theirs is `Actor::human(&subject.id)`
/// (`agenticff::service`), so they hold, are assigned, write and grant as their account's id.
fn you(subject: &Subject) -> String {
    subject.id.clone()
}

/// The names the person gave their own boards, by project (`Hub::owned_projects`). A hub that
/// keeps no account boards, or a caller with none of its own, names none.
async fn names(state: &AppState, subject: &Subject) -> BridgeResult<HashMap<String, String>> {
    let mut names = HashMap::new();
    let mut after: Option<String> = None;
    loop {
        let mut page = match state
            .hub
            .owned_projects(subject, false, after.as_deref())
            .await
        {
            Ok(page) => page,
            Err(error)
                if matches!(
                    error.code.as_str(),
                    "not_offered" | "humans_only" | "early_access"
                ) =>
            {
                break;
            }
            Err(error) => return Err(error),
        };
        let more = page.len() > 100;
        page.truncate(100);
        after = page
            .last()
            .map(|project| format!("{}/{}", project.id, project.board_id));
        names.extend(page.into_iter().map(|project| (project.id, project.name)));
        if !more {
            break;
        }
    }
    Ok(names)
}

/// What a board's summary is counted from.
struct Glance {
    /// Its last event: the cursor to read on from, and when it last changed.
    head: Option<Event>,
    /// Every ticket on it but its approvals, which wait on the approvals screen.
    tickets: Vec<Ticket>,
    workflow: Workflow,
    /// Its approvals waiting for the person, when they decide on it.
    waiting: usize,
}

impl Glance {
    fn read(board: &Board, decides: bool) -> BridgeResult<Self> {
        // The cursor first: a change made while the tickets are read is then after it.
        let head = board
            .events_matching(&EventFilter {
                descending: true,
                limit: Some(1),
                ..EventFilter::default()
            })?
            .into_iter()
            .next();
        let tickets = board
            .list(&Filter {
                limit: Some(usize::MAX),
                ..Filter::default()
            })?
            .into_iter()
            .filter(|ticket| ticket.kind != approval::KIND)
            .collect();
        let waiting = if decides {
            board.pending_approvals()?.len()
        } else {
            0
        };
        Ok(Self {
            head,
            tickets,
            workflow: board.workflow()?,
            waiting,
        })
    }

    fn summary(&self, project: String, name: String, now: i64) -> BoardSummary {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let open: Vec<&Ticket> = self
            .tickets
            .iter()
            .filter(|ticket| !self.workflow.is_done(&ticket.state))
            .collect();
        let tally = |keep: &dyn Fn(&Ticket) -> bool| count(open.iter().filter(|t| keep(t)).count());
        BoardSummary {
            project,
            name,
            open: count(open.len()),
            working: tally(&held),
            blocked: tally(&|ticket| !ticket.blocked_by.is_empty()),
            ready: tally(&|ticket| ready(&self.workflow, ticket)),
            waiting_on_you: count(self.waiting),
            done_today: count(
                self.tickets
                    .iter()
                    .filter(|ticket| self.workflow.is_done(&ticket.state))
                    .filter(|ticket| ticket.closed_at.is_some_and(|at| at > now - DAY_MS))
                    .count(),
            ),
            updated_at: self.head.as_ref().map(|event| event.at),
            agents: self
                .tickets
                .iter()
                .filter(|ticket| ticket.holder.is_some())
                .map(agent)
                .collect(),
        }
    }
}

/// Held now: an agent holds it and its lease has not lapsed.
fn held(ticket: &Ticket) -> bool {
    ticket.holder.is_some() && !ticket.lease_expired
}

/// What an agent takes next, as the board's own `ready` reads it (`HostedBoard::list_in`):
/// nobody holds it (or its lease lapsed), it waits in a lane's queue, nothing open blocks it.
fn ready(workflow: &Workflow, ticket: &Ticket) -> bool {
    !held(ticket)
        && (workflow.lane_by_queue(&ticket.state).is_some() || ticket.lease_expired)
        && ticket.blocked_by.is_empty()
}

/// One ticket's whole story: the ticket, its notes, its events newest first (up to
/// [`MAX_EVENTS`]), the tickets it is linked to, and what the person may do with it.
pub(crate) async fn ticket(
    state: &AppState,
    subject: &Subject,
    project: &str,
    id: &str,
) -> Result<TicketAnswer, Unread> {
    let (board, role) = open(state, subject, project)?;
    let wanted = id.to_string();
    let read = blocking(move || {
        let view = board.get(&wanted)?;
        let events = board.events_matching(&EventFilter {
            ticket: Some(wanted),
            descending: true,
            limit: Some(MAX_EVENTS),
            ..EventFilter::default()
        })?;
        // Each linked ticket's title and state, so a link reads alone.
        let mut linked: HashMap<String, (String, String)> = HashMap::new();
        let others = (view.deps.iter().map(|dep| &dep.depends_on))
            .chain(view.dependents.iter().map(|dep| &dep.ticket))
            .chain(view.children.iter());
        for other in others {
            if linked.contains_key(other) {
                continue;
            }
            match board.get(other) {
                Ok(view) => {
                    linked.insert(other.clone(), (view.ticket.title, view.ticket.state));
                }
                // A link to a ticket the board no longer has: its id alone.
                Err(error) if error.code == "not_found" => {}
                Err(error) => return Err(error),
            }
        }
        Ok((view, events, linked))
    })
    .await;
    let (view, events, linked) = match read {
        Ok(read) => read,
        Err(error) if error.code == "not_found" => return Err(Unread::UnknownTicket),
        Err(error) => return Err(Unread::Unavailable(error)),
    };
    let link = |id: &str, kind: &str| {
        let (title, state) = linked.get(id).cloned().unwrap_or_default();
        TicketLink {
            id: id.to_string(),
            title,
            state,
            kind: kind.to_string(),
        }
    };
    let now = now();
    let can_change = role.is_person();
    let ticket = &view.ticket;
    Ok(TicketAnswer {
        project: project.to_string(),
        ticket: TicketDetail {
            card: card(ticket),
            description: ticket.description.clone(),
            assignee: ticket.assignee.clone(),
            parent: ticket.parent.clone(),
            created_by: ticket.created_by.clone(),
            created_at: ticket.created_at,
            version: ticket.version,
            approval: (ticket.kind == approval::KIND)
                .then(|| approval::parts(&ticket.description).map(parts))
                .flatten(),
        },
        notes: view.notes.iter().map(note).collect(),
        events: events.iter().map(event).collect(),
        depends_on: (view.deps.iter())
            .map(|dep| link(&dep.depends_on, dep.kind.as_str()))
            .collect(),
        dependents: (view.dependents.iter())
            .map(|dep| link(&dep.ticket, dep.kind.as_str()))
            .collect(),
        children: (view.children.iter())
            .map(|child| link(child, "parent"))
            .collect(),
        can_change,
        undo_until: ticket
            .closed_at
            .map(|closed| closed + UNDO_MS)
            .filter(|until| can_change && now < *until),
        server_now: now,
        you: you(subject),
    })
}

/// An approval's what, why and undo, as the screens show them.
pub(super) fn parts((what, why, undo): (&str, &str, &str)) -> ApprovalParts {
    ApprovalParts {
        what: what.to_string(),
        why: why.to_string(),
        undo: undo.to_string(),
    }
}

fn card(ticket: &Ticket) -> TicketCard {
    TicketCard {
        id: ticket.id.clone(),
        kind: ticket.kind.clone(),
        title: ticket.title.clone(),
        state: ticket.state.clone(),
        priority: ticket.priority,
        labels: ticket.labels.clone(),
        holder: ticket.holder.clone(),
        heartbeat_at: ticket.heartbeat_at,
        lease_expired: ticket.lease_expired,
        blocked_by: ticket.blocked_by.clone(),
        anchor: ticket.anchor_line(),
        occurrences: ticket.occurrences,
        updated_at: ticket.updated_at,
        closed_at: ticket.closed_at,
    }
}

fn agent(ticket: &Ticket) -> AgentAtWork {
    AgentAtWork {
        holder: ticket.holder.clone().unwrap_or_default(),
        ticket: ticket.id.clone(),
        title: ticket.title.clone(),
        heartbeat_at: ticket.heartbeat_at,
        lease_expires_at: ticket.lease_expires_at,
        lease_expired: ticket.lease_expired,
        anchor: ticket.anchor_line(),
    }
}

fn note(note: &Note) -> NoteView {
    NoteView {
        seq: note.seq,
        author: note.author.clone(),
        kind: note.kind.clone(),
        body: note.body.clone(),
        to: note.to_principal.clone(),
        at: note.created_at,
    }
}

fn event(event: &Event) -> EventView {
    EventView {
        seq: event.seq,
        at: event.at,
        actor: event.actor.clone(),
        action: event.action.clone(),
    }
}
