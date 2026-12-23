//! How an AI may call an endpoint (`.ai/agenticff/plans/agenticff-factory-flow.md` §3.1). Every
//! endpoint says it, so "an AI can do what the person can do on screen" is checked endpoint by
//! endpoint instead of promised.

/// How an AI may call one endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ai {
    /// The endpoint is also an MCP tool: the person's button and the AI's tool are the same
    /// call, with the same scope, audit line and refusals.
    Tool(AiFacet),
    /// Only a person may call it. The text says why: sign-in, passkeys, consent, account
    /// security or a secret field.
    PersonOnly(&'static str),
    /// An AI may call it, but no tool does yet. The text starts with the plan row that adds
    /// one, as `<plan>.md <row>: ` (`agenticff-factory-flow.md F3: ...`), the plan being a
    /// live plan in a category's `plans/` (`.ai/<category>/plans/`), then says what stands in the
    /// way.
    Later(&'static str),
}

impl Ai {
    /// `tool`, `person_only` or `later`: the `kind` in the UI's generated client.
    pub const fn kind(self) -> &'static str {
        match self {
            Self::Tool(_) => "tool",
            Self::PersonOnly(_) => "person_only",
            Self::Later(_) => "later",
        }
    }

    /// The facet, when the endpoint is also a tool.
    pub const fn tool(self) -> Option<AiFacet> {
        match self {
            Self::Tool(facet) => Some(facet),
            Self::PersonOnly(_) | Self::Later(_) => None,
        }
    }
}

/// What makes an endpoint an MCP tool as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiFacet {
    /// The MCP tool's name, as the hub serves it.
    pub tool: &'static str,
    /// The API-key scope the tool needs, as the hub's scope map names it (`machines.manage`);
    /// `None` when no API key may call it, so only a person's own signed-in AI client does.
    pub scope: Option<&'static str>,
    pub effect: Effect,
    /// Where it lives on screen, as `<domain>.<screen>.<control>`: the control the person's
    /// app shows while an AI fills it.
    pub anchor: &'static str,
}

/// What a call does to the person's things.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// It changes nothing.
    Read,
    /// It changes something that can be changed back.
    Write,
    /// It cannot be undone, so the person is to be asked before an AI's call of it runs
    /// (`agenticff-factory-flow.md` §3.4).
    Irreversible,
}

impl Effect {
    /// `read`, `write` or `irreversible`: the name in the UI's generated client.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Irreversible => "irreversible",
        }
    }
}
