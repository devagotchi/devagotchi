//! What the approvals screen is drawn from (`super::http`): the approvals page's own reads
//! (`web::approvals::pending`, `ahead`), shaped as `agenticff::model` says, and whether "always
//! in this project" may be given for one.

use devagotchi_contracts::BridgeResult;

use crate::{
    AppState,
    agenticff::{
        app::service::{blocking, now, parts},
        approval::{self, ApprovalStatus},
        model::{ApprovalView, ApprovalsAnswer, StandingView, SuggestionView},
        service::{Refused, decider},
        web::approvals::{ahead::ahead, pending},
    },
    identity::{Subject, preferences::Preferences},
};

/// What waits for `subject`'s yes or no on every board they decide on, the one asked longest
/// ago first, and what they approved ahead of time there and keep approving.
pub(super) async fn approvals(
    state: &AppState,
    subject: &Subject,
) -> BridgeResult<ApprovalsAnswer> {
    let preferences = crate::identity::web::me::of(state, subject).await;
    let mut waiting = pending(state, subject).await?;
    waiting.sort_by_key(|(_, asked)| asked.requested_at);
    let ahead = ahead(state, subject, &preferences).await?;
    Ok(ApprovalsAnswer {
        waiting: waiting
            .into_iter()
            .map(|(project, asked)| approval_view(project, asked, &preferences))
            .collect(),
        standing: (ahead.iter())
            .flat_map(|board| {
                board.standing.iter().map(|standing| StandingView {
                    project: board.project.clone(),
                    id: standing.id.clone(),
                    kind: standing.kind.clone(),
                    target: standing.target.clone(),
                    what: standing.what.clone(),
                    granted_by: standing.granted_by.clone(),
                    granted_at: standing.granted_at,
                    expires_at: standing.expires_at,
                })
            })
            .collect(),
        suggestions: (ahead.iter())
            .flat_map(|board| {
                board.suggestions.iter().map(|offer| SuggestionView {
                    project: board.project.clone(),
                    kind: offer.kind.clone(),
                    target: offer.target.clone(),
                    what: offer.what.clone(),
                    approved: u32::try_from(offer.approved).unwrap_or(u32::MAX),
                })
            })
            .collect(),
        server_now: now(),
    })
}

/// How many days "always" approves approval `id` on `project` ahead of time for, the person's
/// own setting; None when it may not be ([`can_always`]).
pub(super) async fn always_days(
    state: &AppState,
    subject: &Subject,
    project: &str,
    id: &str,
) -> Result<Option<u32>, Refused> {
    let board = decider(state, subject, project)?;
    let preferences = crate::identity::web::me::of(state, subject).await;
    let wanted = id.to_string();
    let asked = blocking(move || board.approval_status(&wanted))
        .await
        .map_err(Refused::Board)?;
    Ok(can_always(&asked, &preferences).then_some(preferences.allow_days))
}

/// Whether "always in this project" may be given for an approval: it names its kind and reads
/// as one exact step, and the person has not set that kind to always ask them.
fn can_always(asked: &ApprovalStatus, preferences: &Preferences) -> bool {
    asked.what().is_some()
        && (asked.kind.as_deref()).is_some_and(|kind| !preferences.always_asks(kind))
}

fn approval_view(
    project: String,
    asked: ApprovalStatus,
    preferences: &Preferences,
) -> ApprovalView {
    ApprovalView {
        can_always: can_always(&asked, preferences),
        parts: approval::parts(&asked.description).map(parts),
        project,
        id: asked.id,
        title: asked.title,
        description: asked.description,
        asked_by: asked.requested_by,
        asked_at: asked.requested_at,
        kind: asked.kind,
        target: asked.target,
        version: asked.version,
    }
}
