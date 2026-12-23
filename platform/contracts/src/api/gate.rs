//! The gates' refusals (ADR 0027 point 1), declared once in the one refusal shape (ADR 0024 point
//! 5: `{code, message, next}`, with its HTTP status). An endpoint behind a flag or an entitlement
//! (`Endpoint::flag`, `Endpoint::entitlement`) answers with these and lists them in its
//! `refusals`. They come after the permission's own answer: a caller who may not call the endpoint
//! is refused by its permission and learns nothing about what is on or what a plan includes.

/// The gates an endpoint passes after its permission (ADR 0027 point 1): a feature flag that is
/// on for the caller, and an entitlement the caller's plan or edition includes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    /// The flag's key (`<domain>.<name>`).
    pub flag: Option<&'static str>,
    /// The entitlement's key.
    pub entitlement: Option<&'static str>,
}

impl Gate {
    /// Behind the flag `key`.
    pub const fn flag(key: &'static str) -> Self {
        Self {
            flag: Some(key),
            entitlement: None,
        }
    }

    /// Needing the entitlement `key`.
    pub const fn entitlement(key: &'static str) -> Self {
        Self {
            flag: None,
            entitlement: Some(key),
        }
    }
}

/// Why a gate said no.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateRefusal {
    /// A release flag is off: the work is not finished for this hub yet. As an unknown path is
    /// answered, so nothing unfinished is seen to exist.
    NotAvailable,
    /// An ops flag is off: a switch the service keeps has turned it off for now.
    TurnedOff,
    /// The caller's plan or edition does not include it.
    NotInPlan,
    /// The plan includes it, and all it gives is used.
    PlanLimit,
}

impl GateRefusal {
    pub const ALL: [GateRefusal; 4] = [
        GateRefusal::NotAvailable,
        GateRefusal::TurnedOff,
        GateRefusal::NotInPlan,
        GateRefusal::PlanLimit,
    ];

    /// Its stable code (`BridgeError::code`, the UI's `ApiError.code`).
    pub const fn code(self) -> &'static str {
        match self {
            GateRefusal::NotAvailable => "not_available",
            GateRefusal::TurnedOff => "turned_off",
            GateRefusal::NotInPlan => "not_in_plan",
            GateRefusal::PlanLimit => "plan_limit",
        }
    }

    /// The HTTP status it is answered with.
    pub const fn status(self) -> u16 {
        match self {
            GateRefusal::NotAvailable => 404,
            GateRefusal::TurnedOff => 503,
            GateRefusal::NotInPlan | GateRefusal::PlanLimit => 403,
        }
    }

    /// What it means, in a line: what the UI's generated codes say beside each.
    pub const fn meaning(self) -> &'static str {
        match self {
            GateRefusal::NotAvailable => "A release flag is off: not finished for this hub yet.",
            GateRefusal::TurnedOff => "An ops flag is off: turned off for now.",
            GateRefusal::NotInPlan => "The plan or edition does not include it.",
            GateRefusal::PlanLimit => "The plan includes it, and all it gives is used.",
        }
    }

    /// What to do next when the gate itself gives no page: the plans' address, when there is
    /// one, is the gate's caller's to give instead (`not_in_plan`, `plan_limit`).
    pub const fn next(self) -> &'static str {
        match self {
            GateRefusal::NotAvailable => "Nothing to do: it comes to this hub once it is finished.",
            GateRefusal::TurnedOff => {
                "The service's staff have turned it off for now and turn it back on in Cloud Admin › Settings."
            }
            GateRefusal::NotInPlan => "See the plans: a plan that includes it opens it.",
            GateRefusal::PlanLimit => "See the plans: a plan that gives more opens more.",
        }
    }

    /// The refusal for `code`, when `code` is a gate's.
    pub fn of(code: &str) -> Option<GateRefusal> {
        GateRefusal::ALL
            .into_iter()
            .find(|refusal| refusal.code() == code)
    }
}
