//! Feedback's wire types for the UI (`.ai/engine/patterns/api.md`): what the feedback page
//! (`apps/web/src/routes/(space)/feedback/`) and the MCP tool `give_feedback` answer. Nothing a person
//! wrote is in them: the person writes on the page, and their browser takes it to the address.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The page where a person writes feedback, and where signing in returns to.
pub const PAGE_PATH: &str = "/feedback";

/// How the page opens the address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum FeedbackKind {
    /// A new GitHub issue (`…/issues/new`): the title and the text go in its address.
    Github,
    /// `mailto:`: the title and the text go in a new email.
    Email,
    /// Any other `https://` form: the page opens it, and the person pastes the text.
    Web,
}

/// What the feedback page shows and the tool answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FeedbackDraft {
    /// Where feedback goes, as this hub's owner set it on `/admin`, else this site's issues.
    /// `null` when neither names one.
    pub address: Option<String>,
    pub kind: FeedbackKind,
    /// A title to start from.
    pub title: String,
    /// What helps whoever reads it, as text the person reads and edits before sending: this
    /// hub's build and system, the person's own machines by platform, and their own calls for
    /// the last 7 days by tool and how many failed. Never a command, path, file or name.
    pub summary: String,
    /// This hub's page where the person writes and sends it: what an AI hands over.
    pub link: String,
}

/// Whether `address` may be where feedback goes: an `https://` address, or `mailto:` one
/// address. The words say why not, for `/admin`.
pub fn check_address(address: &str) -> Result<(), String> {
    if let Some(mail) = address.strip_prefix("mailto:") {
        let (user, domain) = mail.split_once('@').unwrap_or(("", ""));
        let plain = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
        };
        return if plain(user) && plain(domain) && domain.contains('.') {
            Ok(())
        } else {
            Err("mailto: one address, such as mailto:you@example.com".into())
        };
    }
    let https = address
        .parse::<http::Uri>()
        .is_ok_and(|uri| uri.scheme_str() == Some("https") && uri.host().is_some());
    if https && !address.contains(char::is_whitespace) {
        Ok(())
    } else {
        Err("an https:// address, or mailto: an address".into())
    }
}

/// How the page opens `address`.
pub fn kind_of(address: &str) -> FeedbackKind {
    if address.starts_with("mailto:") {
        FeedbackKind::Email
    } else if address.starts_with("https://github.com/") && address.ends_with("/issues/new") {
        FeedbackKind::Github
    } else {
        FeedbackKind::Web
    }
}
