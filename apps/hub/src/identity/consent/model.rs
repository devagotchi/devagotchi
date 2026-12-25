//! The consent JSON's wire types (`GET /api/v1/identity/consent`, [`crate::identity::http`]):
//! what the approval screen (`apps/web/src/routes/(access)/oauth/authorize/`) shows a person before they let an
//! AI app in, and the form it posts back to `POST /oauth/authorize` (`web/oauth.rs` `decide`).
//! The screen draws only what this answer says: the switches and their words, what the app can
//! never do, the session lengths, and every field name and value its form sends, so the form the
//! hub reads is the one it described (G1). The hidden `switches` field ([`SHOWN`]) is among the
//! form's fields only because the screen shows the switches: a form without it is refused
//! (`web/consent.rs` `chosen`), never granted by default.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`)
//! and are re-exported from `identity::model`, where the codegen reads the domain's types.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::identity::model::{NEVER, Scope};
use crate::identity::service::Scopes;
use crate::identity::web::{
    ai_session,
    consent::{SHOWN, field},
};

/// The form's action: the approval POST.
pub const ACTION: &str = "/oauth/authorize";
/// The field that carries the person's answer, and its two values.
pub const DECISION: &str = "decision";
pub const APPROVE: &str = "approve";
pub const DENY: &str = "deny";

/// An authorization request, as the AI client sent it to `/oauth/authorize`: the input of
/// the consent JSON as well, which the connect screen passes on unchanged. Unknown
/// parameters are ignored, not refused: OAuth requires it of an authorization server
/// (RFC 6749 §3.1), so this one input is open where G2 closes the others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AuthorizeQuery {
    #[serde(default)]
    pub response_type: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub redirect_uri: Option<String>,
    #[serde(default)]
    pub code_challenge: Option<String>,
    #[serde(default)]
    pub code_challenge_method: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    /// Space-separated: the five ([`Scope`]), `offline_access`, or `mcp` for all five.
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub resource: Option<String>,
}

/// `GET /api/v1/identity/consent`: what the connect screen shows a person before they let
/// an AI app in, and the choices it offers them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConsentAnswer {
    /// The name the app registered with: "Claude".
    pub app: String,
    /// Where approving sends the person back to: the app's redirect address's origin.
    pub origin: String,
    /// The account the app will act as, by its name; `null` when Connect makes a new one.
    pub account: Option<String>,
    /// One switch per scope the app asked for, each on to start with: the person can turn
    /// any off, never one on that the app did not ask for.
    pub scopes: Vec<ConsentScope>,
    /// What the app can never do, whatever its switches say.
    pub never: Vec<String>,
    /// How long the connection may last.
    pub session_hours: SessionHours,
    /// The form the screen posts: where, and every field it sends besides the person's choices.
    pub form: ApprovalForm,
    /// Where someone who already has an account signs in first, then comes back here.
    pub sign_in: String,
}

/// One switch on the connect screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConsentScope {
    pub id: Scope,
    /// The switch's words.
    pub label: String,
    /// Its tooltip.
    pub tip: String,
    /// Whether it starts on.
    pub on: bool,
    /// The form field the switch sends, as `on`, while it is on: `allow.machines.run`.
    pub field: String,
}

/// The connection lengths offered, in hours, and the one chosen to start with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SessionHours {
    pub offered: Vec<u32>,
    pub default: u32,
    /// The form field the chosen length is sent in.
    pub field: String,
}

/// The approval form: posted by the browser itself (not `fetch`), so the hub's answer, a
/// redirect to the app, is followed where the person is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ApprovalForm {
    /// Where it posts.
    pub action: String,
    /// The fields it sends as they are: the checked request, and `switches` (`SHOWN`).
    pub hidden: Vec<FormField>,
    /// The field the pressed button sends, with `approve` or `deny`.
    pub decision: String,
    pub approve: String,
    pub deny: String,
}

/// One form field and its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FormField {
    pub name: String,
    pub value: String,
}

/// What the consent JSON answers for a request that checked out (`authorize::check`).
pub struct Asked<'a> {
    pub app: &'a str,
    pub origin: String,
    pub account: Option<String>,
    pub scopes: &'a Scopes,
    /// The checked request's own fields, as the form sends them back.
    pub request: [(&'static str, String); 6],
    pub sign_in: String,
}

/// The answer: one switch per scope asked, each on, the never-lines, the lengths offered, and
/// the form, its hidden fields ending with [`SHOWN`].
pub fn answer(asked: Asked<'_>) -> ConsentAnswer {
    let hours = |hours: u64| u32::try_from(hours).expect("a session is a few hours");
    let mut hidden: Vec<FormField> = asked
        .request
        .into_iter()
        .map(|(name, value)| FormField {
            name: name.to_string(),
            value,
        })
        .collect();
    hidden.push(FormField {
        name: SHOWN.to_string(),
        value: "1".to_string(),
    });
    ConsentAnswer {
        app: asked.app.to_string(),
        origin: asked.origin,
        account: asked.account,
        scopes: asked
            .scopes
            .list()
            .into_iter()
            .map(|scope| ConsentScope {
                id: scope,
                label: scope.words().label.to_string(),
                tip: scope.words().tip.to_string(),
                on: true,
                field: field(scope),
            })
            .collect(),
        never: NEVER.iter().map(|line| line.to_string()).collect(),
        session_hours: SessionHours {
            offered: crate::engine::config::AI_SESSION_HOURS
                .into_iter()
                .map(hours)
                .collect(),
            default: hours(crate::engine::config::DEFAULT_AI_SESSION_HOURS),
            field: ai_session::FIELD.to_string(),
        },
        form: ApprovalForm {
            action: ACTION.to_string(),
            hidden,
            decision: DECISION.to_string(),
            approve: APPROVE.to_string(),
            deny: DENY.to_string(),
        },
        sign_in: asked.sign_in,
    }
}
