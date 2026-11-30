//! The approval page's switches (`oauth::authorize`): one per scope the app asked for, each on
//! to start with, its tooltip, and what the app can never do; and the scopes the person left
//! on, read back from the form (`oauth::decide`). The words are the identity model's
//! (`identity::model::WORDS`, `NEVER`); the narrowing is `Scopes::narrowed`, so the switches
//! can only take away from what the app asked for.

use std::collections::BTreeMap;

use axum::{http::StatusCode, response::Response};

use crate::identity::model::{NEVER, Scope};
use crate::identity::service::Scopes;
use crate::web::pages::{self, escape};

/// The hidden field that says the page showed the switches.
pub const SHOWN: &str = "switches";

/// The approval form's fields with every switch left on, as a person who changes nothing sends
/// them (`tests::consent` holds them to [`SHOWN`] and [`field`]).
#[cfg(test)]
pub(crate) const ALL_ON: [(&str, &str); 6] = [
    (SHOWN, "1"),
    ("allow.machines.run", "on"),
    ("allow.machines.files", "on"),
    ("allow.machines.manage", "on"),
    ("allow.agenticff", "on"),
    ("allow.approvals", "on"),
];

/// `fields` as the approval page posts them with nothing changed: the default session and every
/// switch on, as a person who presses Connect sends them.
#[cfg(test)]
pub(crate) fn approval_form<'a>(fields: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let session = (super::ai_session::FIELD, "8");
    fields
        .iter()
        .copied()
        .chain([session])
        .chain(ALL_ON)
        .collect()
}

/// The checkbox of a scope's switch: `allow.machines.run`.
pub fn field(scope: Scope) -> String {
    format!("allow.{}", scope.as_str())
}

/// The switches for the scopes `asked`, for the app named `app` (already escaped).
pub fn switches(app: &str, asked: &Scopes) -> String {
    let switches: String = asked
        .list()
        .into_iter()
        .map(|scope| {
            let words = scope.words();
            format!(
                "<label class=\"choice\" title=\"{tip}\"><input type=\"checkbox\" name=\"{name}\" value=\"on\" checked> {label}</label>",
                tip = escape(words.tip),
                name = field(scope),
                label = escape(words.label),
            )
        })
        .collect();
    let never: String = NEVER
        .iter()
        .map(|line| format!("<li>{}</li>", escape(line)))
        .collect();
    format!(
        "<fieldset class=\"os\"><legend>What may {app} do?</legend>\
<input type=\"hidden\" name=\"{SHOWN}\" value=\"1\">{switches}</fieldset><ul class=\"meta\">{never}</ul>"
    )
}

/// The scopes the person left on, from the approval form's fields: never one `asked` did not
/// hold. `None` when the form did not carry the switches: nothing is granted by default.
pub fn chosen(asked: &Scopes, form: &BTreeMap<String, String>) -> Option<Scopes> {
    if !form.contains_key(SHOWN) {
        return None;
    }
    let on: Vec<Scope> = Scope::ALL
        .into_iter()
        .filter(|scope| form.contains_key(&field(*scope)))
        .collect();
    Some(asked.narrowed(&on))
}

/// Connect from a form without the session's length (`ai_session::refused`) or without the
/// switches (an out-of-date page, or not this hub's): refused, never a default grant. `back`
/// is the approval page again.
pub fn refused(no_session: bool, back: &str) -> Response {
    if no_session {
        return super::ai_session::refused(back);
    }
    pages::message(
        StatusCode::BAD_REQUEST,
        "Choose what the app may do",
        "This connect form did not say what the app may do. Go back to the connect page, check the switches, then Connect.",
        Some((back, "Back to the connect page")),
    )
}
