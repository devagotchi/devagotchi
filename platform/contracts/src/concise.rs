//! How much an answer says (token economy, TOK4): `concise` by default, `full` one argument
//! away. Concise leaves out what a model rarely needs: a frame's base64 beside the same text,
//! the job record inside every output page, modified times, a file's name on every one of its
//! matches. The broker's own answers are unchanged; each surface's tools shape what they send
//! (`devagotchi_mcp::concise`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{InteractiveView, OperationState, OperationView, OutputFrame};

/// How much an answer says: `concise`, what a model needs to go on (the default), or `full`,
/// everything the broker answered. The variants carry no doc comment, so a schema writes them
/// as a plain `enum` (each field's doc says what its tool leaves out).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnswerDetail {
    #[default]
    Concise,
    Full,
}

impl AnswerDetail {
    pub fn is_concise(&self) -> bool {
        *self == Self::Concise
    }
}

/// `operation_read`'s answer: a page of a job's output. Concise leaves out the job record
/// (`operation`) and each frame's base64 when its text is the same bytes.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputRead {
    pub operation_id: String,
    pub frames: Vec<OutputFrame>,
    /// Read on from here.
    pub next_cursor: u64,
    /// Output this cursor asked for was evicted from the job's bounded retention.
    pub gap: bool,
    pub earliest_retained_sequence: u64,
    pub latest_sequence: u64,
    pub has_more: bool,
    /// The job (`detail: full`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<OperationView>,
    /// When there is more: how much, and how to read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// `operation_get`'s concise answer: where the job stands.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OperationBrief {
    pub operation_id: String,
    pub state: OperationState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub output_complete: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cancellation_requested: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interactive: Option<InteractiveView>,
}

impl From<OperationView> for OperationBrief {
    fn from(view: OperationView) -> Self {
        Self {
            operation_id: view.operation_id,
            state: view.state,
            exit_code: view.exit_code,
            detail: view.detail,
            output_complete: view.output_complete,
            cancellation_requested: view.cancellation_requested,
            interactive: view.interactive,
        }
    }
}

/// An answer in either detail: the concise one, or everything.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Detailed<C, F> {
    Concise(C),
    Full(F),
}

impl<C, F> Detailed<C, F> {
    /// `full` as asked: whole, or made concise.
    pub fn of(full: F, detail: AnswerDetail) -> Self
    where
        C: From<F>,
    {
        match detail {
            AnswerDetail::Concise => Self::Concise(C::from(full)),
            AnswerDetail::Full => Self::Full(full),
        }
    }
}
