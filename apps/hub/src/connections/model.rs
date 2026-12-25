//! Connections' wire types: what an agent or an app sends to call a service and what comes
//! back, and the list of what it may call. The key is in none of them.
//!
//! The types an endpoint takes or answers derive `specta::Type` under the crate's `typescript`
//! feature (`devtool/api-codegen`, `apps/web/src/api/generated/connections.ts`).

use crate::ops::flags::model::{Fixed, Flag, Kind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where an app's server code calls a connection with its API key (`http::CONNECTIONS_CALL`).
pub const CALL_PATH: &str = "/api/v1/connections/call";
/// Where a person makes an API key, and names the connections it may call.
pub const KEYS_PATH: &str = "/app/keys";
/// Where a person adds, checks and removes their connections: the screen
/// (`apps/web/src/routes/(space)/connections/`), and where signing in returns to.
pub const ADD_PATH: &str = "/connections";

/// The switch staff turn connections off with, for everyone or by a rule, at Cloud Admin ›
/// Service › Modules: every door refuses `turned_off` while it is off, and nothing kept is lost.
pub const ON: Flag = Flag {
    key: "connections.on",
    kind: Kind::Ops,
    default: Fixed::Bool(true),
    rules: &[],
    label: "Connections: outside services people connect for their agents and apps to call.",
    off: "Connections are turned off on this hub for now. What you connected is kept.",
    ui: true,
    values: &[],
    home: None,
};

/// What a call answered.
#[derive(Debug, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CallAnswer {
    /// The service's HTTP status.
    pub status: u16,
    pub content_type: Option<String>,
    /// The answer as JSON when it is JSON, else as text; the key never appears in it.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Unknown))]
    pub body: Value,
    /// Whether the answer was longer than 256 KiB and cut there.
    pub truncated: bool,
}

/// One of the tenant's connections, as an agent sees it: never its key.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConnectionView {
    pub name: String,
    pub service: String,
    pub title: String,
    /// Unix seconds it was last called, if ever.
    pub last_used_at: Option<u64>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ConnectionsView {
    pub connections: Vec<ConnectionView>,
    /// Where a person adds one.
    pub add_at: String,
}

/// One call through a connection: `connection_call`'s arguments, and the body an app's server
/// code posts to `POST /api/v1/connections/call`.
#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct CallIn {
    /// The connection's name, from `connections`.
    pub connection: String,
    /// GET, POST, PUT, PATCH or DELETE.
    pub method: String,
    /// The path on the service, like `/emails`; query parameters go in `query`.
    pub path: String,
    /// Query parameters.
    #[serde(default)]
    pub query: std::collections::BTreeMap<String, String>,
    /// A JSON body, sent as `application/json`.
    #[serde(default)]
    #[cfg_attr(
        feature = "typescript",
        specta(type = Option<specta_typescript::Unknown>)
    )]
    pub body: Option<Value>,
}

/// `GET /api/v1/connections`: the account's connections, the services it can connect, and
/// where an app calls them, for the connections screen. No key is in it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConnectionsAnswer {
    /// The account's connections, by name.
    pub connections: Vec<ConnectionRow>,
    /// The services a connection can be made to, in the order the screen offers them.
    pub services: Vec<ServiceOffer>,
    /// Whether this hub reads secrets from a Vaultix for this account (its owner set one on
    /// `/admin`, for the hub's own environment), so a connection's secret may be a Vaultix
    /// reference instead of a key.
    pub vaultix: bool,
    /// Where an app's server code calls a connection: this hub's address and the call's path.
    pub call_url: String,
    /// Where a person makes the API key an app calls with, naming the connections it may call.
    pub keys_url: String,
}

/// One connection, as its person sees it: its key never, only the key's last four characters.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConnectionRow {
    pub name: String,
    /// Its service's id in the catalog.
    pub service: String,
    /// Its service's name.
    pub title: String,
    /// The key's last four characters (`…1234`); empty when the secret is read from Vaultix.
    pub hint: String,
    /// Where Vaultix keeps the secret (`vaultix://…`), read at each call; `null` for a key
    /// kept here.
    pub reference: Option<String>,
    /// When it was added, RFC 3339, UTC.
    pub created_at: String,
    /// When an agent or an app last called it, RFC 3339, UTC; `null` if never.
    pub last_used_at: Option<String>,
}

/// A service a connection can be made to, and how to make its key.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ServiceOffer {
    pub id: String,
    pub title: String,
    /// Where a person makes the key.
    pub keys_at: String,
    /// What its keys look like.
    pub key_hint: String,
}

/// `POST /api/v1/connections/add`: connect a service. The key is checked against the service
/// before anything is kept, then sealed and never shown again. The same action as the MCP tool
/// `connection_add`, which takes it without the key (`ConnectionAddCall`): each field says
/// who fills it (`x-field-class`), and the key is the person's alone, typed on the hub's own
/// page.
#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ConnectionAdd {
    /// The service's id, like `resend`.
    #[schemars(extend("x-field-class" = "ai"))]
    pub service: String,
    /// `[a-z0-9][a-z0-9-]{0,62}`; empty for the service's id.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "ai"))]
    pub name: String,
    /// The service's key, pasted whole; or leave it empty and give `reference`.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "secret"))]
    pub key: String,
    /// The key in Vaultix instead: `vaultix://<project id>/<environment>/<path>#<secret name>`.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "ask"))]
    pub reference: String,
    /// From needs_input: where that request stands.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "ai"))]
    pub request: String,
}

/// `connection_add`'s arguments: [`ConnectionAdd`] without the key, which only the person
/// types, on the hub's own page. Its fields are `ConnectionAdd`'s, word for word
/// (`devtool/api-codegen` holds them to it).
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnectionAddCall {
    /// The service's id, like `resend`.
    #[schemars(extend("x-field-class" = "ai"))]
    pub service: String,
    /// `[a-z0-9][a-z0-9-]{0,62}`; empty for the service's id.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "ai"))]
    pub name: String,
    /// The key in Vaultix instead: `vaultix://<project id>/<environment>/<path>#<secret name>`.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "ask"))]
    pub reference: String,
    /// From needs_input: where that request stands.
    #[serde(default)]
    #[schemars(extend("x-field-class" = "ai"))]
    pub request: String,
}

/// What `connection_add` answers an AI: while the person has not typed the key, `needs_input`
/// with the page to hand them; once they have, the connection.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum ConnectionAddAnswer {
    /// The key is the person's to type: hand them `next`, then ask again with `request`.
    Asked(devagotchi_contracts::NeedsInput),
    /// The connection is made.
    Added(ConnectionAdded),
}

/// A connection `connection_add` made: as `connections` lists it, its key only as set.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConnectionAdded {
    pub connection: ConnectionView,
    /// Each secret the person set for it: `{field, set, label, set_at}`, never a value.
    /// Empty when the key is read from Vaultix.
    pub secrets: Vec<devagotchi_contracts::SecretSet>,
    /// The line the account's chain and the audit recorded.
    pub recorded: String,
}

/// `POST /api/v1/connections/remove`: end a connection; agents and apps can no longer call it.
#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ConnectionRemove {
    pub name: String,
}

/// A change made: what was recorded on the account, and the connections as they are now.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConnectionsChanged {
    /// The line the change wrote on the account's chain and in the audit.
    pub recorded: String,
    pub list: ConnectionsAnswer,
}
