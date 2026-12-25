//! How each AI client connects to a Devagotchi hub, as data.
//!
//! One JSON file per client under `catalog/<vendor>/<id>.json`, one schema generated from the
//! types here (`platform/contracts/schemas/connector.v1.schema.json`), and one renderer. `GET /api/v1/connectors`
//! (the hub's client catalog, which the UI's `/connect` page shows) and `devagotchi connect` read
//! this crate, so a client is
//! added in one file and appears everywhere. No network and no filesystem access: what a client
//! needs is decided by the data and the hub's address.
//!
//! `verification` says how far to trust an entry. `docs` means it was read from the vendor's
//! documentation on that date. `ci` means a real client connected in this repository's tests.

use std::sync::OnceLock;

mod catalog;
mod model;
#[cfg(test)]
mod tests;

pub use model::*;

/// The schema's identifier, carried by every catalog file.
pub const SCHEMA: &str = "devagotchi.connector/v1";
/// What the catalog's text stands in for a server's name.
pub const SERVER_NAME: &str = "devagotchi";
/// What a rendered configuration shows where the person's own key goes.
pub const KEY_PLACEHOLDER: &str = "dgk_YOUR_KEY";
/// The identifier `GET /api/v1/connectors` answers with.
pub const ANSWER_SCHEMA: &str = "devagotchi.connectors-answer/v1";

impl Connector {
    /// Exactly what a person does to connect this client to the hub at `mcp_url`.
    pub fn render(&self, mcp_url: &str) -> Rendered {
        let hub = mcp_url.strip_suffix("/mcp").unwrap_or(mcp_url);
        let fill = |text: &String| {
            text.replace("{hub}", hub)
                .replace("{name}", SERVER_NAME)
                .replace("{url}", mcp_url)
                .replace("{key}", KEY_PLACEHOLDER)
        };
        Rendered {
            id: self.id.clone(),
            name: self.name.clone(),
            vendor: self.vendor.clone(),
            surface: self.surface,
            remote_mcp: self.remote_mcp,
            kind: self.install.kind,
            plugin: self.plugin.as_ref().map(|plugin| Plugin {
                steps: plugin.steps.iter().map(fill).collect(),
            }),
            command: self.install.command.as_ref().map(fill),
            snippet: self.install.snippet.as_ref().map(fill),
            key_snippet: self.install.key_snippet.as_ref().map(fill),
            config_path: self.install.config_path.clone(),
            project_config_path: self.install.project_config_path.clone(),
            format: self.install.format,
            steps: self.install.ui_steps.iter().map(fill).collect(),
            instructions_file: self.instructions_file.clone(),
            plan_limits: self.plan_limits.clone(),
            proof: self.verification.level,
            checked_on: self.verification.on.clone(),
            docs: self.verification.docs.clone(),
            gaps: self.verification.gaps.clone(),
        }
    }
}

/// Every connector, in the catalog's order. A catalog file that does not read fails the
/// repository's tests, so one that reaches here reads.
pub fn all() -> &'static [Connector] {
    static CATALOG: OnceLock<Vec<Connector>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut connectors: Vec<Connector> = catalog::FILES
            .iter()
            .map(|(path, text)| {
                serde_json::from_str(text).unwrap_or_else(|error| panic!("{path}: {error}"))
            })
            .collect();
        connectors.sort_by(|a, b| (a.surface, &a.name).cmp(&(b.surface, &b.name)));
        connectors
    })
}

pub fn find(id: &str) -> Option<&'static Connector> {
    all().iter().find(|connector| connector.id == id)
}

/// The names an AI client answers to, from the name it registered with this hub: the catalog's
/// aliases that appear in that name as whole words, so `Claude Code` answers to `claude` and
/// `claude-code` but not to `claude-desktop`, and an `Authorized` client is not `zed`.
pub fn aliases_for_client(client_name: &str) -> Vec<String> {
    let words: String = client_name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = format!("-{words}-");
    let mut names: Vec<String> = Vec::new();
    for connector in all() {
        for alias in &connector.aliases {
            if name.contains(&format!("-{alias}-")) && !names.contains(alias) {
                names.push(alias.clone());
            }
        }
    }
    names
}

/// The JSON Schema every catalog file follows.
pub fn schema() -> serde_json::Value {
    serde_json::to_value(schemars::schema_for!(Connector)).expect("connector schema")
}

/// The answer for the hub whose MCP endpoint is `mcp_url`.
pub fn answer(mcp_url: &str) -> ConnectorsAnswer {
    ConnectorsAnswer {
        schema: ANSWER_SCHEMA.to_string(),
        mcp_url: mcp_url.to_string(),
        connectors: all()
            .iter()
            .map(|connector| connector.render(mcp_url))
            .collect(),
    }
}
