//! Brevo's API v3 for transactional email, with the key in the `api-key` header as the catalog
//! entry says. Read from Brevo's own pages on 2026-12-23
//! (https://developers.brevo.com/reference/sendtransacemail,
//! https://developers.brevo.com/docs/how-it-works, https://developers.brevo.com/docs/limit-headers):
//!
//! - `POST /smtp/email` (under the base's `/v3`) takes `sender {email, name}`, `to [{email}]`,
//!   `subject`, `textContent`, `htmlContent` and `replyTo {email}`, and answers 201 `{messageId}`
//!   (202 when it is scheduled);
//! - a refusal is `{code, message}`: 401 `unauthorized` (a key that is not one), 403
//!   `permission_denied`, 402 `not_enough_credits` (an account to activate or top up), 400
//!   `invalid_parameter` (a field, `Invalid email address`), 429; what an unverified sender
//!   answers, and its 5xx, are not stated.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`open`], for `super::service`'s adapters.
//!
//! # Settings
//!
//! None: the key is the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{Adapter, Failure, Outgoing, Pending, Sent};
use super::service::{failure_of, next_for, not_sent, unreachable};
use crate::ops::providers::vendor::{Body, Vendor};

/// Its id in the email catalog.
pub const ID: &str = "brevo";

const NEXT: &str = "Make an API key at app.brevo.com (Settings › SMTP & API › API keys), allow this server's address under Security › Authorized IPs if blocking is on, and connect it again.";
const SENDER: &str =
    "Send as a sender or domain added and verified in Brevo (Senders, Domains & Dedicated IPs).";

struct Brevo {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Brevo { api })
}

/// The request Brevo's `POST /v3/smtp/email` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let mut sender = json!({ "email": message.from.address });
    if let Some(name) = &message.from.name {
        sender["name"] = json!(name);
    }
    let mut body = json!({
        "sender": sender,
        "to": message.to.iter().map(|to| json!({ "email": to })).collect::<Vec<_>>(),
        "subject": message.subject,
        "textContent": message.text,
    });
    if let Some(html) = &message.html {
        body["htmlContent"] = json!(html);
    }
    if let Some(reply) = &message.reply_to {
        body["replyTo"] = json!({ "email": reply });
    }
    body
}

impl Adapter for Brevo {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(Method::POST, "/smtp/email", &[], Body::Json(body(message)))
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            if answer.status.is_success() {
                return Ok(Sent {
                    id: json["messageId"].as_str().map(str::to_string),
                });
            }
            let code = json["code"].as_str().unwrap_or_default();
            let words = json["message"].as_str().unwrap_or_default();
            let lower = words.to_ascii_lowercase();
            let failure = match code {
                "unauthorized" | "permission_denied" => Failure::AuthRefused,
                _ if lower.contains("sender") => Failure::SenderRefused,
                "invalid_parameter" if lower.contains("email") => Failure::MailboxRefused,
                "not_enough_credits" | "account_under_validation" => Failure::Rejected,
                _ => failure_of(&answer),
            };
            Err(not_sent(
                &self.api,
                &answer,
                failure,
                &format!("{code} {words}"),
                next_for(failure, NEXT, SENDER),
            ))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s API", self.api.name())
    }
}
