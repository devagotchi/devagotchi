//! Connections' wire types: what an agent sends to call a service and what comes back, and the
//! list of what it may call. The key is in none of them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a call answered.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CallAnswer {
    /// The service's HTTP status.
    pub status: u16,
    pub content_type: Option<String>,
    /// The answer as JSON when it is JSON, else as text; the key never appears in it.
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

#[derive(Debug, Deserialize, JsonSchema)]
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
    pub body: Option<Value>,
}
