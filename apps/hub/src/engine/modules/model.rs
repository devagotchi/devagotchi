//! What a module is (ADR 0046): one capability of the hub, declared whole in its own front door.
//! The hub reads the declaration; it never names what is inside a module.

use std::future::Future;
use std::pin::Pin;

use axum::Router;
use devagotchi_contracts::{BridgeResult, Endpoint};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::agenticff::input::service::Action;
use crate::commercial::extensions::HubHandle;
use crate::engine::database::model::Sealed;
use crate::identity::accounts::Accounts;
use crate::ops::flags::model::Flag;

/// Where staff see the hub's modules and turn them off and on: Cloud Admin › Service › Modules.
pub const MODULES_PATH: &str = "/cloud/service/modules";

/// An answer a module gives later: a function in a declaration returns one.
pub type Later<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The endpoints of one generated client file, by its name (`devtool/api-codegen`).
pub type Api = (&'static str, &'static [Endpoint]);

/// How a module says it is, asked through the handle an edition's routes get too.
pub type Check = for<'a> fn(&'a HubHandle) -> Later<'a, Health>;
/// The secrets a module keeps sealed for the service itself, named and never opened.
pub(crate) type Vault = for<'a> fn(&'a Accounts) -> Later<'a, BridgeResult<Vec<Sealed>>>;

/// Who a screen is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    /// The people who run the service.
    Ops,
    /// A customer, in their own hub.
    Customer,
}

/// A page a module is seen or set on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub audience: Audience,
    pub title: &'static str,
    pub path: &'static str,
}

/// One module. Its front door (`mod.rs`) declares it as `pub const MODULE`, built with the
/// methods below; `super::service::CORE` lists the hub's own, and an edition adds its own with
/// `Extensions::with_module`.
#[derive(Clone, Copy)]
pub struct Module {
    /// Its name in keys and paths: lowercase, `connections`.
    pub key: &'static str,
    pub title: &'static str,
    /// What it does, in plain words, for the people who run the hub.
    pub holds: &'static str,
    pub api: &'static [Api],
    /// The MCP tools it serves, by name.
    pub tools: &'static [&'static str],
    /// The tables only it reads and writes.
    pub tables: &'static [&'static str],
    pub screens: &'static [Screen],
    /// The ops flag that turns it off and on; `None` for one that is always on.
    pub(crate) switch: Option<&'static Flag>,
    pub(crate) routes: Option<fn() -> Router<AppState>>,
    pub(crate) asks: &'static [Action],
    pub(crate) vault: Option<Vault>,
    pub check: Option<Check>,
}

impl std::fmt::Debug for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Module")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

impl Module {
    pub const fn new(key: &'static str, title: &'static str, holds: &'static str) -> Self {
        Self {
            key,
            title,
            holds,
            api: &[],
            tools: &[],
            tables: &[],
            screens: &[],
            switch: None,
            routes: None,
            asks: &[],
            vault: None,
            check: None,
        }
    }

    pub const fn tools(mut self, tools: &'static [&'static str]) -> Self {
        self.tools = tools;
        self
    }

    pub const fn tables(mut self, tables: &'static [&'static str]) -> Self {
        self.tables = tables;
        self
    }

    pub const fn screens(mut self, screens: &'static [Screen]) -> Self {
        self.screens = screens;
        self
    }

    /// Its typed endpoints, and the router that serves every one of them.
    pub(crate) const fn api(
        mut self,
        api: &'static [Api],
        routes: fn() -> Router<AppState>,
    ) -> Self {
        self.api = api;
        self.routes = Some(routes);
        self
    }

    /// The ops flag that turns it off and on.
    pub(crate) const fn switch(mut self, flag: &'static Flag) -> Self {
        self.switch = Some(flag);
        self
    }

    /// The actions it asks a person to finish on the hub's own page (`agenticff::input`).
    pub(crate) const fn asks(mut self, asks: &'static [Action]) -> Self {
        self.asks = asks;
        self
    }

    pub(crate) const fn vault(mut self, vault: Vault) -> Self {
        self.vault = Some(vault);
        self
    }

    pub const fn check(mut self, check: Check) -> Self {
        self.check = Some(check);
        self
    }
}

/// How a module is, as it says itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// It answered.
    Working,
    /// It did not answer: `note` says why.
    Failing,
    /// This hub has nothing for it to run on: `note` says what is missing.
    NotSetUp,
    /// It has no check of its own.
    NotChecked,
}

/// A module's condition, with what to know about it (empty when it works).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Health {
    pub condition: Condition,
    pub note: String,
}

impl Health {
    pub fn working() -> Self {
        Self::of(Condition::Working, "")
    }

    pub fn of(condition: Condition, note: impl Into<String>) -> Self {
        Self {
            condition,
            note: note.into(),
        }
    }
}

/// A module's page, as its card links it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ScreenView {
    pub audience: Audience,
    pub title: String,
    pub path: String,
}

/// A module as the people who run the hub read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ModuleView {
    pub key: String,
    pub title: String,
    pub holds: String,
    /// Added by this hub's edition rather than the hub itself.
    pub edition: bool,
    /// Whether it is on for the hub as a whole. A rule for one account or plan is on its flag.
    pub on: bool,
    /// The flag that turns it off and on (`flags_set`); `null`: it is always on.
    pub switch: Option<String>,
    /// How many rules staff set on that flag. More than one, or one with a condition, is changed
    /// on Settings › Flags, so a switch here never drops it.
    pub custom_rules: bool,
    pub health: Health,
    pub screens: Vec<ScreenView>,
    /// Its endpoints, by name.
    pub endpoints: Vec<String>,
    pub tools: Vec<String>,
    pub tables: Vec<String>,
}

/// `modules_list`'s answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ModulesAnswer {
    pub modules: Vec<ModuleView>,
    /// Whether the reader may turn one off and on (`settings:manage`).
    pub can_change: bool,
}
