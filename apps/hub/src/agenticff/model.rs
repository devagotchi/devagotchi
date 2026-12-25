//! AgenticFF for a person, as the app's typed API gives it (`agenticff/app/http.rs`): their
//! boards and the agents at work on them, one board's tickets, one ticket's whole story, and
//! the approvals that wait for them with the steps they approved ahead of time. The app's
//! screens (`apps/web/src/routes/(space)/agenticff/`) are drawn from these, phone first.
//!
//! These are the screen's shapes, made from AgenticFF's own (`devagotchi_agenticff::Ticket`,
//! `Note`, `Event`, `Standing`, `Suggestion`): times are milliseconds since the epoch, as the
//! board keeps them; `server_now` is the hub's clock, so a page counts heartbeats against it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The app's approvals screen: where a person is sent to answer one (the asks list, a push).
pub const APPROVALS_PATH: &str = "/agenticff/approvals";

/// The approvals screen at one approval: `/agenticff/approvals#<project>-<id>`.
pub fn approval_page(project: &str, id: &str) -> String {
    format!("{APPROVALS_PATH}#{project}-{id}")
}

/// `agenticff_boards_list`: every board the person works on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BoardsAnswer {
    pub boards: Vec<BoardSummary>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub server_now: i64,
}

/// One board at a glance: what it holds, who works on it now, and what waits for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BoardSummary {
    /// The project the board belongs to: what every other call names it by.
    pub project: String,
    /// Its name as the person gave it; the project when it has none.
    pub name: String,
    /// Tickets not closed.
    pub open: u32,
    /// Tickets an agent holds now.
    pub working: u32,
    /// Open tickets that wait on another (`blocks`).
    pub blocked: u32,
    /// Open tickets nobody holds and nothing blocks: what an agent takes next.
    pub ready: u32,
    /// Approvals on this board that wait for the person.
    pub waiting_on_you: u32,
    /// Tickets closed in the last 24 hours.
    pub done_today: u32,
    /// When anything on it last changed.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub updated_at: Option<i64>,
    pub agents: Vec<AgentAtWork>,
}

/// An agent holding a ticket: who, on what, and whether it is still alive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AgentAtWork {
    /// Who holds it, as the board names them (`claude`, `codex`, a person).
    pub holder: String,
    pub ticket: String,
    pub title: String,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub heartbeat_at: Option<i64>,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub lease_expires_at: Option<i64>,
    /// Its lease lapsed: it stopped answering and the ticket goes back to ready.
    pub lease_expired: bool,
    /// Where it works, as one line (`dabo · prod · github.com/x/y · claude (session …)`).
    pub anchor: Option<String>,
}

/// Which board: the path's `{project}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BoardRef {
    pub project: String,
}

/// `agenticff_board_get`: one board's tickets, open first, and the agents at work on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BoardAnswer {
    pub board: BoardSummary,
    /// Up to 500, open ones first by priority, then the most recently closed.
    pub tickets: Vec<TicketCard>,
    /// The board's last event, for reading on from it (`/api/v1/stream`).
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub head_seq: i64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub server_now: i64,
    /// The signed-in person as the board names them: the principal a `holder`, an `assignee`,
    /// a note's `author` or a `granted_by` is when it is them ("Held by me", their own notes).
    pub you: String,
}

/// One ticket as a card in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TicketCard {
    pub id: String,
    /// `task`, `bug`, `approval`, …, as the board names its kinds.
    pub kind: String,
    pub title: String,
    /// `open`, `in_progress`, `blocked`, `closed`, …, as the board names its states.
    pub state: String,
    /// 0 is the most urgent.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub priority: i64,
    pub labels: Vec<String>,
    pub holder: Option<String>,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub heartbeat_at: Option<i64>,
    pub lease_expired: bool,
    /// The open tickets it waits on.
    pub blocked_by: Vec<String>,
    pub anchor: Option<String>,
    /// How many times this same failure was seen (1 for a plain ticket).
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub occurrences: i64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub updated_at: i64,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub closed_at: Option<i64>,
}

/// Which ticket: the path's `{project}` and `{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TicketRef {
    pub project: String,
    pub id: String,
}

/// `agenticff_ticket_get`: one ticket's whole story.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TicketAnswer {
    pub project: String,
    pub ticket: TicketDetail,
    /// Oldest first.
    pub notes: Vec<NoteView>,
    /// What happened to it, newest first, up to 200.
    pub events: Vec<EventView>,
    /// The tickets it waits on, and those that wait on it.
    pub depends_on: Vec<TicketLink>,
    pub dependents: Vec<TicketLink>,
    pub children: Vec<TicketLink>,
    /// Whether this person may write a note on it, close it or open it again.
    pub can_change: bool,
    /// Until when a close just made may be undone (`to: undo_close`), on the hub's clock.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub undo_until: Option<i64>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub server_now: i64,
    /// The signed-in person as the board names them: the principal a `holder`, an `assignee`,
    /// a note's `author` or a `granted_by` is when it is them ("Held by me", their own notes).
    pub you: String,
}

