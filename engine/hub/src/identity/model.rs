//! Identity's wire types and the data its decisions read: the five checkable permissions a
//! person gives an AI app (`connect-scopes-and-guest-merge.md` §A), the one row each hub tool
//! has in them, the words for each switch, and the consent JSON the connect screen reads
//! (`GET /api/v1/identity/consent`, [`crate::identity::http`]).
//!
//! The types the UI sees derive `specta::Type` under the crate's `typescript` feature, so
//! its client is generated from them (`devtool/api-codegen`); the hub that ships does not
//! compile specta. Every word here is data, kept apart from the code that shows it, so it
//! can move to the site's content files (ui.md U8) without touching a decision.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One checkable permission: what a person lets a connected AI app do. A token holds a set
/// of them (`identity::service::Scopes`); a tool needs one of them, or none ([`Needs`]).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub enum Scope {
    /// Run programs on the person's machines.
    #[serde(rename = "machines.run")]
    MachinesRun,
    /// Read and change files on the person's machines.
    #[serde(rename = "machines.files")]
    MachinesFiles,
    /// Add, update and request access to machines.
    #[serde(rename = "machines.manage")]
    MachinesManage,
    /// Work on the person's Agentic Factory Flow boards with other AIs.
    #[serde(rename = "agenticff")]
    Agenticff,
    /// Ask the person to approve risky steps.
    #[serde(rename = "approvals")]
    Approvals,
}

impl Scope {
    /// Every scope, in the order the switches show.
    pub const ALL: [Scope; 5] = [
        Scope::MachinesRun,
        Scope::MachinesFiles,
        Scope::MachinesManage,
        Scope::Agenticff,
        Scope::Approvals,
    ];

    /// Its name on the wire: in `scope`, `scopes_supported` and the consent JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Scope::MachinesRun => "machines.run",
            Scope::MachinesFiles => "machines.files",
            Scope::MachinesManage => "machines.manage",
            Scope::Agenticff => "agenticff",
            Scope::Approvals => "approvals",
        }
    }

    pub fn parse(text: &str) -> Option<Scope> {
        Scope::ALL.into_iter().find(|scope| scope.as_str() == text)
    }

    /// The words for its switch.
    pub fn words(self) -> &'static Words {
        WORDS
            .iter()
            .find(|words| words.scope == self)
            .expect("every scope has its words (`every_scope_has_its_words`)")
    }
}

/// The scope that asks for a refresh token (RFC 6749 §6), always granted when asked.
pub const OFFLINE_ACCESS: &str = "offline_access";

/// The scope every AI client asked for before the five existed: it means all five, and a
/// token that holds it (every token issued before them) keeps all five.
pub const ALL_TOOLS: &str = "mcp";

/// What `scopes_supported` lists (RFC 8414, RFC 9728): the five, and `offline_access`.
pub fn supported() -> Vec<&'static str> {
    Scope::ALL
        .iter()
        .map(|scope| scope.as_str())
        .chain([OFFLINE_ACCESS])
        .collect()
}

/// The refusal a call outside its token's scopes gets, as a tool execution error.
pub const SCOPE_MISSING: &str = "scope_missing";

/// Where, on this hub, a person turns an app's switches on: the account's connected apps.
pub const APPS_PATH: &str = "/account#apps";

/// The words a person reads for one switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub scope: Scope,
    /// The switch: "Run programs on your machines".
    pub label: &'static str,
    /// Its tooltip: what an app can do with it, in plain words.
    pub tip: &'static str,
    /// What the app was not allowed, for the refusal: "This app was not allowed to {refused}."
    pub refused: &'static str,
}

