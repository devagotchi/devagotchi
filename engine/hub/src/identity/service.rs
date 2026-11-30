//! Identity's decisions about what a connected AI app may do (`connect-scopes-and-guest-merge.md`
//! §A): the scopes a client asks for, the person's switches narrowing them, the claim a token
//! family keeps, and whether a call fits it. The data they read is in [`super::model`].
//!
//! - A client that asks for `mcp`, or for no tool scope at all, asks for all five.
//! - A scope the hub does not know is refused (`invalid_scope`, RFC 6749 §4.1.2.1).
//! - The switches only narrow: a scope the client did not ask for is never granted.
//! - A stored claim of `mcp` (every token issued before the five) holds all five.
//! - A credential the switches do not narrow (an API key, a dev token, a Nomen sign-in)
//!   holds all five: its own limits are checked elsewhere (`accounts::api_keys`).

use serde::Serialize;

use super::model::{ALL_TOOLS, APPS_PATH, Needs, OFFLINE_ACCESS, SCOPE_MISSING, Scope, needs};
use crate::identity::{Subject, auth::AuthError};

/// What one token may do: its scopes, and whether it may refresh. Every request the bearer
/// check lets in carries one (`identity::bearer`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scopes {
    held: Vec<Scope>,
    offline: bool,
}

/// A scope in a request that this hub does not know: the word, as asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownScope(pub String);

impl UnknownScope {
    pub fn description(&self) -> String {
        format!(
            "this hub does not know the scope {:?}; it knows {}, and mcp for all of them",
            self.0,
            super::model::supported().join(", ")
        )
    }
}

/// `scope_missing`: a call its token's scopes do not allow, and where the person turns it on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScopeMissing {
    pub code: &'static str,
    pub message: String,
    pub next: String,
}

impl Scopes {
    /// Every scope, refresh included: a credential the switches do not narrow.
    pub fn all() -> Self {
        Self {
            held: Scope::ALL.to_vec(),
            offline: true,
        }
    }

    /// No scope: what a request that reached a tool without the bearer check holds.
    pub fn none() -> Self {
        Self {
            held: Vec::new(),
            offline: false,
        }
    }

    /// What a client asked for (`scope`, space-separated). `mcp`, or no tool scope at all,
    /// asks for all five; an unknown word refuses the whole request.
    pub fn asked(scope: Option<&str>) -> Result<Self, UnknownScope> {
        let mut held = Vec::new();
        let mut offline = false;
        let mut everything = false;
        for word in scope.unwrap_or("").split_whitespace() {
            match (word, Scope::parse(word)) {
                (_, Some(scope)) => held.push(scope),
                (OFFLINE_ACCESS, None) => offline = true,
                (ALL_TOOLS, None) => everything = true,
                (other, None) => return Err(UnknownScope(other.to_string())),
            }
        }
        if everything || held.is_empty() {
            held = Scope::ALL.to_vec();
        }
        Ok(Self::of(held, offline))
    }

    /// What a stored claim holds: written by this hub, so a word it does not know (none
    /// today) grants nothing rather than refusing the token. `mcp` holds all five.
    pub fn held(claim: &str) -> Self {
        let mut held = Vec::new();
        let mut offline = false;
        for word in claim.split_whitespace() {
            match word {
                OFFLINE_ACCESS => offline = true,
                ALL_TOOLS => held.extend(Scope::ALL),
                other => held.extend(Scope::parse(other)),
            }
        }
        Self::of(held, offline)
    }

    /// Sorted in [`Scope::ALL`]'s order, each once.
    fn of(mut held: Vec<Scope>, offline: bool) -> Self {
        held.sort();
        held.dedup();
        Self { held, offline }
    }

    /// These scopes, narrowed to the switches the person left on: never one more.
    pub fn narrowed(&self, on: &[Scope]) -> Self {
        Self {
            held: self
                .held
                .iter()
                .copied()
                .filter(|scope| on.contains(scope))
                .collect(),
            offline: self.offline,
        }
    }

    /// The claim a token family keeps and the token endpoint answers with (RFC 6749 §3.3):
    /// each scope by name, then `offline_access` when it was asked for.
    pub fn claim(&self) -> String {
        self.held
            .iter()
            .map(|scope| scope.as_str())
            .chain(self.offline.then_some(OFFLINE_ACCESS))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The scopes held, in [`Scope::ALL`]'s order.
    pub fn list(&self) -> Vec<Scope> {
        self.held.clone()
    }

    /// The scopes not held, in [`Scope::ALL`]'s order.
    pub fn missing(&self) -> Vec<Scope> {
        Scope::ALL
            .into_iter()
            .filter(|scope| !self.held.contains(scope))
            .collect()
    }

    pub fn has(&self, scope: Scope) -> bool {
        self.held.contains(&scope)
    }

    /// Whether every scope is held: nothing is hidden from it.
    pub fn is_all(&self) -> bool {
        self.missing().is_empty()
    }

    /// Whether a call of `tool` fits: a tool with no row fits no token.
    pub fn allows(&self, tool: &str) -> bool {
        match needs(tool) {
            Some(Needs::Always) => true,
            Some(Needs::Switch(scope)) => self.has(scope),
            None => false,
        }
    }

    /// The refusal for a call of `tool` these scopes do not allow, pointing at the account
    /// page of the hub at `public_url`; `None` when it fits.
    pub fn refusal(&self, tool: &str, public_url: &str) -> Option<ScopeMissing> {
        if self.allows(tool) {
            return None;
        }
        let what = match needs(tool) {
            Some(Needs::Switch(scope)) => scope.words().refused.to_string(),
            Some(Needs::Always) | None => format!("use {tool}"),
        };
        Some(ScopeMissing {
            code: SCOPE_MISSING,
            message: format!("This app was not allowed to {what}."),
            next: format!("{}{APPS_PATH}", public_url.trim_end_matches('/')),
        })
    }
}

/// A caller whose credential the switches do not narrow.
pub(crate) fn unscoped(subject: Subject) -> (Subject, Scopes) {
    (subject, Scopes::all())
}

/// A bearer token on a hub with its own accounts: one of its own `dgh_` tokens, checked
/// against its store with the scopes its family holds, or any other token through Nomen when
/// the hub has it (`auth::Verifier::Hub`).
pub(crate) async fn hub_bearer(
    accounts: &std::sync::Arc<crate::identity::accounts::Accounts>,
    nomen: Option<&crate::identity::auth::Verifier>,
    bearer: &str,
) -> Result<(Subject, Scopes), AuthError> {
    if !bearer.starts_with("dgh_") {
        return match nomen {
            Some(nomen) => Box::pin(nomen.verify(bearer)).await.map(unscoped),
            None => Err(AuthError::Invalid("not a token this hub issued")),
        };
    }
    match accounts.verify_access(bearer).await {
        Ok(Some(grant)) => {
            let scopes = Scopes::held(&grant.scope);
            Ok((grant.subject(accounts), scopes))
        }
        Ok(None) => Err(AuthError::Invalid("unknown, expired or revoked hub token")),
        Err(error) => Err(AuthError::Unavailable(format!(
            "account store: {}",
            error.message
        ))),
    }
}
