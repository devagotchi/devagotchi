//! Twilio SendGrid's v3 Mail Send, with the key as a bearer token as the catalog entry says. Read
//! from SendGrid's own pages on 2026-12-23
//! (https://www.twilio.com/docs/sendgrid/api-reference/mail-send/mail-send,
//! https://www.twilio.com/docs/sendgrid/api-reference/mail-send/errors,
//! https://www.twilio.com/docs/sendgrid/api-reference/how-to-use-the-sendgrid-v3-api/responses,
//! https://www.twilio.com/docs/api/errors/60222):
//!
//! - `POST /v3/mail/send` takes `personalizations[].to[].email`, `from {email, name}`,
//!   `reply_to {email}`, `subject` and `content[]` (`text/plain` first, then `text/html`), and
//!   answers 202 with no body, the message's id in its `X-Message-ID` header;
//! - a refusal is `{errors: [{message, field}]}`: 401 "authorization required" (a key that is not
//!   one, revoked, or out of credits); 403 "access forbidden" (no Mail Send permission) or "The
//!   from address does not match a verified Sender Identity"; 400 for a field (`to`, `from`);
//!   429 "too many requests"; 500.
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
pub const ID: &str = "sendgrid";

const NEXT: &str = "Make a key with Custom Access and Mail Send at app.sendgrid.com/settings/api_keys, and connect it again.";
const IDENTITY: &str =
    "Send as an address of a domain authenticated in SendGrid (Settings › Sender Authentication).";

struct SendGrid {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(SendGrid { api })
}

/// The request SendGrid's `POST /v3/mail/send` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let mut from = json!({ "email": message.from.address });
    if let Some(name) = &message.from.name {
        from["name"] = json!(name);
    }
    let mut content = vec![json!({ "type": "text/plain", "value": message.text })];
    if let Some(html) = &message.html {
        content.push(json!({ "type": "text/html", "value": html }));
    }
    let mut body = json!({
        "personalizations": [{ "to": message.to.iter().map(|to| json!({ "email": to })).collect::<Vec<_>>() }],
        "from": from,
        "subject": message.subject,
        "content": content,
    });
    if let Some(reply) = &message.reply_to {
        body["reply_to"] = json!({ "email": reply });
    }
    body
}

impl Adapter for SendGrid {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(
                    Method::POST,
                    "/v3/mail/send",
                    &[],
                    Body::Json(body(message)),
                )
                .await
                .map_err(unreachable)?;
            if answer.status.is_success() {
                return Ok(Sent {
                    id: answer.header("x-message-id").map(str::to_string),
                });
            }
            let json = answer.json();
            let errors = json["errors"].as_array().cloned().unwrap_or_default();
            let said: Vec<String> = errors
                .iter()
                .map(|error| match error["field"].as_str() {
                    Some(field) => {
                        format!("{field}: {}", error["message"].as_str().unwrap_or_default())
                    }
                    None => error["message"].as_str().unwrap_or_default().to_string(),
                })
                .collect();
            let said = said.join("; ");
            let lower = said.to_ascii_lowercase();
            let failure = if lower.contains("sender identity") || lower.contains("from") {
                Failure::SenderRefused
            } else if answer.status.as_u16() == 400 && lower.contains("to") {
                Failure::MailboxRefused
            } else {
                failure_of(&answer)
            };
            Err(not_sent(
                &self.api,
                &answer,
                failure,
                &said,
                next_for(failure, NEXT, IDENTITY),
            ))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s Mail Send API", self.api.name())
    }
}
