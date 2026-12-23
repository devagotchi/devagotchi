//! Flags' types (ADR 0027 point 1, `.ai/patterns/measurement.md`, OpenFeature's model): a flag as
//! the domain that owns it declares it, the rules staff set on top of it, what a flag is evaluated
//! against, and what an evaluation answers (its value, its variant and why). No IO here.
//!
//! A flag decides whether a behaviour runs; a setting is a value a behaviour uses; who may do
//! something is a permission (`crate::authz`), never a flag.

use devagotchi_contracts::Edition;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where staff change the hub's switches until Cloud Admin › Settings › Flags is built (F3).
pub const FLAGS_PATH: &str = "/cloud/settings/service";
/// The most rules staff set on one flag, and conditions in one rule.
pub const RULES_MAX: usize = 32;
pub const CONDITIONS_MAX: usize = 8;
/// The longest word a rule names (an account, a tenant, a role, a plan, a channel) or a string
/// flag holds.
pub const WORD_MAX: usize = 120;
/// When the release flags of 2026-12-22 go: a month out, by which the work they hide is finished
/// and they are deleted, or the date is moved with a reason in the same change.
pub const RELEASE_REMOVE_BY: &str = "2027-01-31";

/// What kind of flag (measurement.md, "Three kinds"; Hodgson's release and ops toggles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Hides unfinished work until it is finished, and is gone by `remove_by` (`YYYY-MM-DD`):
    /// after that day `flags::tests::release` fails.
    Release { remove_by: &'static str },
    /// A switch the service keeps: a kill switch, a diagnostic level, the sign-up rule.
    Ops,
}

/// A value as the code declares it: a flag's default, a declared rule's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixed {
    Bool(bool),
    Text(&'static str),
}

/// What a declared rule can ask of every hub: its edition and its build's channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Edition(Edition),
    /// `release`, `main`, `ci` or `dev` (`devagotchi_diagnostics::bundle::channel`).
    Channel(&'static str),
}

/// A rule as the code declares it: when every condition holds (none: always), this value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Declared {
    pub when: &'static [Where],
    pub value: Fixed,
}

/// A flag, as the domain that owns it declares it in its `model.rs` (`pub const FLAGS`), listed
/// by [`registry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag {
    /// `<domain>.<name>`: the domain that owns it, then what it switches.
    pub key: &'static str,
    pub kind: Kind,
    /// Its value when no rule matches; its type is this value's.
    pub default: Fixed,
    /// The rules it ships with, read after those staff set: the first that matches decides.
    pub rules: &'static [Declared],
    /// What it decides, in plain words, for the people who change it.
    pub label: &'static str,
    /// What a caller is told when it is off, in plain words: the gate's refusal's message.
    pub off: &'static str,
    /// Whether the UI is given its value for its caller (ADR 0027 point 2, the one answer).
    pub ui: bool,
    /// The words a string flag may hold (none: any word).
    pub values: &'static [&'static str],
}

impl Flag {
    /// The domain that owns it: its key's first part.
    pub fn owner(&self) -> &'static str {
        self.key.split('.').next().unwrap_or(self.key)
    }

    /// The type of value it holds.
    pub fn flag_type(&self) -> FlagType {
        match self.default {
            Fixed::Bool(_) => FlagType::Boolean,
            Fixed::Text(_) => FlagType::String,
        }
    }

    /// Whether `value` is one it holds: its type, and for a string flag one of its words.
    pub fn takes(&self, value: &Value) -> bool {
        match value {
            Value::Bool(_) => self.flag_type() == FlagType::Boolean,
            Value::Text(text) => {
                self.flag_type() == FlagType::String
                    && (self.values.is_empty() || self.values.contains(&text.as_str()))
            }
        }
    }

    /// Its declared rules, as the evaluator and the answer read rules.
    pub fn declared(&self) -> Vec<Rule> {
        self.rules
            .iter()
            .map(|rule| Rule {
                when: rule
                    .when
                    .iter()
                    .map(|condition| match condition {
                        Where::Edition(edition) => Condition::Edition(*edition),
                        Where::Channel(channel) => Condition::Channel((*channel).into()),
                    })
                    .collect(),
                value: rule.value.into(),
            })
            .collect()
    }
}

