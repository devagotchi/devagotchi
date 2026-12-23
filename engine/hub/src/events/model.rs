//! Events's types and rules, and the wire types its endpoints carry (`.ai/engine/patterns/api.md`).
//! No IO here.
//!
//! An event is kept as facts, not as a sentence: who acted (the actor, with its name as it was
//! then), what it was about (the subject), the AI client and session it came through, and the
//! kind's own facts (an exit code). Its words are written when it is read ([`worded`]), so
//! every surface agrees today, and a reworded catalog, another language or a dashboard that
//! counts exit codes reads the same rows.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What happened, by kind: the catalog. Each kind's words are written here once.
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
    /// What the person may do, what is on for them or what their plan includes changed (a role
    /// given, taken or changed, their plan, a flag's rule): the UI reads the one answer again
    /// (`identity_session_get`, ADR 0027 point 2). Its `why`: `role`, `plan` or `flag`.
    AccessChanged,
}

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::MachineResponded,
        Kind::MachineOnline,
        Kind::MachineOffline,
        Kind::AskWaiting,
        Kind::AskAnswered,
        Kind::AiConnected,
        Kind::AiEnded,
        Kind::PhoneInstalled,
        Kind::AccessChanged,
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
            Kind::AccessChanged => "access.changed",
        }
    }

    /// The kind named `id`, if the catalog has it.
    pub fn of(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// Its words, from the actor's and the subject's names and its facts: written once here.
    pub fn words(self, actor: &str, subject: &str, facts: &Value) -> String {
        let said = match self {
            Kind::MachineResponded => match outcome(facts) {
                Some(outcome) => format!("Machine {actor} responded: {outcome}"),
                None => format!("Machine {actor} responded"),
            },
            Kind::MachineOnline => format!("Machine {actor} is online"),
            Kind::MachineOffline => format!("Machine {actor} went offline"),
            Kind::AskWaiting => format!("Waiting for you: {subject}"),
            Kind::AskAnswered => format!("Answered: {subject}"),
            Kind::AiConnected => format!("{actor} connected"),
            Kind::AiEnded => format!("{actor}'s connection ended"),
            Kind::PhoneInstalled => "Your phone app is installed".to_string(),
            Kind::AccessChanged => match facts.get("why").and_then(Value::as_str) {
                Some("role") => "Your role here changed".to_string(),
                Some("plan") => "Your plan changed".to_string(),
                _ => "What is on for you here changed".to_string(),
            },
        };
        said.chars().take(WORDS_MAX).collect()
    }
}

/// The most characters an event's words run to.
pub const WORDS_MAX: usize = 300;

/// How an operation ended, from `machine.responded`'s facts: "exit 0", "failed, exit 2",
/// "timed out".
fn outcome(facts: &Value) -> Option<String> {
    let state = facts.get("state").and_then(Value::as_str)?;
    let code = facts.get("exit_code").and_then(Value::as_i64);
    Some(match (state, code) {
        ("succeeded", Some(code)) => format!("exit {code}"),
        ("failed", Some(code)) => format!("failed, exit {code}"),
        (state, _) => state.replace('_', " "),
    })
}

/// Who acts in an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    /// A machine, by its name.
    Machine,
    /// The person themself (the web, the phone app).
    Person,
    /// An AI app, by the name its client registered.
    Ai,
    /// The hub on its own (a link timing out).
    System,
}

impl ActorKind {
    pub const ALL: [ActorKind; 4] = [
        ActorKind::Machine,
        ActorKind::Person,
        ActorKind::Ai,
        ActorKind::System,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ActorKind::Machine => "machine",
            ActorKind::Person => "person",
            ActorKind::Ai => "ai",
            ActorKind::System => "system",
        }
    }
}

/// Someone or something, by a lasting id and its name at the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named<'a> {
    pub id: &'a str,
    pub name: &'a str,
}

/// The AI client and session a call came through, as the MCP handler knows them
/// (`service::acting`): what an event its call caused is credited to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Acting {
    /// The MCP session, as its label (`ops::audit::details::session_label`), never its id.
    pub session: Option<String>,
    /// The name its AI client registered with.
    pub client: Option<String>,
}

/// One thing that happened to an account, as its producer hands it to `service::Events`.
#[derive(Debug, Clone, PartialEq)]
pub struct Happened<'a> {
    pub kind: Kind,
    pub actor_kind: ActorKind,
    pub actor: Named<'a>,
    /// The ask or the operation it is about, when it is about one.
    pub subject: Option<Named<'a>>,
    /// The call it came through, when a call caused it.
    pub acting: Option<&'a Acting>,
    /// The kind's own facts (`machine.responded`: `operation`, `state`, `exit_code`). Never a
    /// command line or anything a person typed: those may hold secrets.
    pub facts: Value,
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventsListAnswer {
    pub events: Vec<Event>,
    /// The last `seq` in `events`, or the cursor asked for when there are none.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub cursor: i64,
}

/// Who acted, as the wire carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventActor {
    /// `machine`, `person`, `ai` or `system`.
    pub kind: String,
    pub id: String,
    /// Its name when it acted.
    pub name: String,
}

/// What an event is about, as the wire carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventSubject {
    pub id: String,
    pub name: String,
}

/// One event, as every surface shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Event {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: i64,
    /// Its kind's id (`machine.responded` …).
    pub kind: String,
    pub actor: EventActor,
    pub subject: Option<EventSubject>,
    /// The MCP session it came through, as a label.
    pub session: Option<String>,
    /// The AI client it came through.
    pub client: Option<String>,
    /// The kind's own facts.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Unknown))]
    pub facts: Value,
    /// What happened, in the catalog's words, written as it is read.
    pub words: String,
    pub link: Option<String>,
    /// When, in Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: u64,
}

/// `event` with its words written from its facts. A kind the catalog no longer has keeps its id
/// as its words, so an old row still reads.
pub fn worded(mut event: Event) -> Event {
    let subject = event
        .subject
        .as_ref()
        .map_or("", |subject| subject.name.as_str());
    event.words = match Kind::of(&event.kind) {
        Some(kind) => kind.words(&event.actor.name, subject, &event.facts),
        None => event.kind.clone(),
    };
    event
}
