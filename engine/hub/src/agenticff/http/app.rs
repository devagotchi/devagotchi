//! AgenticFF's typed endpoints for the person's app (`.ai/patterns/api.md`), drawn phone first
//! in `ui/src/routes/(app)/agenticff/`: their boards with the agents at work, one board's
//! tickets, one ticket's story with a note or a close, and the approvals that wait for them.
//! Who is asking comes from the browser's session, never from the request; a change comes only
//! from this hub's own pages. The JSON task API beside it (`/api/v1/tasks`, `/claim-next`,
//! `/stream`) stays what agents and the command line call.
//!
//! - [`AGENTICFF_BOARDS_LIST`]: every board the person works on, at a glance.
//! - [`AGENTICFF_BOARD_GET`]: one board's tickets and the agents at work on it.
//! - [`AGENTICFF_TICKET_GET`]: one ticket's whole story.
//! - [`AGENTICFF_TICKET_NOTE`]: the person's note on a ticket.
//! - [`AGENTICFF_TICKET_CHANGE`]: the person closing a ticket or opening it again.
//! - [`AGENTICFF_APPROVALS_LIST`]: what waits for their yes or no, and what they approved ahead.
//! - [`AGENTICFF_APPROVAL_DECIDE`]: yes, no, or yes always in this project.
//! - [`AGENTICFF_STANDING_REVOKE`]: ending a step approved ahead of time.

use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

/// A person's own board on their own screen; agents use the board's tools.
const OWN: Ai = Ai::PersonOnly(
    "the person's own view of their boards; agents read and change boards through the board_* tools",
);
/// A person's answer: an agent never approves its own request.
const DECIDES: Ai =
    Ai::PersonOnly("only the person answers an approval or ends one given ahead of time");

const READ: &[&str] = &[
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
        "issuer_unavailable",
    ],
    ai: OWN,
};

/// `agenticff_approvals_list`: what waits for the person's yes or no, on every board, and what
/// they approved ahead of time.
pub const AGENTICFF_APPROVALS_LIST: Endpoint = Endpoint {
    name: "agenticff_approvals_list",
    method: HttpMethod::Get,
    path: "/api/v1/agenticff/approvals",
    input: None,
    output: "ApprovalsAnswer",
    refusals: READ,
    ai: DECIDES,
};

/// `agenticff_approval_decide`: yes, no, or yes always in this project.
pub const AGENTICFF_APPROVAL_DECIDE: Endpoint = Endpoint {
    name: "agenticff_approval_decide",
    method: HttpMethod::Post,
    path: "/api/v1/agenticff/approvals/decide",
    input: Some("ApprovalDecide"),
    output: "ApprovalsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_board",
        "unknown_ticket",
        "already_decided",
        "cannot_always",
        "issuer_unavailable",
    ],
    ai: DECIDES,
};

/// `agenticff_standing_revoke`: ending a step approved ahead of time.
pub const AGENTICFF_STANDING_REVOKE: Endpoint = Endpoint {
    name: "agenticff_standing_revoke",
    method: HttpMethod::Post,
    path: "/api/v1/agenticff/approvals/standing/revoke",
    input: Some("StandingRevoke"),
    output: "ApprovalsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_board",
        "unknown_standing",
        "issuer_unavailable",
    ],
    ai: DECIDES,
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
