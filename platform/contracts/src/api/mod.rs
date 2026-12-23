//! What one HTTP endpoint of the hub is, as data. Each domain's `http.rs` lists its own in
//! `ENDPOINTS`, beside the handlers that serve them; `devtool/api-codegen` writes the UI's
//! typed client from those lists and the domain's model types, so the UI can call only what
//! the hub serves, with exactly the shapes it answers. Plain data: declaring an endpoint
//! needs no code generator.
//!
//! Every endpoint also says how an AI may call it ([`Ai`], in `ai.rs`), and an endpoint that
//! is also an MCP tool classes each field of its input ([`FieldClass`], in `fields.rs`).
//! An action an AI calls without what only the person can give answers [`NeedsInput`], and
//! the AI sees a secret the person set only as [`SecretSet`] (`needs.rs`):
//! `.ai/areas/hub-agenticff/agenticff-factory-flow.md` §3.
//!
//! An endpoint behind a feature flag or an entitlement says so ([`Endpoint::gate`], read as
//! [`Endpoint::flag`] and [`Endpoint::entitlement`]; ADR 0027 point 1), and answers that gate's
//! refusal ([`GateRefusal`], in `gate.rs`) after its permission's.

mod ai;
mod fields;
mod gate;
mod needs;

pub use ai::{Ai, AiFacet, Effect};
pub use fields::{FIELD_CLASS_KEY, FieldClass, FieldClassError, field_classes};
pub use gate::{Gate, GateRefusal};
pub use needs::{NEEDS_INPUT, Need, NeedClass, NeedsInput, SecretSet};

/// An HTTP method an endpoint answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl HttpMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// One endpoint: what the UI's generated client calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Endpoint {
    /// `<domain>_<verb>` in snake_case, unique across the hub: the UI's function name (in
    /// camelCase), and the name in its audit line unless it is also a tool ([`Self::audit_name`]).
    pub name: &'static str,
    pub method: HttpMethod,
    /// Under `/api/v1/`. A `{name}` segment is filled from the input's field of that name.
    pub path: &'static str,
    /// The request's type, by its name in the domain's model; `None` when it takes none.
    pub input: Option<&'static str>,
    /// The answer's type, by its name in the domain's model.
    pub output: &'static str,
    /// The refusal codes it answers with (`BridgeError::code`), each with a `next`.
    pub refusals: &'static [&'static str],
    /// How an AI may call it: as the MCP tool it also is, only a person, or not yet.
    pub ai: Ai,
    /// The gates after its permission: the feature flag it is behind and the entitlement it
    /// needs ([`Gate`]). `None`: neither, as most endpoints are.
    pub gate: Option<Gate>,
}

impl Endpoint {
    /// The feature flag it is behind (`<domain>.<name>`, declared by the domain that owns it):
    /// off for the caller, it answers `not_available` (a release flag) or `turned_off` (an ops
    /// flag), after its permission's answer.
    pub const fn flag(&self) -> Option<&'static str> {
        match self.gate {
            Some(gate) => gate.flag,
            None => None,
        }
    }

    /// What a plan or edition must include for it (an entitlement's key): not included, it
    /// answers `not_in_plan`; all used, `plan_limit`.
    pub const fn entitlement(&self) -> Option<&'static str> {
        match self.gate {
            Some(gate) => gate.entitlement,
            None => None,
        }
    }

    /// The name its audit line carries: its tool's when it is also an MCP tool, so the
    /// person's button and the AI's tool write the same line; its own name otherwise.
    pub const fn audit_name(&self) -> &'static str {
        match self.ai {
            Ai::Tool(facet) => facet.tool,
            Ai::PersonOnly(_) | Ai::Later(_) => self.name,
        }
    }
}

#[cfg(test)]
mod tests;
