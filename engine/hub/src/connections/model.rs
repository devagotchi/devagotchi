//! Connections' wire types: what an agent or an app sends to call a service and what comes
//! back, and the list of what it may call. The key is in none of them.
//!
//! The types an endpoint takes or answers derive `specta::Type` under the crate's `typescript`
//! feature (`devtool/api-codegen`, `ui/src/api/generated/connections.ts`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where an app's server code calls a connection with its API key (`http::CONNECTIONS_CALL`).
pub const CALL_PATH: &str = "/api/v1/connections/call";
/// Where a person makes an API key, and names the connections it may call.
pub const KEYS_PATH: &str = "/app/keys";
/// Where a person adds, checks and removes their connections.
pub const ADD_PATH: &str = "/app/connections";
/// The most recipients one email takes: Resend's own bound
/// (https://resend.com/docs/api-reference/emails/send-email, `to`: "Max 50").
pub const MAX_RECIPIENTS: usize = 50;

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

/// One email through a Resend connection (`email_send`, connections gateway X4).
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EmailSendIn {
    /// The sender, on a domain verified in Resend.
    pub from: String,
    /// Recipients, 1 to 50.
    pub to: Vec<String>,
    /// One line.
    pub subject: String,
    /// Plain-text body; give it, html or both.
    #[serde(default)]
    pub text: String,
    /// HTML body.
    #[serde(default)]
    pub html: String,
    /// A Resend connection (default: the only one).
    #[serde(default)]
    pub connection: String,
}

/// An email Resend took.
#[derive(Debug, Serialize, JsonSchema)]
pub struct EmailSent {
    /// The Resend connection it went through.
    pub connection: String,
    /// Resend's id for the email.
    pub id: String,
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
