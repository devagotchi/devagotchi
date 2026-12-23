//! Identity's wire types and the data its decisions read: the five checkable permissions a
//! person gives an AI app (`connect-scopes-and-guest-merge.md` §A), the one row each hub tool
//! has in them, the words for each switch, and the consent JSON the connect screen reads
//! (`GET /api/v1/identity/consent`, [`crate::identity::http`]). And moving a guest account
//! into a real one (§B): its preview, the answers to its clashes and its receipt
//! (`/api/v1/identity/move-guest`).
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

/// Where, on this hub, a person turns an app's switches on: their connected apps
/// (`ui/src/routes/(app)/apps/`, `identity::apps`).
pub const APPS_PATH: &str = "/apps";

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
    // Feedback: the person's own draft, which the person sends from the hub's page.
    ("give_feedback", Always),
    // Your own diagnostics bundles: what you exported, read back.
    ("diagnostics_get", Always),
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
    ("operation_hand_off", Switch(MachinesRun)),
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
    ("search_start", Switch(MachinesFiles)),
    ("search_read", Switch(MachinesFiles)),
    ("search_stop", Switch(MachinesFiles)),
    ("search_list", Switch(MachinesFiles)),
    ("read_pdf", Switch(MachinesFiles)),
    ("write_pdf", Switch(MachinesFiles)),
    ("edit_pdf", Switch(MachinesFiles)),
    ("read_xlsx", Switch(MachinesFiles)),
    ("write_xlsx", Switch(MachinesFiles)),
    ("edit_xlsx", Switch(MachinesFiles)),
    ("read_docx", Switch(MachinesFiles)),
    ("write_docx", Switch(MachinesFiles)),
    ("edit_docx", Switch(MachinesFiles)),
    ("write_file", Switch(MachinesFiles)),
    ("edit_file", Switch(MachinesFiles)),
    ("create_directory", Switch(MachinesFiles)),
    ("move_file", Switch(MachinesFiles)),
    ("file_copy", Switch(MachinesFiles)),
    ("delete_file", Switch(MachinesFiles)),
    // machines.manage: machines, their broker settings, access, and outside services.
    ("machine_add", Switch(MachinesManage)),
    ("machine_update", Switch(MachinesManage)),
    // It only asks the person, who presses Install themselves; the install itself is `run`.
    ("ai_cli_install", Switch(MachinesManage)),
    ("machine_inspect", Switch(MachinesManage)),
    ("get_config", Switch(MachinesManage)),
    ("set_config_value", Switch(MachinesManage)),
    ("request_access", Switch(MachinesManage)),
    ("wait_for_access", Switch(MachinesManage)),
    ("my_grants", Switch(MachinesManage)),
    ("capabilities_list", Switch(MachinesManage)),
    ("connections", Switch(MachinesManage)),
    ("connection_add", Switch(MachinesManage)),
    ("connection_call", Switch(MachinesManage)),
    ("email_send", Switch(MachinesManage)),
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

pub use super::apps::model::{
    AppChanged, AppEnd, AppScopesSet, AppSwitch, ConnectedApp, ConnectedApps,
};
/// The consent JSON's wire types live in `identity::consent`; the codegen reads them here.
pub use super::consent::{
    ApprovalForm, AuthorizeQuery, ConsentAnswer, ConsentScope, FormField, SessionHours,
};
/// The first accounts' wire types live in `identity::onboarding::model`.
pub use super::onboarding::model::{
    AccountMade, AgeAnswer, BuiltinAnswer, ClaimAnswer, ClaimIn, ClaimState, InviteCheck,
    InviteCheckIn, IssuerView, PersonIn, PropagationAnswer, PropagationSet, ResetAnswer, ResetAsk,
    ResetAsked, ResetDone, ResetSet, SentField, SignUpAnswer, SignUpIn,
};
/// The connected apps' wire types live in `identity::apps::model`; the codegen reads them here.
pub use super::profile::model::{
    GoogleFill, ProfileAnswer, ProfileSet, UsernameAnswer, UsernameQuery, UsernameState,
    WELCOME_PATH,
};
/// The Security page's wire types live in `identity::security::model`.
pub use super::security::model::{
    BrowserSession, PasswordChange, PasswordState, SecurityAnswer, SessionEnd,
};

// Moving a guest account into a real one (`connect-scopes-and-guest-merge.md` §B).

/// The answer a browser signed in to a guest gets when the sign-in it proved already reaches
/// another account: what would move, and where to decide (`identity::service::move_guest_offer`).
pub const MOVE_GUEST: &str = "move_guest";

