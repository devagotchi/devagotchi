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
}
