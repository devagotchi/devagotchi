//! The approval page's question "How long may {app} work for you?" (`oauth::authorize`):
//! the lengths it offers, the default checked, and the page Connect gets for any other
//! answer. The lengths are `AI_SESSION_HOURS` (`config/auth.rs`); the store ends the
//! connection at the time chosen (`identity/accounts/oauth/mod.rs`).

use axum::{http::StatusCode, response::Response};

use crate::config::{AI_SESSION_HOURS, DEFAULT_AI_SESSION_HOURS};
use crate::web::pages;

/// The form field the choice is sent in.
pub const FIELD: &str = "session_hours";

/// "8 hours", "1 hour".
pub fn hours_said(hours: u64) -> String {
    format!("{hours} hour{}", if hours == 1 { "" } else { "s" })
}

/// What an approved connection is recorded as in the audit: "Claude for 8 hours".
pub fn connected(app: &str, session: crate::config::AiSession) -> String {
    format!("{app} for {}", hours_said(session.hours()))
}

/// The choice, for the app named `app` (already escaped), the default checked.
pub fn choices(app: &str) -> String {
    let choices: String = AI_SESSION_HOURS
        .iter()
        .map(|&hours| {
            format!(
                "<label class=\"choice\"><input type=\"radio\" name=\"{FIELD}\" value=\"{hours}\"{}> {}</label>",
                if hours == DEFAULT_AI_SESSION_HOURS {
                    " checked"
                } else {
                    ""
                },
                hours_said(hours)
            )
        })
        .collect();
    format!(
        "<fieldset class=\"os\"><legend>How long may {app} work for you?</legend>{choices}</fieldset>"
    )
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
