//! The connected apps' wire types (`/api/v1/identity/apps*`, [`super::http`]): what the
//! connected apps screen (`apps/web/src/routes/(space)/apps/`) shows and sends. Times cross as RFC 3339
//! text in UTC, as the ops page's do. Re-exported from `identity::model`, where the codegen
//! reads the domain's types.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::identity::model::Scope;

/// `GET /api/v1/identity/apps`: the AI apps connected to the signed-in person's account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConnectedApps {
    /// Each live connection, the latest used first.
    pub apps: Vec<ConnectedApp>,
}

/// One connection: what one Connect started, with every token its refreshes made since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConnectedApp {
    /// What a change names it by.
    pub id: String,
    /// The name the app registered with: "Claude".
    pub name: String,
    /// All five switches, each on when the app holds it, with its words.
    pub switches: Vec<AppSwitch>,
    /// When it last refreshed its tokens: about when it was last at work.
    pub active_at: String,
    /// When the session its person chose ends; `null` for a terminal's sign-in, which ends
    /// only when it goes unused.
    pub session_ends_at: Option<String>,
}

/// One switch of a connected app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AppSwitch {
    pub id: Scope,
    /// The switch's words.
    pub label: String,
    /// Its tooltip.
    pub tip: String,
    pub on: bool,
}

/// `POST /api/v1/identity/apps/scopes`: the switches a connection holds from now on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct AppScopesSet {
    pub id: String,
    /// Every switch left on; the others are off.
    pub scopes: Vec<Scope>,
}

/// `POST /api/v1/identity/apps/end`: end a connection's session now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct AppEnd {
    pub id: String,
}

/// What a change answers: what the account's chain recorded (ui.md U11), and the apps now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AppChanged {
    /// The line on the account's chain: "Claude: machines.run, approvals".
    pub recorded: String,
    pub apps: ConnectedApps,
}
