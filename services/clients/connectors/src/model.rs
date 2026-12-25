//! The catalog's types and the answers rendered from them: the wire contract. Each type the
//! hub's API answers with derives `specta::Type` under the `typescript` feature, so the UI's
//! TypeScript is generated from these definitions (`devtool/api-codegen`) and never written
//! by hand; the build the hub ships does not compile specta.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where a client runs, which is how a person looks for it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum Surface {
    Cli,
    Ide,
    Desktop,
    Web,
    Api,
    AgentFramework,
}

impl Surface {
    pub const ALL: [Surface; 6] = [
        Surface::Cli,
        Surface::Ide,
        Surface::Desktop,
        Surface::Web,
        Surface::Api,
        Surface::AgentFramework,
    ];

    /// The heading a person looks under.
    pub fn title(self) -> &'static str {
        match self {
            Surface::Cli => "In your terminal",
            Surface::Ide => "In your editor",
            Surface::Desktop => "Desktop apps",
            Surface::Web => "On the web",
            Surface::Api => "Through an API",
            Surface::AgentFramework => "Your own agents",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Transport {
    StreamableHttp,
    Sse,
    Stdio,
}

/// How a person or an agent sets it up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum InstallKind {
    CliCommand,
    ConfigFile,
    UiSteps,
    ApiParameter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum ConfigFormat {
    Json,
    Toml,
    Yaml,
}

/// `null` everywhere means the vendor's documentation did not say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Auth {
    pub oauth: Option<bool>,
    pub dynamic_client_registration: Option<bool>,
    pub bearer_header: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ConfigPaths {
    pub macos: Option<String>,
    pub linux: Option<String>,
    pub windows: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Install {
    pub kind: InstallKind,
    /// The exact command, with `{name}` and `{url}`.
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub config_path: Option<ConfigPaths>,
    #[serde(default)]
    pub project_config_path: Option<String>,
    #[serde(default)]
    pub format: Option<ConfigFormat>,
    /// The exact configuration for a remote server, with `{name}` and `{url}`.
    #[serde(default)]
    pub snippet: Option<String>,
    /// The configuration with an API key instead of OAuth, with `{name}`, `{url}` and `{key}`.
    #[serde(default)]
    pub key_snippet: Option<String>,
    /// Steps in the client's own interface, with `{name}` and `{url}`.
    #[serde(default)]
    pub ui_steps: Vec<String>,
}

/// How far an entry has been proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum Proof {
    /// Read from the vendor's documentation.
    Docs,
    /// A real client connected in this repository's tests.
    Ci,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub level: Proof,
    /// `YYYY-MM-DD`.
    pub on: String,
    /// The vendor's pages this was read from.
    pub docs: Vec<String>,
    /// The test that proves it, when `level` is `ci`.
    #[serde(default)]
    pub test: Option<String>,
    /// What the documentation did not confirm.
    #[serde(default)]
    pub gaps: Option<String>,
}

/// The client's Devagotchi plugin, where it has one (`services/clients/plugins/`): the lines a person runs, in
/// order, with `{hub}` (the hub's address, without `/mcp`), `{url}` and `{name}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    pub steps: Vec<String>,
}

/// One AI client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Connector {
    pub schema: String,
    /// `[a-z0-9-]`, the file's name and what `devagotchi connect` takes.
    pub id: String,
    pub name: String,
    /// `[a-z0-9-]`, the folder it lives in.
    pub vendor: String,
    pub surface: Surface,
    /// Whether it can reach a hub over the network by itself. `null`: not documented.
    pub remote_mcp: Option<bool>,
    pub transports: Vec<Transport>,
    pub auth: Auth,
    pub install: Install,
    /// The Devagotchi plugin for this client, the way in that needs no configuration by hand.
    #[serde(default)]
    pub plugin: Option<Plugin>,
    /// The project instruction file it reads.
    #[serde(default)]
    pub instructions_file: Option<String>,
    pub hooks: Option<bool>,
    /// A plan it needs for custom connectors.
    #[serde(default)]
    pub plan_limits: Option<String>,
    /// The lowercase names a note can be addressed to, and that its OAuth client name is
    /// matched against.
    pub aliases: Vec<String>,
    pub verification: Verification,
}

/// A connector with this hub's address filled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Rendered {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub surface: Surface,
    pub remote_mcp: Option<bool>,
    pub kind: InstallKind,
    /// The plugin's lines with this hub filled in, when the client has a Devagotchi plugin.
    pub plugin: Option<Plugin>,
    pub command: Option<String>,
    pub snippet: Option<String>,
    pub key_snippet: Option<String>,
    pub config_path: Option<ConfigPaths>,
    pub project_config_path: Option<String>,
    pub format: Option<ConfigFormat>,
    pub steps: Vec<String>,
    pub instructions_file: Option<String>,
    pub plan_limits: Option<String>,
    pub proof: Proof,
    pub checked_on: String,
    pub docs: Vec<String>,
    pub gaps: Option<String>,
}

/// `GET /api/v1/connectors`: how to connect every client to the hub at `mcp_url`. The UI's
/// types are generated from this one definition (`devtool/api-codegen`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConnectorsAnswer {
    /// [`ANSWER_SCHEMA`].
    pub schema: String,
    /// The hub's MCP endpoint, which every client connects to.
    pub mcp_url: String,
    /// Every client, in the catalog's order.
    pub connectors: Vec<Rendered>,
}
