//! The approval screen's question "How long may {app} work for you?": the field its answer
//! comes in (the lengths offered are in the consent JSON, `identity::consent`), and the page
//! Connect gets for any other answer. The lengths are `AI_SESSION_HOURS` (`config/auth.rs`);
//! the store ends the connection at the time chosen (`identity/accounts/oauth/mod.rs`).

use axum::{http::StatusCode, response::Response};

use crate::engine::config::AI_SESSION_HOURS;
use crate::ui::web::pages;

/// The form field the choice is sent in.
pub const FIELD: &str = "session_hours";

/// "8 hours", "1 hour".
pub fn hours_said(hours: u64) -> String {
    format!("{hours} hour{}", if hours == 1 { "" } else { "s" })
}

/// What an approved connection is recorded as in the audit: "Claude for 8 hours".
pub fn connected(app: &str, session: crate::engine::config::AiSession) -> String {
    format!("{app} for {}", hours_said(session.hours()))
}

/// Connect with no length, or one the page does not offer: refused, never a default. `back`
/// is the approval page again.
pub fn refused(back: &str) -> Response {
    let offered: Vec<String> = AI_SESSION_HOURS.iter().map(u64::to_string).collect();
    pages::message(
        StatusCode::BAD_REQUEST,
        "Choose how long the app may work for you",
        &format!(
            "The connect page offers {} hours. Go back to it, choose one, then Connect.",
            offered.join(", ")
        ),
        Some((back, "Choose again")),
    )
}