/// What every release flag ships with: on where the work is built and tested (a development or
/// a CI build) and on a self-hosted hub, whose owner runs what they install; off on the hosted
/// service's own builds (`main`, `release`) until the work is finished. Staff turn one on for an
/// account, a role or everyone through `flags_set`.
pub const RELEASE_RULES: &[Declared] = &[
    Declared {
        when: &[Where::Channel("dev")],
        value: Fixed::Bool(true),
    },
    Declared {
        when: &[Where::Channel("ci")],
        value: Fixed::Bool(true),
    },
    Declared {
        when: &[Where::Edition(Edition::SelfHosted)],
        value: Fixed::Bool(true),
    },
];

/// A release flag of 2026-12-22, off on the hosted service until `RELEASE_REMOVE_BY`.
pub const fn release(key: &'static str, label: &'static str, off: &'static str) -> Flag {
    Flag {
        key,
        kind: Kind::Release {
            remove_by: RELEASE_REMOVE_BY,
        },
        default: Fixed::Bool(false),
        rules: RELEASE_RULES,
        label,
        off,
        ui: true,
        values: &[],
    }
}

/// Every flag the hub declares, each in its owner's model.
pub fn registry() -> impl Iterator<Item = &'static Flag> {
    [
        crate::notify::model::FLAGS,
        crate::ops::analytics::model::FLAGS,
        crate::tenancy::address::model::FLAGS,
        crate::tenancy::access::model::FLAGS,
        crate::dns::model::FLAGS,
    ]
    .into_iter()
    .flatten()
}

/// The flag `key` names, when the hub declares one.
pub fn find(key: &str) -> Option<&'static Flag> {
    registry().find(|flag| flag.key == key)
}

/// A flag's value: on or off, or a word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Text(String),
}

impl From<Fixed> for Value {
    fn from(fixed: Fixed) -> Self {
        match fixed {
            Fixed::Bool(on) => Value::Bool(on),
            Fixed::Text(text) => Value::Text(text.into()),
        }
    }
}

impl Value {
    /// The type of value this is.
    pub fn flag_type(&self) -> FlagType {
        match self {
            Value::Bool(_) => FlagType::Boolean,
            Value::Text(_) => FlagType::String,
        }
    }

    /// OpenFeature's variant: the value's name (`on`, `off`, the word).
    pub fn variant(&self) -> String {
        match self {
            Value::Bool(true) => "on".into(),
            Value::Bool(false) => "off".into(),
            Value::Text(text) => text.clone(),
        }
    }
}

/// What type of value a flag holds (OpenFeature's flag types this hub uses).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum FlagType {
    Boolean,
    String,
}

/// What kind of flag, as an answer says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum FlagKind {
    /// Hides unfinished work; removed by its date.
    Release,
    /// A switch the service keeps.
    Ops,
}

/// How a request reached the hub (ADR 0011): the hub's own address, or a space's random,
/// username or own-domain address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Host {
    Hub,
    Random,
    Username,
    Custom,
}

/// One condition of a rule, on the caller's context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// The caller's account (`acct_…`).
    Account(String),
    /// The caller's space (`t-…`).
    Tenant(String),
    /// A role the caller holds (`admin`, `support`, a role of the service's own).
    Role(String),
    /// The plan the caller's space is on.
    Plan(String),
    Edition(Edition),
    Host(Host),
    /// The hub's build channel: `release`, `main`, `ci` or `dev`.
    Channel(String),
}

/// A rule: when every condition holds (none: always), this value. The first that matches decides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub when: Vec<Condition>,
    pub value: Value,
}

