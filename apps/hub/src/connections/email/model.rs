//! `email_send`'s input and answer.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The most recipients one email takes: Resend's own bound
/// (https://resend.com/docs/api-reference/emails/send-email, `to`: "Max 50").
pub const MAX_RECIPIENTS: usize = 50;

/// One email through a Resend connection (`email_send`, connections gateway X4).
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EmailSendIn {
    /// The sender, on a domain verified in Resend.
    pub from: String,
    /// Recipients, 1 to 50.
    pub to: Vec<String>,
    /// One line.
    pub subject: String,
    /// Plain-text body; give it, html or both.
    #[serde(default)]
    pub text: String,
    /// HTML body.
    #[serde(default)]
    pub html: String,
    /// A Resend connection (default: the only one).
    #[serde(default)]
    pub connection: String,
}

/// An email Resend took.
#[derive(Debug, Serialize, JsonSchema)]
pub struct EmailSent {
    /// The Resend connection it went through.
    pub connection: String,
    /// Resend's id for the email.
    pub id: String,
}
