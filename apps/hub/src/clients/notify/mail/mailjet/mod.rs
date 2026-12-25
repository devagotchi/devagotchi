//! Mailjet's Send API v3.1, with HTTP Basic (the API key and the secret key) as the catalog
//! entry says. Read from Mailjet's own pages on 2026-12-23
//! (https://dev.mailjet.com/docs/email-api/send-api-v31/send-basic-email.md,
//! https://dev.mailjet.com/docs/email-api/send-api-v31/send-api-errors.md,
//! https://dev.mailjet.com/docs/email-api/email-api-overview/rate-limits.md):
//!
//! - `POST /v3.1/send` takes `Messages [{From {Email, Name}, To [{Email}], ReplyTo {Email},
//!   Subject, TextPart, HTMLPart}]`, and answers 200 with each message's `Status` (`success`) and
//!   its recipients' `MessageID` and `MessageUUID`; a batch is not all or nothing, so each
//!   message's `Status` is read;
//! - a refusal is a message's `Errors [{ErrorCode, StatusCode, ErrorMessage}]`, or one such object
//!   for the whole call: 401 `mj-0015` (the key pair), `mj-0001` (a suspended key); 403
//!   `send-0008` (the From is not authorized), `send-0007` (a sender not validated), `send-0006`;
//!   400 `mj-0013` (an address that is not one); 429 (no figure or `Retry-After` published); 500.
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
//! None: the keys are the caller's.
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
pub const ID: &str = "mailjet";

const NEXT: &str = "Copy the API key and its secret key from Account Settings › API Keys at app.mailjet.com, and connect them again.";
const SENDER: &str =
    "Send as a sender address or domain validated at app.mailjet.com/account/sender.";

struct Mailjet {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Mailjet { api })
}

/// The request Mailjet's `POST /v3.1/send` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let mut from = json!({ "Email": message.from.address });
    if let Some(name) = &message.from.name {
        from["Name"] = json!(name);
    }
    let mut one = json!({
        "From": from,
        "To": message.to.iter().map(|to| json!({ "Email": to })).collect::<Vec<_>>(),
        "Subject": message.subject,
        "TextPart": message.text,
    });
    if let Some(html) = &message.html {
        one["HTMLPart"] = json!(html);
    }
    if let Some(reply) = &message.reply_to {
        one["ReplyTo"] = json!({ "Email": reply });
    }
    json!({ "Messages": [one] })
}

impl Adapter for Mailjet {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(Method::POST, "/v3.1/send", &[], Body::Json(body(message)))
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            let first = &json["Messages"][0];
            if answer.status.is_success() && first["Status"] == "success" {
                let to = &first["To"][0];
                let id = to["MessageID"]
                    .as_i64()
                    .map(|id| id.to_string())
                    .or_else(|| to["MessageUUID"].as_str().map(str::to_string));
                return Ok(Sent { id });
            }
            // A message's own errors, else the call's.
            let error = first["Errors"]
                .get(0)
                .cloned()
                .unwrap_or_else(|| json.clone());
            let code = error["ErrorCode"].as_str().unwrap_or_default();
            let words = error["ErrorMessage"].as_str().unwrap_or_default();
            let failure = match code {
                "mj-0015" | "mj-0001" => Failure::AuthRefused,
                "send-0006" | "send-0007" | "send-0008" => Failure::SenderRefused,
                "mj-0013" => Failure::MailboxRefused,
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
        format!("{}'s Send API", self.api.name())
    }
}
