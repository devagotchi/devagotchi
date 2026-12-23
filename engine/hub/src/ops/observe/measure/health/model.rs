//! Health's terms: the service's objectives as `.ai/ops/patterns/measurement.md` sets them (what each
//! counts, what good is, the share to be good over 28 days), and what a range's rows come to. No
//! IO here.

use std::collections::BTreeMap;

use super::super::model::{
    DatabaseHealth, HealthPoint, OutsideHealth, ProcessHealth, RouteHealth, ToolHealth, Traffic,
};
use crate::ops::observe::model as names;

/// The sign-in routes and the OAuth token endpoint, by their templates.
pub const SIGN_IN: &[&str] = &[
    "/auth/login",
    "/auth/callback",
    "/auth/email",
    "/auth/email/verify",
    "/auth/provider/{name}",
    "/auth/provider/{name}/callback",
    "/passkey/sign-in",
    "/passkey/sign-in/options",
    "/token",
    "/oauth/token",
    "/oauth/v2/token",
];
/// The MCP endpoint.
pub const MCP: &str = "/mcp";
/// What is not a person's page or API read: the probes' answer.
pub const NOT_READS: &[&str] = &["/healthz"];

/// What an objective counts, and what good is for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Select {
    /// MCP tool calls the hub answers itself, good under `under` seconds.
    HubTools { under: f64 },
    /// Page and API reads (`GET` on a route that is no MCP, sign-in or probe), good under `under`.
    Reads { under: f64 },
    /// Sign-in and the token endpoint: good under `under`, or answered (not 5xx) when none.
    SignIn { under: Option<f64> },
    /// `/mcp` and sign-in answered (not 5xx).
    Available,
}

impl Select {
    /// Whether a row of `metric` with `attributes` counts for it, and if so what good is: a time
    /// in seconds, or none for "answered".
    pub fn counts(
        &self,
        metric: &str,
        attributes: &BTreeMap<String, String>,
    ) -> Option<Option<f64>> {
        let route = attributes.get("http.route").map(String::as_str);
        let sign_in = route.is_some_and(|route| SIGN_IN.contains(&route));
        match *self {
            Select::HubTools { under } => (metric == names::MCP_TOOL
                && attributes.get("via").map(String::as_str) != Some("machine"))
            .then_some(Some(under)),
            Select::Reads { under } => (metric == names::HTTP_SERVER
                && attributes.get("http.request.method").map(String::as_str) == Some("GET")
                && route.is_some_and(|route| {
                    route != MCP && !SIGN_IN.contains(&route) && !NOT_READS.contains(&route)
                }))
            .then_some(Some(under)),
            Select::SignIn { under } => (metric == names::HTTP_SERVER && sign_in).then_some(under),
            Select::Available => {
                (metric == names::HTTP_SERVER && (sign_in || route == Some(MCP))).then_some(None)
            }
        }
    }
}

/// One objective as the pattern sets it.
#[derive(Debug, Clone, Copy)]
pub struct ObjectiveOf {
    pub id: &'static str,
    pub name: &'static str,
    pub good_is: &'static str,
    pub target: f64,
    pub days: u32,
    /// What it counts; none when it is not measured yet.
    pub select: Option<Select>,
    pub note: &'static str,
}

/// The objectives of the hosted service (measurement.md, "Service level objectives").
pub const OBJECTIVES: &[ObjectiveOf] = &[
    ObjectiveOf {
        id: "hub_tools",
        name: "AI tool calls the hub answers itself",
        good_is: "answered within 300 ms",
        target: 0.99,
        days: 28,
        select: Some(Select::HubTools { under: 0.3 }),
        note: "Every MCP tool call that does not go to a machine.",
    },
    ObjectiveOf {
        id: "machine_tools",
        name: "AI tool calls through a machine",
        good_is: "within the machine's budget plus 150 ms",
        target: 0.99,
        days: 28,
        select: None,
        note: "Not measured yet: the machine's own time is not yet split from the hub's (platform-foundations T2).",
    },
    ObjectiveOf {
        id: "reads",
        name: "Pages and API reads",
        good_is: "answered within 500 ms",
        target: 0.99,
        days: 28,
        select: Some(Select::Reads { under: 0.5 }),
        note: "Every GET but the MCP endpoint, sign-in and the health probe.",
    },
    ObjectiveOf {
        id: "sign_in_answered",
        name: "Sign-in and the token endpoint",
        good_is: "answered without a server error",
        target: 0.999,
        days: 28,
        select: Some(Select::SignIn { under: None }),
        note: "The sign-in pages, passkeys, provider callbacks and the OAuth token endpoint.",
    },
    ObjectiveOf {
        id: "sign_in_fast",
        name: "Sign-in and the token endpoint",
        good_is: "answered within 1 s",
        target: 0.99,
        days: 28,
        select: Some(Select::SignIn { under: Some(1.0) }),
        note: "The same requests, by how long they took.",
    },
    ObjectiveOf {
        id: "available",
        name: "The MCP endpoint and sign-in",
        good_is: "available (no server error)",
        target: 0.999,
        days: 28,
        select: Some(Select::Available),
        note: "Every request to /mcp and the sign-in routes.",
    },
];

/// What a range's rows come to (everything Health shows but its objectives).
#[derive(Debug, Clone, Default)]
pub struct Measures {
    pub since: Option<String>,
    pub requests: Traffic,
    pub timeline: Vec<HealthPoint>,
    pub routes: Vec<RouteHealth>,
    pub tools: Vec<ToolHealth>,
    pub database: DatabaseHealth,
    pub outside: Vec<OutsideHealth>,
    pub process: ProcessHealth,
}