/// Every switch's words, in [`Scope::ALL`]'s order.
pub const WORDS: [Words; 5] = [
    Words {
        scope: Scope::MachinesRun,
        label: "Run programs on your machines",
        tip: "Run commands, scripts and builds on the machines you connected, as their account, follow them and stop them.",
        refused: "run programs on your machines",
    },
    Words {
        scope: Scope::MachinesFiles,
        label: "Read and change files on your machines",
        tip: "Read, search, write, move and create files and folders on the machines you connected, where each machine allows.",
        refused: "read and change files on your machines",
    },
    Words {
        scope: Scope::MachinesManage,
        label: "Add, update and request access to machines",
        tip: "Add a machine, rename it, check that it answers, change its job limits, ask you for access to more, and use the outside services you connected.",
        refused: "add, update and request access to machines",
    },
    Words {
        scope: Scope::Agenticff,
        label: "Work on your Agentic Factory Flow boards with other AIs",
        tip: "Read and work tickets on your boards, leave notes for the other AIs and ask one for a second opinion. Without it, this app works alone.",
        refused: "work on your Agentic Factory Flow boards with other AIs",
    },
    Words {
        scope: Scope::Approvals,
        label: "Ask you to approve risky steps",
        tip: "Ask you before it takes a step that needs your yes, and wait for your answer.",
        refused: "ask you to approve risky steps",
    },
];

/// What a connected app can never do, whatever its switches say.
pub const NEVER: [&str; 3] = [
    "It never sees your password or how you sign in.",
    "It never reaches another person's machines.",
    "It never gets past an approval you have not given.",
];

/// What one hub tool needs from its caller's token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    /// Nothing: it says who the app is, what it can reach and what it is missing.
    Always,
    /// The one scope that allows it.
    Switch(Scope),
}

use Needs::{Always, Switch};
use Scope::{Agenticff, Approvals, MachinesFiles, MachinesManage, MachinesRun};

/// One row per tool the hub serves (`crate::mcp::tool_names()`): what it needs. A tool with
/// no row is refused to every token, and `every_hub_tool_has_one_row` fails until it has one.
pub const TOOLS: &[(&str, Needs)] = &[
    // Who it is, what it can reach and what it is missing; workflows and offers.
    ("whoami", Always),
    ("machines", Always),
    ("machines_list", Always),
    ("workflow_list", Always),
    ("workflow_start", Always),
    ("workflow_status", Always),
    ("workflow_wait", Always),
    ("workflow_cancel", Always),
    ("offers", Always),
    ("offers_accept", Always),
    // The app's own calls, read back from the audit: they change nothing.
    ("get_recent_tool_calls", Always),
    ("get_usage_stats", Always),
    // machines.run
    ("run", Switch(MachinesRun)),
    ("operation_start", Switch(MachinesRun)),
    ("operation_get", Switch(MachinesRun)),
    ("operation_list", Switch(MachinesRun)),
    ("operation_read", Switch(MachinesRun)),
    ("operation_wait", Switch(MachinesRun)),
    ("operation_input", Switch(MachinesRun)),
    ("operation_resize", Switch(MachinesRun)),
    ("operation_heartbeat", Switch(MachinesRun)),
    ("operation_cancel", Switch(MachinesRun)),
    ("list_processes", Switch(MachinesRun)),
    ("kill_process", Switch(MachinesRun)),
    ("read_url", Switch(MachinesRun)),
    // machines.files
    ("read_file", Switch(MachinesFiles)),
    ("read_multiple_files", Switch(MachinesFiles)),
    ("read_image", Switch(MachinesFiles)),
    ("list_directory", Switch(MachinesFiles)),
    ("get_file_info", Switch(MachinesFiles)),
    ("search_files", Switch(MachinesFiles)),
    ("write_file", Switch(MachinesFiles)),
    ("edit_file", Switch(MachinesFiles)),
    ("create_directory", Switch(MachinesFiles)),
    ("move_file", Switch(MachinesFiles)),
    ("delete_file", Switch(MachinesFiles)),
    // machines.manage: machines, their broker settings, access, and outside services.
    ("machine_add", Switch(MachinesManage)),
    ("machine_update", Switch(MachinesManage)),
    ("machine_inspect", Switch(MachinesManage)),
    ("get_config", Switch(MachinesManage)),
    ("set_config_value", Switch(MachinesManage)),
    ("request_access", Switch(MachinesManage)),
    ("wait_for_access", Switch(MachinesManage)),
    ("my_grants", Switch(MachinesManage)),
    ("capabilities_list", Switch(MachinesManage)),
    ("connections", Switch(MachinesManage)),
    ("connection_call", Switch(MachinesManage)),
    // agenticff: the boards, and the words the AIs share on them.
    ("board_attach", Switch(Agenticff)),
    ("board_bind", Switch(Agenticff)),
    ("board_claim", Switch(Agenticff)),
    ("board_complete", Switch(Agenticff)),
    ("board_create", Switch(Agenticff)),
    ("board_dep", Switch(Agenticff)),
    ("board_events", Switch(Agenticff)),
    ("board_force_release", Switch(Agenticff)),
    ("board_get", Switch(Agenticff)),
    ("board_handoff", Switch(Agenticff)),
    ("board_heartbeat", Switch(Agenticff)),
    ("board_inbox", Switch(Agenticff)),
    ("board_issue_checkpoint", Switch(Agenticff)),
    ("board_issue_context", Switch(Agenticff)),
    ("board_list", Switch(Agenticff)),
    ("board_note", Switch(Agenticff)),
    ("board_prime", Switch(Agenticff)),
    ("board_ready", Switch(Agenticff)),
    ("board_release", Switch(Agenticff)),
    ("board_settings", Switch(Agenticff)),
    ("board_update", Switch(Agenticff)),
    ("board_verify", Switch(Agenticff)),
    ("board_wait", Switch(Agenticff)),
    ("board_wake", Switch(Agenticff)),
    ("lexicon_propose", Switch(Agenticff)),
    ("lexicon_review", Switch(Agenticff)),
    ("lexicon_resolve", Switch(Agenticff)),
    ("lexicon_handoff", Switch(Agenticff)),
    ("dictionary_get", Switch(Agenticff)),
    // approvals
    ("approval_request", Switch(Approvals)),
    ("approval_wait", Switch(Approvals)),
];

