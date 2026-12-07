//! `/machines/hand-off/{id}`: the page a hand-off's push opens, for the account it was sent
//! to. The site's host comes first and largest, then the code to enter, then Open; "I did not ask
//! for this" marks it and puts that on the record. Server-rendered, no script.

use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{get, post},
};

use super::mcp::PAGE;
use super::service::HandOff;
use crate::{
    AppState,
    agenticff::web::approvals::same_origin,
    identity::Subject,
    machines::now_secs,
    ops::audit::AuditEntry,
    web::{
        encode,
        pages::{self, Tab, escape},
        routes::{Who, not_set_up, see_other, unavailable, who},
    },
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/machines/hand-off/{id}", get(page))
        .route("/machines/hand-off/{id}/refuse", post(refuse))
}

/// The person this browser is signed in to, or where to go first.
async fn signed_in(state: &AppState, headers: &HeaderMap, id: &str) -> Result<Subject, Response> {
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(see_other(
            &format!("/auth/login?return_to={}", encode(&format!("{PAGE}/{id}"))),
            &[],
        )),
        Who::Unavailable => Err(unavailable()),
        Who::NotSetUp => Err(not_set_up()),
    }
}

fn gone() -> Response {
    pages::message(
        StatusCode::NOT_FOUND,
        "This link is not here",
        "It has ended (a link works for 15 minutes) or it was sent to another account. Ask your AI to send it again.",
        Some(("/approvals", "Approvals")),
    )
}

/// The page's body for `handoff`.
pub(crate) fn body(handoff: &HandOff) -> String {
    let code = handoff
        .code
        .as_deref()
        .map(|code| {
            format!(
                "<p>Enter this code there:</p><p class=\"handoff-code\"><code>{}</code></p>",
                escape(code)
            )
        })
        .unwrap_or_default();
    let act = if handoff.refused {
        "<p class=\"note\" id=\"refused\" role=\"status\">You said you did not ask for this, and it is on the record. Do not open it. The command waits until it times out or your AI stops it.</p>".to_string()
    } else {
        format!(
            "<p class=\"actions\"><a class=\"approve\" id=\"open\" href=\"{url}\" target=\"_blank\" rel=\"noopener noreferrer\">Open {host}</a></p>\
<form method=\"post\" action=\"{PAGE}/{id}/refuse\"><button type=\"submit\" id=\"refuse\">I did not ask for this</button></form>",
            url = escape(&handoff.url),
            host = escape(&handoff.host),
            id = escape(&handoff.id),
        )
    };
    format!(
        "<h1>Finish signing in</h1>\
<p class=\"meta\">A command on <strong>{machine}</strong> asks you to sign in at:</p>\
<p class=\"handoff-host\" id=\"host\"><strong>{host}</strong></p>{code}{act}\
<p class=\"meta\">Open it only if you asked your AI to sign in to this site. The whole address: <code>{url}</code></p>",
        machine = escape(&handoff.machine),
        host = escape(&handoff.host),
        url = escape(&handoff.url),
    )
}

async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let person = match signed_in(&state, &headers, &id).await {
        Ok(person) => person,
        Err(response) => return response,
    };
    match state.hub.links.handoffs.of(&id, &person.id, now_secs()) {
        Some(handoff) => pages::app_page(
            StatusCode::OK,
            "Finish signing in",
            &body(&handoff),
            Tab::Me,
        ),
        None => gone(),
    }
}

async fn refuse(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !same_origin(&headers, &state.hub.config.public_url) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Use the page itself.",
            Some((&format!("{PAGE}/{id}"), "The link")),
        );
    }
    let person = match signed_in(&state, &headers, &id).await {
        Ok(person) => person,
        Err(response) => return response,
    };
    let Some(handoff) = state.hub.links.handoffs.refuse(&id, &person.id, now_secs()) else {
        return gone();
    };
    state
        .hub
        .audit
        .record_after(&AuditEntry {
            subject: &person.id,
            via: "web",
            tool: "operation_hand_off.refused",
            broker: &handoff.machine,
            operation_id: &handoff.operation_id,
            outcome: "ok",
        })
        .await;
    see_other(&format!("{PAGE}/{id}"), &[])
}
