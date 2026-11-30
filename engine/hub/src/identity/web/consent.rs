//! The approval page's switches (`oauth::authorize`): one per scope the app asked for, each on
//! to start with, its tooltip, and what the app can never do; and the scopes the person left
//! on, read back from the form (`oauth::decide`). The words are the identity model's
//! (`identity::model::WORDS`, `NEVER`); the narrowing is `Scopes::narrowed`, so the switches
//! can only take away from what the app asked for.

use std::collections::BTreeMap;

use crate::identity::model::{NEVER, Scope};
use crate::identity::service::Scopes;
use crate::web::pages::escape;

/// The hidden field that says the page showed the switches.
pub const SHOWN: &str = "switches";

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
/// hold. A form without the switches (a page from before they existed, which said "every
/// tool") grants what was asked, as that page told the person.
pub fn chosen(asked: &Scopes, form: &BTreeMap<String, String>) -> Scopes {
    if !form.contains_key(SHOWN) {
        return asked.clone();
    }
    let on: Vec<Scope> = Scope::ALL
        .into_iter()
        .filter(|scope| form.contains_key(&field(*scope)))
        .collect();
    asked.narrowed(&on)
}