/// What `tool` needs, when it has a row.
pub fn needs(tool: &str) -> Option<Needs> {
    TOOLS
        .iter()
        .find(|(name, _)| *name == tool)
        .map(|(_, needs)| *needs)
}

/// An authorization request, as the AI client sent it to `/oauth/authorize`: the input of
/// the consent JSON as well, which the connect screen passes on unchanged. Unknown
/// parameters are ignored, not refused: OAuth requires it of an authorization server
/// (RFC 6749 §3.1), so this one input is open where G2 closes the others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AuthorizeQuery {
    #[serde(default)]
    pub response_type: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub redirect_uri: Option<String>,
    #[serde(default)]
    pub code_challenge: Option<String>,
    #[serde(default)]
    pub code_challenge_method: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    /// Space-separated: the five ([`Scope`]), `offline_access`, or `mcp` for all five.
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub resource: Option<String>,
}

/// `GET /api/v1/identity/consent`: what the connect screen shows a person before they let
/// an AI app in, and the choices it offers them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConsentAnswer {
    /// The name the app registered with: "Claude".
    pub app: String,
    /// Where approving sends the person back to: the app's redirect address's origin.
    pub origin: String,
    /// The account the app will act as, by its name; `null` when Connect makes a new one.
    pub account: Option<String>,
    /// One switch per scope the app asked for, each on to start with: the person can turn
    /// any off, never one on that the app did not ask for.
    pub scopes: Vec<ConsentScope>,
    /// What the app can never do, whatever its switches say.
    pub never: Vec<String>,
    /// How long the connection may last.
    pub session_hours: SessionHours,
}

/// One switch on the connect screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ConsentScope {
    pub id: Scope,
    /// The switch's words.
    pub label: String,
    /// Its tooltip.
    pub tip: String,
    /// Whether it starts on.
    pub on: bool,
}

/// The connection lengths offered, in hours, and the one chosen to start with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SessionHours {
    pub offered: Vec<u32>,
    pub default: u32,
}
