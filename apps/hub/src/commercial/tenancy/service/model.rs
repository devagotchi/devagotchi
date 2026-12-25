//! What the Overview's setup checklist and health strip read.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A sign-in provider this hub offers: its name (`/auth/provider/<name>`) and its button's words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SignInOffered {
    pub name: String,
    pub label: String,
}

/// `GET /api/v1/tenancy/service`: the service's setup and health, as its staff see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ServiceAnswer {
    /// The build that is live (`main-<sha>` or a release) and its channel.
    pub build: String,
    pub channel: String,
    /// The address customers reach the service at.
    pub public_url: String,
    /// The sign-in providers offered on the sign-in page (Google, GitHub, OpenID Connect).
    pub sign_in: Vec<SignInOffered>,
    /// Where Google sends a person back after sign-in: what Google's console asks for.
    pub google_callback: String,
    /// Where GitHub sends a person back after sign-in: what a GitHub OAuth app asks for.
    pub github_callback: String,
    /// The public site: the landing page, docs and legal pages search engines read.
    pub site_url: String,
    /// The site's sitemap, to give a search engine's console.
    pub sitemap: String,
    /// Whether the product has hosts of its own (site, app, sign-in, MCP, API: `hosts`).
    pub hosts: bool,
    /// Whether the hub can send email (password resets, "you're in").
    pub mail: bool,
    /// `open` or `early_access`, and whether an operator chose it (rather than the site file).
    pub sign_up: String,
    pub sign_up_chosen: bool,
    /// How many plans customers choose from, and whether an operator saved them.
    pub plans: u32,
    pub plans_saved: bool,
    /// Operators (config and roles) and staff.
    pub operators: u32,
    pub staff: u32,
    /// Whether the database holds every query to one customer's rows.
    pub tenant_isolation: bool,
    /// Whether the person asking may change things (an operator).
    pub can_change: bool,
    /// Whether this edition takes payments (its billing, `Extensions::with_billing`): Revenue
    /// has its payments page and the setup a payments step.
    pub billing: bool,
    /// The setup guide's steps, from the claim to customers starting for free, each as the
    /// engine reads it now, and how far it has come (ADR 0027 point 2: readiness is the
    /// engine's, the page only shows it).
    pub setup: SetupAnswer,
}

/// The setup guide (Cloud Admin › Overview › Setup), as the engine reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SetupAnswer {
    /// Each step, in order; payments only where the edition has billing.
    pub steps: Vec<SetupStep>,
    /// How many of the steps that count are ready, of how many: not the optional ones, nor those
    /// the hub cannot check.
    pub done: u32,
    pub of: u32,
}

/// One step of the setup guide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SetupStep {
    pub id: SetupStepId,
    pub state: SetupState,
    /// Worth doing, not needed to open the doors (staff beside the owner).
    pub optional: bool,
}

/// Which step: the page that shows it says what each is and where its button goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum SetupStepId {
    /// The hub is claimed: someone owns it.
    Ownership,
    /// The service has hosts of its own, and each is right at its DNS provider.
    Domain,
    /// The hub can send email.
    Mail,
    /// Sign in with Google is offered.
    Google,
    /// Sign in with GitHub is offered.
    Github,
    /// Search engines read the site: the hub cannot check it.
    Search,
    /// Staff chose who may sign up (the flag's rule set, not left as it ships).
    SignUp,
    /// An operator saved the plans.
    Plans,
    /// Payments are taken: the edition's billing, which the hub cannot check from here.
    Payments,
    /// Someone helps run the service beside its owner.
    Staff,
}

/// Where a step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum SetupState {
    Ready,
    ToDo,
    /// Not something the hub can check.
    Unchecked,
}

/// What the setup guide reads, gathered by its handler where each fact lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetupFacts {
    /// The product has hosts of its own, and every one is right at the DNS provider in use.
    pub hosts: bool,
    pub records_right: bool,
    pub mail: bool,
    pub google: bool,
    pub github: bool,
    pub sign_up_chosen: bool,
    pub plans_saved: bool,
    pub billing: bool,
    pub staff: u32,
}

impl SetupAnswer {
    /// The guide's steps for `facts`, in order, counted.
    pub fn read(facts: SetupFacts) -> Self {
        let state = |ready: bool| {
            if ready {
                SetupState::Ready
            } else {
                SetupState::ToDo
            }
        };
        let step = |id, state| SetupStep {
            id,
            state,
            optional: false,
        };
        let mut steps = vec![
            // Whoever reads this runs the claimed hub.
            step(SetupStepId::Ownership, SetupState::Ready),
            step(
                SetupStepId::Domain,
                state(facts.hosts && facts.records_right),
            ),
            step(SetupStepId::Mail, state(facts.mail)),
            step(SetupStepId::Google, state(facts.google)),
            step(SetupStepId::Github, state(facts.github)),
            step(SetupStepId::Search, SetupState::Unchecked),
            step(SetupStepId::SignUp, state(facts.sign_up_chosen)),
            step(SetupStepId::Plans, state(facts.plans_saved)),
        ];
        if facts.billing {
            steps.push(step(SetupStepId::Payments, SetupState::Unchecked));
        }
        steps.push(SetupStep {
            id: SetupStepId::Staff,
            state: state(facts.staff > 0),
            optional: true,
        });
        Self::of(steps)
    }

    /// The steps, counted: `done` of `of`, the optional and the unchecked left out.
    pub fn of(steps: Vec<SetupStep>) -> Self {
        let counted = steps
            .iter()
            .filter(|step| !step.optional && step.state != SetupState::Unchecked);
        let of = counted.clone().count();
        let done = counted
            .filter(|step| step.state == SetupState::Ready)
            .count();
        Self {
            steps,
            done: u32::try_from(done).unwrap_or(u32::MAX),
            of: u32::try_from(of).unwrap_or(u32::MAX),
        }
    }
}
