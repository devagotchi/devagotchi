//! Events's types and rules, and the wire types its endpoints carry (`.ai/patterns/api.md`).
//! No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What happened, by kind: the catalog. Each kind's words are written here once, and every
/// surface shows the event's stored words, so the dashboard, the phone and the AI app agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A machine answered a call: an operation settled, a command finished.
    MachineResponded,
    /// A machine's link came up.
    MachineOnline,
    /// A machine's link has been down a while.
    MachineOffline,
    /// Something waits for the person (an ask, #398).
    AskWaiting,
    /// The person answered an ask.
    AskAnswered,
    /// An AI app connected to the account.
    AiConnected,
    /// An AI app's connection ended.
    AiEnded,
    /// The person installed the phone app.
    PhoneInstalled,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::MachineResponded,
        Kind::MachineOnline,
        Kind::MachineOffline,
        Kind::AskWaiting,
        Kind::AskAnswered,
        Kind::AiConnected,
        Kind::AiEnded,
        Kind::PhoneInstalled,
    ];

    /// Its name in the stream and on the wire.
    pub const fn id(self) -> &'static str {
        match self {
            Kind::MachineResponded => "machine.responded",
            Kind::MachineOnline => "machine.online",
            Kind::MachineOffline => "machine.offline",
            Kind::AskWaiting => "ask.waiting",
            Kind::AskAnswered => "ask.answered",
            Kind::AiConnected => "ai.connected",
            Kind::AiEnded => "ai.ended",
            Kind::PhoneInstalled => "phone.installed",
        }
    }

    /// The kind named `id`, if the catalog has it.
    pub fn of(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// Its words for `subject`, with `detail` after a colon when there is one: written once here.
    pub fn words(self, subject: &str, detail: Option<&str>) -> String {
        let said = match self {
            Kind::MachineResponded => format!("Machine {subject} responded"),
            Kind::MachineOnline => format!("Machine {subject} is online"),
            Kind::MachineOffline => format!("Machine {subject} went offline"),
            Kind::AskWaiting => format!("Waiting for you: {subject}"),
            Kind::AskAnswered => format!("Answered: {subject}"),
            Kind::AiConnected => format!("{subject} connected"),
            Kind::AiEnded => format!("{subject}'s connection ended"),
            Kind::PhoneInstalled => "Your phone app is installed".to_string(),
        };
        let said: String = match detail.map(str::trim).filter(|detail| !detail.is_empty()) {
            Some(detail) => format!("{said}: {detail}"),
            None => said,
        };
        // The column holds 500 characters; the words never outgrow it.
        said.chars().take(500).collect()
    }
}

/// One thing that happened to an account, as its producer hands it to `service::Events::append`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Happened<'a> {
    pub kind: Kind,
    /// The machine, the ask or the app it is about (at most 200 characters).
    pub subject: &'a str,
    pub detail: Option<&'a str>,
    /// The event's one page.
    pub link: Option<&'a str>,
}

/// `GET /api/v1/activity?after=&limit=`: the cursor to read after (the last `seq` read; 0 or none
/// from the start) and how many at most (1 to 200, default 50).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct EventsListQuery {
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub after: Option<i64>,
    pub limit: Option<u32>,
}

/// `GET /api/v1/activity`: its answer, oldest first, and the cursor to read after next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventsListAnswer {
    pub events: Vec<Event>,
    /// The last `seq` in `events`, or the cursor asked for when there are none.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub cursor: i64,
}

/// One event, as every surface shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Event {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: i64,
    /// Its kind's id (`machine.responded` …).
    pub kind: String,
    pub subject: String,
    /// What happened, in the catalog's words.
    pub words: String,
    pub link: Option<String>,
    /// When, in Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: u64,
}