/// A ticket in full: its card, what it says, and who made it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TicketDetail {
    pub card: TicketCard,
    /// Markdown, as its author wrote it.
    pub description: String,
    pub assignee: Option<String>,
    pub parent: Option<String>,
    pub created_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub created_at: i64,
    /// Its version, which a change names so it never overwrites one it did not see.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub version: i64,
    /// An approval's what, why and undo, when it reads only one way (`approval::parts`).
    pub approval: Option<ApprovalParts>,
}

/// Another ticket a ticket is linked to, with its title and state so the link reads alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TicketLink {
    pub id: String,
    pub title: String,
    pub state: String,
    /// `blocks`, `parent`, `related`, `discovered-from`, `duplicates`, `supersedes`.
    pub kind: String,
}

/// A note on a ticket: an agent's progress, a hand-off, a person's word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct NoteView {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: i64,
    pub author: String,
    /// `note`, `handoff`, `progress`, …, as the board names its note kinds.
    pub kind: String,
    /// Markdown.
    pub body: String,
    /// For whom, when it was left for one principal (a hand-off).
    pub to: Option<String>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: i64,
}

/// One thing that happened to a ticket, in words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventView {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: i64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: i64,
    pub actor: String,
    /// The board's action name (`claim`, `heartbeat`, `release`, `complete`, `note`, …).
    pub action: String,
}

/// A person's word on a ticket: a comment, a question, a hand-off, a decision or a review,
/// addressed to everyone on it or to one agent, whose inbox it reaches on its next call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct NoteAdd {
    pub project: String,
    pub id: String,
    /// `note`, `question`, `handoff`, `decision` or `review`.
    pub kind: String,
    /// Markdown, 1 to 10,000 characters.
    pub body: String,
    /// The principal it is for (`claude`, `codex`, a person); absent for everyone on it.
    pub to: Option<String>,
}

/// A person changing a ticket: closing it (undone within ten seconds, `TicketAnswer::undo_until`),
/// opening it again, or taking it on themselves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct TicketChange {
    pub project: String,
    pub id: String,
    /// `close`, `undo_close`, `reopen`, `assign_me` or `unassign`.
    pub to: String,
    /// The version the person saw (`TicketDetail::version`): a ticket changed since is refused.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub version: i64,
}

/// `agenticff_approvals_list`: what waits for the person's yes or no, on every board, and what
/// they approved ahead of time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ApprovalsAnswer {
    /// Oldest first: the one asked longest ago waits longest.
    pub waiting: Vec<ApprovalView>,
    /// The steps approved ahead of time that still hold.
    pub standing: Vec<StandingView>,
    /// Steps the person keeps approving and never denies: worth approving ahead of time.
    pub suggestions: Vec<SuggestionView>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub server_now: i64,
}

/// One approval an agent asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ApprovalView {
    pub project: String,
    pub id: String,
    pub title: String,
    /// What, why and how to undo it; absent when the description does not read one way, and
    /// then `description` is shown whole and it cannot be approved ahead of time.
    pub parts: Option<ApprovalParts>,
    pub description: String,
    pub asked_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub asked_at: i64,
    /// The kind of step and its one target, from its labels.
    pub kind: Option<String>,
    pub target: Option<String>,
    /// Whether "always in this project" may be given for it.
    pub can_always: bool,
    /// Its version, which an answer names (`ApprovalDecide::version`), so one that changed since
    /// the person saw it is shown to them again before it is answered.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub version: i64,
}

/// An approval's three parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ApprovalParts {
    /// The exact step.
    pub what: String,
    pub why: String,
    pub undo: String,
}

/// The person's answer to one approval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ApprovalDecide {
    pub project: String,
    pub id: String,
    pub approve: bool,
    /// With `approve`: this exact step, on this board, from now on (a standing approval).
    pub always: bool,
    /// The version the person saw (`ApprovalView::version`): an approval changed since is refused.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub version: i64,
}

/// One exact step approved ahead of time on one board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StandingView {
    pub project: String,
    /// `st-` and 8 hex digits.
    pub id: String,
    pub kind: String,
    pub target: Option<String>,
    pub what: String,
    pub granted_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub granted_at: i64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub expires_at: i64,
}

/// A step worth approving ahead of time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SuggestionView {
    pub project: String,
    pub kind: String,
    pub target: Option<String>,
    pub what: String,
    /// Approved this many times in the last 30 days, never denied.
    pub approved: u32,
}

/// Ending one standing approval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StandingRevoke {
    pub project: String,
    pub id: String,
}
