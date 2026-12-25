//! The hub's tools on `/mcp`: its own (machines, operations) and each domain's router added to
//! them. rmcp lists tools by name, so the order they are added in changes nothing.

use rmcp::handler::server::router::tool::ToolRouter;

use super::Hub;

mod access;
mod access_caller;
pub(crate) use access_caller::AccessCaller;
mod machines;

pub(super) const ACCESS_INSTRUCTIONS: &str = "Machine access: machines_list and capabilities_list, then request_access with a stable request_id and a reason of at least 20 characters; wait_for_access reads the decision and my_grants your terms. A pending request or a grant is not an execution permit, and unavailable confinement is resolved before running. Never ask for secrets.";

impl Hub {
    /// Every tool this hub serves, each answering one JSON text block and declaring no output
    /// schema (`devagotchi_mcp::outputs`).
    pub(crate) fn router() -> ToolRouter<Self> {
        devagotchi_mcp::outputs::lean(Self::typed_router())
    }

    /// Every tool this hub serves: its own, and each domain's router added to them, with the
    /// output schema rmcp derives from each answer's type, which the tests hold each answer's
    /// JSON to (`crate::clients::mcp::output_schema`).
    fn typed_router() -> ToolRouter<Self> {
        Self::machines_router()
            + Self::access_router()
            + Self::machine_router()
            + Self::board_router()
            + Self::workflow_router()
            + Self::offers_router()
            + Self::connections_router()
            + Self::email_router()
            + Self::words_router()
            + Self::diagnostics_router()
            + Self::hand_off_router()
            + Self::transfer_router()
            + Self::feedback_router()
            + Self::clis_router()
    }
}

/// Every tool the hub serves, as `tools/list` describes it.
#[cfg(test)]
pub(crate) fn tools() -> Vec<rmcp::model::Tool> {
    Hub::router().list_all()
}

/// Every tool the hub serves, with the output schema of its answer's type.
#[cfg(test)]
pub(crate) fn typed_tools() -> Vec<rmcp::model::Tool> {
    Hub::typed_router().list_all()
}

/// The names of every tool the hub serves, for tests that hold a page's list to them.
#[cfg(test)]
pub(crate) fn tool_names() -> Vec<String> {
    tools()
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect()
}