/// What a flag is evaluated against (OpenFeature's evaluation context): the hub's edition and
/// build, and the caller where there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    /// OpenFeature's targeting key: the caller's analytics id (ADR 0027 point 3), never an
    /// account id or an email. None until the analytics id exists (0027-d).
    pub targeting_key: Option<String>,
    /// The caller's account, for a rule that names one. Read in the hub only: never in an
    /// answer, an emitted record or a log line.
    pub account: Option<String>,
    pub tenant: Option<String>,
    /// The roles the caller holds now.
    pub roles: Vec<String>,
    /// The plan the caller's space is held to, on a hosted hub.
    pub plan: Option<String>,
    pub edition: Edition,
    pub host: Option<Host>,
    /// The build (`main-9e38f47`, `0.2.0`, `dev`) and its channel.
    pub build: String,
    pub channel: String,
    /// The ISO week of the caller's first step (`2026-W52`); none until 0027-d records it.
    pub cohort: Option<String>,
}

impl Context {
    /// The hub's own context, no caller: its edition and its build.
    pub fn hub(edition: Edition, build: &str, channel: &str) -> Self {
        Self {
            targeting_key: None,
            account: None,
            tenant: None,
            roles: Vec::new(),
            plan: None,
            edition,
            host: None,
            build: build.into(),
            channel: channel.into(),
            cohort: None,
        }
    }
}

impl Condition {
    /// Whether it holds for `context`.
    pub fn holds(&self, context: &Context) -> bool {
        match self {
            Condition::Account(account) => context.account.as_deref() == Some(account.as_str()),
            Condition::Tenant(tenant) => context.tenant.as_deref() == Some(tenant.as_str()),
            Condition::Role(role) => context.roles.iter().any(|held| held == role),
            Condition::Plan(plan) => context.plan.as_deref() == Some(plan.as_str()),
            Condition::Edition(edition) => context.edition == *edition,
            Condition::Host(host) => context.host == Some(*host),
            Condition::Channel(channel) => context.channel == *channel,
        }
    }
}

/// Why an evaluation has its value (OpenFeature's resolution reasons).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Reason {
    /// A rule for everyone decided: no dynamic evaluation.
    Static,
    /// No rule matched: the flag's default.
    Default,
    /// A rule matched the caller's context.
    TargetingMatch,
    /// The evaluation could not be made: the default, and `error_code` says why.
    Error,
}

/// What went wrong, beside `Reason::Error` (OpenFeature's error codes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// No flag has this key.
    FlagNotFound,
    /// A rule's value is not the flag's type.
    TypeMismatch,
}

/// One evaluation (OpenFeature's evaluation details): never a failure, the default when it
/// could not be made (OpenFeature 1.4.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Evaluation {
    pub key: String,
    pub value: Value,
    pub variant: String,
    pub reason: Reason,
    pub error_code: Option<ErrorCode>,
}

impl Evaluation {
    /// Whether it is on: a boolean flag that evaluated to true.
    pub fn on(&self) -> bool {
        self.value == Value::Bool(true)
    }
}

/// One flag as staff see it: what it is, its rules, and its value for them now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FlagView {
    pub key: String,
    pub label: String,
    /// The domain that declares it.
    pub owner: String,
    pub kind: FlagKind,
    /// A release flag's last day (`YYYY-MM-DD`).
    pub remove_by: Option<String>,
    #[serde(rename = "type")]
    pub flag_type: FlagType,
    /// The words a string flag may hold; empty: any word (or a boolean flag).
    pub values: Vec<String>,
    pub default: Value,
    /// The rules it ships with, read after `rules`.
    pub declared: Vec<Rule>,
    /// The rules staff set, read first.
    pub rules: Vec<Rule>,
    /// Who last set `rules`, and when (RFC 3339).
    pub changed_by: Option<String>,
    pub changed_at: Option<String>,
    /// Whether the UI is given its value.
    pub ui: bool,
    /// Its value for the person asking, and why.
    pub evaluation: Evaluation,
}

/// `GET /api/v1/flags`: every flag the hub declares, for its staff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FlagsAnswer {
    pub flags: Vec<FlagView>,
    /// Whether this person may change them (`settings:manage`).
    pub can_change: bool,
}

/// `POST /api/v1/flags/set`: one flag's rules, all of them, in order; none: back to what it ships
/// with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct FlagSet {
    pub key: String,
    pub rules: Vec<Rule>,
}

/// After a change: the flag as it is now, and what the chain recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FlagChanged {
    pub flag: FlagView,
    pub recorded: String,
}