/// Where the person decides about a move: the move screen (plan M4).
pub const MOVE_GUEST_PATH: &str = "/account/move-guest";

/// `GET /api/v1/identity/move-guest`: what moving the guest this browser is signed in to into
/// the account its sign-in reached would do. Nothing is written until the confirm.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MoveGuestPreview {
    /// The guest account, by its name.
    pub guest: String,
    /// The account it moves into, by its name.
    pub into: String,
    /// How many of each would move, every clash moved as it is.
    pub counts: MoveCounts,
    /// The guest's machines: each name now, and the name the account reaches it by after.
    pub machines: Vec<MovingItem>,
    /// The guest's connected AI apps, by the name each registered with: they keep working,
    /// as the account, with the switches and the session end they have now.
    pub apps: Vec<String>,
    /// The guest's boards, each name now and after.
    pub boards: Vec<MovingItem>,
    pub offers: OffersMove,
    /// The names both accounts use. The confirm answers each one; none has a default.
    pub clashes: Vec<Clash>,
    /// What the person reads.
    pub message: String,
}

/// One machine or board of the guest's, and the name it has after the move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MovingItem {
    pub name: String,
    pub after: String,
}

/// How many of each.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MoveCounts {
    pub machines: u32,
    pub apps: u32,
    pub boards: u32,
    /// 1 when the guest's yes to the site's offers moves.
    pub offers: u32,
}

/// What happens to the guest's yes to the site's offers: there is none, it moves, or the
/// account's own yes stays (one per tenant).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum OffersMove {
    None,
    Moves,
    YoursKept,
}

/// A name the guest and the account both use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Clash {
    pub kind: ClashKind,
    pub name: String,
    /// The choices this clash takes.
    pub choices: Vec<ClashChoice>,
    /// The name the guest's is reached by when both are kept.
    pub both_as: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum ClashKind {
    Machine,
    Board,
}

/// One answer to a clash (ui.md U10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum ClashChoice {
    /// Keep the account's: the guest's does not move (a machine is revoked, a board stays
    /// with the closed guest).
    KeepYours,
    /// Keep the guest's under the new name given (`rename`); the account's stays. Boards only:
    /// a machine's name is the one it joined with.
    Rename,
    /// Keep both: the guest's moves in as `both_as`.
    KeepBoth,
}

/// `POST /api/v1/identity/move-guest`: move it, with an answer for every clash.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct MoveGuestConfirm {
    #[serde(default)]
    pub choices: Vec<ClashAnswer>,
}

/// The person's answer to one clash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ClashAnswer {
    pub kind: ClashKind,
    pub name: String,
    pub choice: ClashChoice,
    /// The new name, with `rename` and only then.
    #[serde(default)]
    pub rename: Option<String>,
}

/// The receipt of a move (ui.md U11): what moved, what stayed, and what each tenant's chain
/// recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MoveGuestReceipt {
    /// The account everything moved into, by its name.
    pub into: String,
    pub moved: MoveCounts,
    /// What stayed with the closed guest: the clashes answered `keep_yours`.
    pub left: MoveCounts,
    /// The guest's sign-in sessions that ended.
    pub sessions_ended: u32,
    /// The `account.merged` record on the guest's chain, then on the account's.
    pub records: Vec<ChainRecord>,
}

/// One record on a tenant's chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ChainRecord {
    pub tenant: String,
    pub seq: u32,
    pub event: String,
    pub detail: String,
    pub hash: String,
}

/// `GET /api/v1/identity/session`: who the browser is signed in as, and which of the hub's own
/// pages their navigation shows them (the app shell, `ui/src/routes/(app)/+layout.svelte`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SessionAnswer {
    pub signed_in: bool,
    /// Signed in as the hub's built-in account (ADR 0020): the shell says so, and offers the
    /// master account while the hub has none.
    pub builtin: bool,
    /// The account still lacks something every account says (a username, an email, a first and
    /// last name, an age attestation): the shell sends it to `/welcome` first.
    pub needs_profile: bool,
    /// The name they gave, if any.
    pub name: Option<String>,
    /// On a hosted hub's staff: the operator console is theirs to see.
    pub staff: bool,
    /// An operator: they change what the console shows.
    pub operator: bool,
    /// The hub's owner or an operator: the hub's settings are theirs.
    pub settings: bool,
    /// The permissions they hold in Cloud Admin (`crate::authz`), as `domain:action`: which of its
    /// pages its menu shows them. Empty for anyone not on a hosted hub's staff. The engine checks
    /// each again on every call.
    pub permissions: Vec<String>,
}
