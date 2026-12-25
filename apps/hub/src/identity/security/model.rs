//! The Security page's wire types, and what kind of device a user agent names. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The page's address, where every refusal sends the person back.
pub const SECURITY_PATH: &str = "/security";

/// `GET /api/v1/identity/security`: where the person is signed in, and their password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SecurityAnswer {
    /// This browser first, then the most recently used.
    pub sessions: Vec<BrowserSession>,
    pub password: PasswordState,
    /// What the change just made did, in words ("Signed out of 2 other sessions").
    pub notice: Option<String>,
}

/// One place the person is signed in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BrowserSession {
    /// Names it to end it; admits nothing.
    pub id: String,
    /// "Chrome on Windows"; "A browser" when it did not say.
    pub device: String,
    /// `computer`, `phone` or `unknown`: the picture beside it.
    pub kind: String,
    /// The address it signed in from, when it was kept.
    pub address: Option<String>,
    /// When it signed in and when it was last used, in Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub signed_in_at: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub last_active: u64,
    /// The browser reading the page.
    pub current: bool,
}

/// The person's password, as the page offers to change it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PasswordState {
    /// Whether the account has one.
    pub set: bool,
    /// The email it signs in with, when it has one.
    pub email: Option<String>,
    /// Whether changing it asks for the current one: it does unless this browser signed in
    /// within the last 10 minutes.
    pub needs_current: bool,
    /// The fewest characters a new one may have.
    pub min_length: u32,
}

/// `POST /api/v1/identity/sessions/end`: end the session `id` names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct SessionEnd {
    pub id: String,
}

/// `POST /api/v1/identity/password`: the person's new password, with the email it signs in by
/// and, when the page asks for it, the current one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct PasswordChange {
    pub email: String,
    pub password: String,
    pub current: Option<String>,
}

/// The browser and system a `User-Agent` names, and the kind of device: what the page says
/// instead of the raw string. `product` is the site's product name, which its own app names in
/// its `User-Agent`. Order matters: Edge and Opera say "Chrome" too, and Chrome says "Safari".
pub fn device_of(user_agent: Option<&str>, product: &str) -> (String, &'static str) {
    let Some(agent) = user_agent.map(str::trim).filter(|agent| !agent.is_empty()) else {
        return ("A browser".to_string(), "unknown");
    };
    let has = |part: &str| agent.contains(part);
    let app = format!("The {product} app");
    let browser = if has("Edg/") {
        "Edge"
    } else if has("OPR/") {
        "Opera"
    } else if has("Firefox/") {
        "Firefox"
    } else if has("Chrome/") || has("CriOS/") {
        "Chrome"
    } else if has("Safari/") && has("Version/") {
        "Safari"
    } else if !product.is_empty() && has(product) {
        app.as_str()
    } else {
        "A browser"
    };
    let (system, kind) = if has("iPhone") {
        ("iPhone", "phone")
    } else if has("iPad") {
        ("iPad", "phone")
    } else if has("Android") {
        ("Android", if has("Mobile") { "phone" } else { "computer" })
    } else if has("Windows") {
        ("Windows", "computer")
    } else if has("CrOS") {
        ("ChromeOS", "computer")
    } else if has("Macintosh") || has("Mac OS X") {
        ("macOS", "computer")
    } else if has("Linux") {
        ("Linux", "computer")
    } else {
        ("", "unknown")
    };
    let device = if system.is_empty() {
        browser.to_string()
    } else {
        format!("{browser} on {system}")
    };
    (device, kind)
}
