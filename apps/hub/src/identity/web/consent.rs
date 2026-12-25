//! The approval form's switches, read back (`oauth::decide`): the scopes the person left on.
//! The approval screen draws them from the consent JSON (`identity::consent`, which names each
//! switch's field here); the narrowing is `Scopes::narrowed`, so the switches can only take
//! away from what the app asked for.

use std::collections::BTreeMap;

use axum::{http::StatusCode, response::Response};

use crate::identity::model::Scope;
use crate::identity::service::Scopes;
use crate::ui::web::pages;

/// The hidden field that says the screen showed the switches (`identity::consent::answer`).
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
