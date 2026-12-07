//! What `operation_hand_off` takes and answers.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The operation whose sign-in page to send, and which of its links.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HandOffInput {
    /// By its name from `machines`.
    pub machine: String,
    /// The operation ID returned by operation_start or run.
    pub operation_id: String,
    /// Which of its links, from 0; the newest when left out.
    #[serde(default)]
    pub link: Option<u32>,
}

/// What was sent, and where the person opens it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct HandedOff {
    /// This hub's page with the link and its code, which the push opens: give it to the person
    /// too.
    pub page: String,
    /// The site the link opens, as the page shows it.
    pub host: String,
    /// The code the person enters there, when the output said one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// How many of the person's phones the push went to: 0 when they have none, then give
    /// them `page`.
    pub phones: usize,
    /// Until when the page works, RFC 3339.
    pub until: String,
}
