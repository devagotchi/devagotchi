//! The approvals screen's typed endpoints (`.ai/engine/patterns/api.md`), as the person answers from
//! the app; the approvals page the hub draws (`/approvals`) answers through the same
//! `agenticff::service`, so both write the same audit line.
//!
//! - [`AGENTICFF_APPROVALS_LIST`]: what waits for their yes or no, and what they approved ahead.
//! - [`AGENTICFF_APPROVAL_DECIDE`]: yes, no, or yes always in this project.
//! - [`AGENTICFF_STANDING_REVOKE`]: ending a step approved ahead of time.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::service;
use crate::{
    AppState,
    agenticff::{
        app::http::{Missing, READ, answer, invalid, person, refusal, unavailable},
        approval::Verdict,
        model::{APPROVALS_PATH, ApprovalDecide, StandingRevoke},
        service::{self as acts, Answer},
    },
    identity::{Subject, http::refuse},
};

/// A person's answer: an agent never approves its own request.
const DECIDES: Ai =
    Ai::PersonOnly("only the person answers an approval or ends one given ahead of time");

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
    gate: None,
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
        "version_conflict",
        "cannot_always",
        "issuer_unavailable",
    ],
    ai: DECIDES,
    gate: None,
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
    gate: None,
};

pub(in crate::agenticff::app) fn routes() -> Router<AppState> {
    Router::new()
        .route(AGENTICFF_APPROVALS_LIST.path, get(approvals_list))
        .route(AGENTICFF_APPROVAL_DECIDE.path, post(approval_decide))
        .route(AGENTICFF_STANDING_REVOKE.path, post(standing_revoke))
}

const NO_APPROVAL: Missing = Missing {
    code: "unknown_ticket",
    message: "There is no such approval on this board.",
};
const NO_STANDING: Missing = Missing {
    code: "unknown_standing",
    message: "Nothing approved ahead of time on this board has that id now.",
};

/// [`AGENTICFF_APPROVALS_LIST`].
pub async fn approvals_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match person(&state, &headers, false, APPROVALS_PATH).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    match service::approvals(&state, &me).await {
        Ok(approvals) => answer(approvals),
        Err(error) => unavailable(&error, APPROVALS_PATH),
    }
}

/// [`AGENTICFF_APPROVAL_DECIDE`]: the approvals page's Approve, Deny, and Approve and allow.
/// It answers the approval as the person saw it: one answered already, or changed since, is
/// refused, never answered twice.
pub async fn approval_decide(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ApprovalDecide>, JsonRejection>,
) -> Response {
    let me = match person(&state, &headers, true, APPROVALS_PATH).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    let Ok(Json(decision)) = input else {
        return invalid(
            "Send the answer as its project, id, approve, always and version.",
            APPROVALS_PATH,
        );
    };
    if decision.always && !decision.approve {
        return invalid(
            "Always goes with approve: deny this one, or approve it always.",
            APPROVALS_PATH,
        );
    }
    let allow_days = if decision.always {
        match service::always_days(&state, &me, &decision.project, &decision.id).await {
            Ok(Some(days)) => Some(days),
            Ok(None) => {
                return refuse(
                    StatusCode::CONFLICT,
                    "cannot_always",
                    "This step cannot be approved ahead of time: it names no kind of step, does not read as one exact command, or you set its kind to always ask you. Approve it once.",
                    APPROVALS_PATH,
                );
            }
            Err(refused) => return refusal(refused, &NO_APPROVAL, APPROVALS_PATH),
        }
    } else {
        None
    };
    let given = Answer {
        verdict: if decision.approve {
            Verdict::Approved
        } else {
            Verdict::Denied
        },
        version: decision.version,
        note: String::new(),
        allow_days,
    };
    match acts::decide(&state, &me, &decision.project, &decision.id, given).await {
        Ok(_) => approvals_now(&state, &me).await,
        Err(refused) => refusal(refused, &NO_APPROVAL, APPROVALS_PATH),
    }
}

/// [`AGENTICFF_STANDING_REVOKE`]: the approvals page's Stop.
pub async fn standing_revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<StandingRevoke>, JsonRejection>,
) -> Response {
    let me = match person(&state, &headers, true, APPROVALS_PATH).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    let Ok(Json(standing)) = input else {
        return invalid(
            "Send the project and the id of what to end.",
            APPROVALS_PATH,
        );
    };
    match acts::revoke(&state, &me, &standing.project, &standing.id).await {
        Ok(_) => approvals_now(&state, &me).await,
        Err(refused) => refusal(refused, &NO_STANDING, APPROVALS_PATH),
    }
}

/// What waits for the person after their answer.
async fn approvals_now(state: &AppState, me: &Subject) -> Response {
    match service::approvals(state, me).await {
        Ok(approvals) => answer(approvals),
        Err(error) => {
            tracing::error!(target: "hub", "agenticff app: approvals after an answer: {error}");
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "Done, but the hub could not read your approvals back just now. Open them again to see them.",
                APPROVALS_PATH,
            )
        }
    }
}
