//! An API key's shapes: what a person asks for (`NewKey`), what they see of a key (`ApiKey`),
//! and what a key was limited to on each request (`KeyLimits`), with the one check every tool
//! call and every connection call passes.

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde_json::Value;

use super::scope::{ALWAYS, Scope, also_needs, scope_for};

pub(super) const MAX_NAME: usize = 60;
pub(super) const MAX_NAMED: usize = 100;
/// How long a key may be made for, in hours.
pub const DURATIONS: [(u64, &str); 6] = [
    (1, "1 hour"),
    (24, "1 day"),
    (168, "7 days"),
    (720, "30 days"),
    (2160, "90 days"),
    (8760, "1 year"),
];

/// What a key was limited to, carried on its request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyLimits {
    pub id: String,
    pub scopes: Vec<Scope>,
    /// Empty: every project the account can reach.
    pub projects: Vec<String>,
    /// Empty: every machine the account can reach.
    pub machines: Vec<String>,
    /// The account's connections the key may call through the hub over HTTP
    /// (`POST /api/v1/connections/call`, connections gateway X3). Unlike projects and machines,
    /// empty means none: a key reaches a connection only if it names it.
    pub connections: Vec<String>,
}

impl KeyLimits {
    /// Why this key may not make this call, or nothing when it may.
    pub fn check(
        &self,
        tool: &str,
        arguments: Option<&serde_json::Map<String, Value>>,
    ) -> Option<String> {
        if ALWAYS.contains(&tool) {
            return None;
        }
        let Some(scope) = scope_for(tool) else {
            return Some(format!("an API key cannot call {tool}"));
        };
        if !self.scopes.contains(&scope) {
            return Some(format!("this API key does not have {}", scope.as_str()));
        }
        if let Some(also) = also_needs(tool, arguments)
            && !self.scopes.contains(&also)
        {
            return Some(format!(
                "this API key does not have {}, which {tool} needs for what this call asks",
                also.as_str()
            ));
        }
        let named = |key: &str| arguments.and_then(|a| a.get(key)).and_then(Value::as_str);
        if !self.projects.is_empty()
            && let Some(project) = named("project")
            && !self.projects.iter().any(|allowed| allowed == project)
        {
            return Some(format!(
                "this API key is not allowed on project {project:?}"
            ));
        }
        if !self.machines.is_empty() {
            for key in ["machine", "broker"] {
                if let Some(machine) = named(key)
                    && !self.machines.iter().any(|allowed| allowed == machine)
                {
                    return Some(format!(
                        "this API key is not allowed on machine {machine:?}"
                    ));
                }
            }
        }
        None
    }

    /// Why this key may not call the connection `name` over HTTP, or nothing when it may: only
    /// a connection the key names, never one it does not, and none when it names none.
    pub fn connection(&self, name: &str) -> Option<String> {
        if self.connections.iter().any(|allowed| allowed == name) {
            return None;
        }
        Some(if self.connections.is_empty() {
            "this API key may call no connection: make a key that names the connections your app calls".to_string()
        } else {
            format!("this API key may not call the connection {name:?}")
        })
    }
}

/// A key as its owner sees it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ApiKey {
    pub id: String,
    pub name: String,
    /// The key's last four characters.
    pub hint: String,
    pub scopes: Vec<Scope>,
    pub projects: Vec<String>,
    pub machines: Vec<String>,
    /// The connections it may call over HTTP; empty, none.
    pub connections: Vec<String>,
    /// Immutable credential binding, preserved when the key is replaced.
    pub agent_id: Option<String>,
    /// Unix seconds.
    pub created_at: u64,
    pub expires_at: u64,
    pub last_used_at: Option<u64>,
    pub revoked_at: Option<u64>,
}

impl ApiKey {
    pub fn live(&self, now: u64) -> bool {
        self.revoked_at.is_none() && now < self.expires_at
    }
}

/// What a person asks for.
#[derive(Debug, Clone, Default)]
pub struct NewKey {
    pub name: String,
    pub scopes: Vec<Scope>,
    pub projects: Vec<String>,
    pub machines: Vec<String>,
    /// The connections the key may call over HTTP; a key may name only these and no scope.
    pub connections: Vec<String>,
    pub agent_id: Option<String>,
    pub hours: u64,
}

pub(super) fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid", message)
}

impl NewKey {
    pub(super) fn check(&self) -> BridgeResult<()> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control)
        {
            return Err(invalid(format!(
                "a key's name is 1 to {MAX_NAME} characters"
            )));
        }
        if self.scopes.is_empty() && self.connections.is_empty() {
            return Err(invalid(
                "choose at least one thing this key may do, or a connection it may call",
            ));
        }
        if !DURATIONS.iter().any(|(hours, _)| *hours == self.hours) {
            return Err(invalid("that is not one of the durations"));
        }
        if self.projects.len() > MAX_NAMED
            || self.machines.len() > MAX_NAMED
            || self.connections.len() > MAX_NAMED
        {
            return Err(invalid(format!(
                "name at most {MAX_NAMED} projects, machines or connections"
            )));
        }
        for name in self.projects.iter().chain(&self.machines) {
            if name.is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
                return Err(invalid(format!("{name:?} is not a name")));
            }
        }
        for name in &self.connections {
            if !crate::agenticff::valid_name(name) {
                return Err(invalid(format!("{name:?} is not a connection's name")));
            }
        }
        Ok(())
    }
}
