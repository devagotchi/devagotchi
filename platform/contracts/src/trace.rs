//! One call followed across the processes it passes (dev build and diagnostics, D1 and D2):
//! the request id the first process makes, carried hub to link to broker to render child, and
//! the time each hop took, carried back with the answer.
//!
//! A request carries a [`TraceContext`] only to a peer that said it reads one (the link's
//! hello `trace`, `.ai/machines/patterns/link.md` rule 3), and a peer answers with [`Hop`]s only to a
//! request that carried one (rule 4), so an older peer never meets either.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{RequestBody, WireResponse};

/// The version of the trace a link's hello says it reads (`LinkFrame::Hello.trace`).
pub const TRACE_VERSION: u32 = 1;

/// Longest request id any process accepts: it names log lines and goes into a child's
/// environment, so it is short and plain.
pub const MAX_REQUEST_ID_BYTES: usize = 64;

/// The hop names, outermost first. Each process records its own and passes the inner ones on.
///
/// - `hub`: the hub's whole tool call, from the AI's request to its answer.
/// - `link`: one call over a machine's link, as the hub timed it (the network both ways and
///   everything on the machine).
/// - `machine`: the same call as the link timed it, from the frame in to the answer out.
/// - `adapter`: `devagotchi mcp`'s whole tool call.
/// - `ipc`: one request to the broker over local IPC, as its client (the link or the adapter)
///   timed it.
/// - `broker`: the broker's handling of that request.
/// - `render`: the render child a document job ran in.
pub const HOP_HUB: &str = "hub";
pub const HOP_LINK: &str = "link";
pub const HOP_MACHINE: &str = "machine";
pub const HOP_ADAPTER: &str = "adapter";
pub const HOP_IPC: &str = "ipc";
pub const HOP_BROKER: &str = "broker";
pub const HOP_RENDER: &str = "render";

/// The environment variable a render child reads its call's request id from.
pub const REQUEST_ID_ENV: &str = "DEVAGOTCHI_REQUEST_ID";

/// What a traced request carries: its id, and whether its account has dev stats on (then
/// every process it passes logs it at debug level).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceContext {
    pub request_id: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub debug: bool,
}

/// One hop of a call and how long it took, in microseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hop {
    pub name: String,
    pub micros: u64,
}

impl Hop {
    /// `name`, timed from `started` to now.
    pub fn since(name: &str, started: std::time::Instant) -> Self {
        Self {
            name: name.to_string(),
            micros: u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        }
    }
}

/// The broker's answer to a traced request: the answer, and the hops it timed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TracedWireResponse {
    pub traced: WireResponse,
    pub hops: Vec<Hop>,
}

/// Whether `id` may be a request id: 1 to [`MAX_REQUEST_ID_BYTES`] of `[A-Za-z0-9_-]`.
pub fn valid_request_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_REQUEST_ID_BYTES
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl RequestBody {
    /// The request's `method` on the wire (`operation_start`, `file_read`, ...): what a log
    /// line names it by.
    pub fn method(&self) -> &'static str {
        match self {
            Self::OperationStart(_) => "operation_start",
            Self::OperationGet(_) => "operation_get",
            Self::OperationRead(_) => "operation_read",
            Self::OperationCancel(_) => "operation_cancel",
            Self::OperationList(_) => "operation_list",
            Self::OperationWait(_) => "operation_wait",
            Self::OperationsChanged(_) => "operations_changed",
            Self::FileRead(_) => "file_read",
            Self::FileList(_) => "file_list",
            Self::FileWrite(_) => "file_write",
            Self::FileEdit(_) => "file_edit",
            Self::FileInfo(_) => "file_info",
            Self::FileMkdir(_) => "file_mkdir",
            Self::FileMove(_) => "file_move",
            Self::FileDelete(_) => "file_delete",
            Self::FileSearch(_) => "file_search",
            Self::ConfigGet(_) => "config_get",
            Self::ConfigSet(_) => "config_set",
            Self::ProcessList(_) => "process_list",
            Self::ProcessKill(_) => "process_kill",
            Self::UrlRead(_) => "url_read",
            Self::OperationInput(_) => "operation_input",
            Self::OperationResize(_) => "operation_resize",
            Self::BrokerCapabilities(_) => "broker_capabilities",
            Self::SearchStart(_) => "search_start",
            Self::SearchRead(_) => "search_read",
            Self::SearchStop(_) => "search_stop",
            Self::SearchList(_) => "search_list",
            Self::PdfRead(_) => "pdf_read",
            Self::PdfWrite(_) => "pdf_write",
            Self::PdfEdit(_) => "pdf_edit",
            Self::XlsxRead(_) => "xlsx_read",
            Self::XlsxWrite(_) => "xlsx_write",
            Self::XlsxEdit(_) => "xlsx_edit",
            Self::DocxRead(_) => "docx_read",
            Self::DocxWrite(_) => "docx_write",
            Self::DocxEdit(_) => "docx_edit",
            Self::FileChunkRead(_) => "file_chunk_read",
            Self::FileChunkWrite(_) => "file_chunk_write",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_id_is_short_and_plain() {
        assert!(valid_request_id("r-0123456789abcdef"));
        for bad in ["", "a b", "a\nb", "ü", &"x".repeat(65)] {
            assert!(!valid_request_id(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_trace_without_debug_leaves_it_off_the_wire() {
        let trace = TraceContext {
            request_id: "r-1".into(),
            debug: false,
        };
        assert_eq!(
            serde_json::to_string(&trace).unwrap(),
            r#"{"request_id":"r-1"}"#
        );
        let traced: TracedWireResponse = serde_json::from_str(
            r#"{"traced":{"status":"error","value":{"code":"x","message":"y"}},"hops":[{"name":"broker","micros":5}]}"#,
        )
        .unwrap();
        assert_eq!(
            traced.hops,
            vec![Hop {
                name: HOP_BROKER.into(),
                micros: 5
            }]
        );
    }
}
