//! Widgets' typed endpoints.

use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

/// `widgets_list`: GET /api/v1/widgets/list.
pub const WIDGETS_LIST: Endpoint = Endpoint {
    name: "widgets_list",
    method: HttpMethod::Get,
    path: "/api/v1/widgets/list",
    input: None,
    output: "WidgetsListAnswer",
    refusals: &[],
    ai: Ai::Later("widgets.md W1: no MCP tool calls it yet"),
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[WIDGETS_LIST];
