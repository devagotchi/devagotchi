//! Cards in the chat (MCP Apps, `io.modelcontextprotocol/ui`, spec 2026-01-26; launch L14): a tool
//! whose answer is better seen than read names a card (`_meta.ui.resourceUri`), and a chat that
//! renders MCP Apps (Claude web and Desktop, ChatGPT, VS Code, Cursor) shows it beside the
//! answer. Every answer stays in the tool's text too, so a chat without cards loses nothing.
//!
//! Each card is one self-contained HTML file: its style (`card.css`), its bridge to the chat
//! (`bridge.js`) and its drawing, with no request of its own (the default CSP allows none) and
//! links only through the chat (`ui/open-link`), which the person confirms there. A decision is
//! never made in a card: a card's call would carry the AI client's token, not the person's.

use std::sync::LazyLock;

use rmcp::model::{MetaObject, ReadResourceResult, Resource, ResourceContents, Tool};
use serde_json::{Value, json};

/// The resource type a chat renders as a card.
pub const MIME: &str = "text/html;profile=mcp-app";

/// One card: its address, its words, the tools whose answers it draws, and its page.
pub struct Card {
    pub uri: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub tools: &'static [&'static str],
    page: &'static str,
}

/// Every card the hub serves.
pub const CARDS: &[Card] = &[
    Card {
        uri: "ui://hub/machines",
        name: "machines",
        title: "Your machines",
        description: "The person's machines as tiles: each one's name, kind and whether it is online.",
        tools: &["machines"],
        page: include_str!("machines.html"),
    },
    Card {
        uri: "ui://hub/ask",
        name: "ask",
        title: "Waiting for you",
        description: "Something an AI asked that only the person can answer, with the button that opens its one page.",
        tools: &[
            "request_access",
            "approval_request",
            "connection_add",
            "ai_cli_install",
        ],
        page: include_str!("ask.html"),
    },
    Card {
        uri: "ui://hub/usage",
        name: "usage",
        title: "Your usage",
        description: "What the person's AI did through the hub: calls, refusals, machines used and the tools used most.",
        tools: &["get_usage_stats"],
        page: include_str!("usage.html"),
    },
];

const STYLE: &str = include_str!("card.css");
const BRIDGE: &str = include_str!("bridge.js");

/// Each card's page with its style and bridge in place; the hub's address goes in on reading.
static PAGES: LazyLock<Vec<String>> = LazyLock::new(|| {
    CARDS
        .iter()
        .map(|card| {
            card.page
                .replace("/*{{STYLE}}*/", STYLE)
                .replace("/*{{BRIDGE}}*/", BRIDGE)
        })
        .collect()
});

/// The cards as resources, for `resources/list`.
pub fn resources() -> Vec<Resource> {
    CARDS
        .iter()
        .map(|card| {
            let mut resource = Resource::new(card.uri, card.name)
                .with_title(card.title)
                .with_description(card.description);
            resource.mime_type = Some(MIME.to_string());
            resource
        })
        .collect()
}

/// The card at `uri` for `resources/read`, its links pointing at the hub at `public_url`;
/// `None` for an address that is no card.
pub fn read(uri: &str, public_url: &str) -> Option<ReadResourceResult> {
    let index = CARDS.iter().position(|card| card.uri == uri)?;
    // A JSON string, with `<` written as an escape so no address can close the script.
    let hub = Value::String(public_url.trim_end_matches('/').to_string())
        .to_string()
        .replace('<', "\\u003c");
    let page = PAGES[index].replace("/*{{HUB}}*/\"\"", &hub);
    let contents = ResourceContents::text(page, uri)
        .with_mime_type(MIME)
        .with_meta(meta(json!({ "ui": { "prefersBorder": false, "csp": {} } })));
    Some(ReadResourceResult::new(vec![contents]))
}

/// `tool` with the card that draws its answer named in its `_meta`, under MCP Apps' key and
/// the older key ChatGPT also reads; a tool no card draws is left as it is.
pub fn with_card(mut tool: Tool) -> Tool {
    let Some(card) = CARDS
        .iter()
        .find(|card| card.tools.contains(&tool.name.as_ref()))
    else {
        return tool;
    };
    let mut fields = tool.meta.take().map(|meta| meta.0).unwrap_or_default();
    fields.insert("ui".to_string(), json!({ "resourceUri": card.uri }));
    fields.insert(
        "openai/outputTemplate".to_string(),
        Value::String(card.uri.to_string()),
    );
    tool.meta = Some(MetaObject(fields));
    tool
}

fn meta(value: Value) -> MetaObject {
    match value {
        Value::Object(fields) => MetaObject(fields),
        _ => MetaObject(serde_json::Map::new()),
    }
}

#[cfg(test)]
mod tests;
