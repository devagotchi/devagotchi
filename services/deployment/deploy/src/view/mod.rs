//! The view a person watches a run in: one page, built from the UI's own components
//! (`apps/web/src/views/deploy`, made into one self-contained file by `npm run build`), served two ways.
//! Where the AI's client renders MCP Apps views (`io.modelcontextprotocol/ui`), as the resource
//! [`VIEW_URI`] beside the tool's answer, where it calls the run's tools back through the client.
//! Everywhere, as a page on this computer's loopback that the AI pastes a link to ([`page`]): the
//! same file, reading the run from the page's own address and following it as it changes.
//!
//! The view makes no request of its own in a chat (its resource allows none) and only to its own
//! address on the page.

pub mod page;
#[cfg(test)]
mod tests;
mod tokens;

pub use crate::run::model::VIEW_URI;

/// The resource type a chat renders as a view.
pub const MIME: &str = "text/html;profile=mcp-app";

/// The extension a client declares when it renders views.
pub const EXTENSION: &str = "io.modelcontextprotocol/ui";

/// The view built into this crate (`build.rs`), when the UI's build was named.
const EMBEDDED: &str = include_str!(concat!(env!("OUT_DIR"), "/deploy-view.html"));

/// The view's page, or `None` when this build carries none.
pub fn html() -> Option<&'static str> {
    (!EMBEDDED.is_empty()).then_some(EMBEDDED)
}

/// Why there is no view, for whoever asks for it.
pub const MISSING: &str = "This build carries no deploy view: it was built without the UI (build apps/web/ with npm run build, then build again with DEVAGOTCHI_UI_EMBED naming apps/web/build). The run itself works without it: deploy_run_get answers its state in words.";

/// The resource's `_meta`: no border of the chat's own (the view draws its cards), and no request
/// to anywhere (an empty CSP allows none).
pub fn resource_meta() -> serde_json::Value {
    serde_json::json!({ "ui": { "prefersBorder": false, "csp": {} } })
}

/// A tool's `_meta` that names the view (MCP Apps' key, and the older one ChatGPT also reads).
pub fn tool_meta() -> serde_json::Value {
    serde_json::json!({
        "ui": { "resourceUri": VIEW_URI },
        "openai/outputTemplate": VIEW_URI,
    })
}

/// A tool's `_meta` for the tool that runs a step: a client asks its person on every call, in every
/// mode, where it reads the key (Claude Code: "Use this for tools whose permission prompt is
/// itself the point", code.claude.com/docs/en/mcp, read 2026-12-23), beside the view's own yes.
pub fn asks_every_time_meta() -> serde_json::Value {
    serde_json::json!({ "anthropic/requiresUserInteraction": true })
}

/// A tool's `_meta` for a tool only the view calls: hidden from the model (MCP Apps, `visibility`).
pub fn app_only_meta() -> serde_json::Value {
    serde_json::json!({ "ui": { "visibility": ["app"] } })
}
