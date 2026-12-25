//! Postmark's Email API, with the server's API token carried as the catalog entry says
//! (`X-Postmark-Server-Token`). Read from Postmark's own pages on 2026-12-23
//! (https://postmarkapp.com/developer/api/email-api, https://postmarkapp.com/developer/api/overview):
//!
//! - `POST /email` takes `From` (a confirmed sender signature, `Name <address>`), `To`, `Subject`,
//!   `TextBody`, `HtmlBody`, `ReplyTo` and `MessageStream` (`outbound`, the default transactional
//!   stream), and answers 200 `{ErrorCode: 0, MessageID}`;
//! - a refusal is `{ErrorCode, Message}`: 401 code 10 (no valid server token); 422 code 300
//!   (an invalid From, or one that is not a confirmed sender signature; an invalid recipient),
//!   406 (an inactive recipient), 412 and 413 (an account that waits for approval may send only
//!   to its own domain, or not at all); 429 (too many requests); 500 code 101, 503 code 100.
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
//! None: the token is the caller's.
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
pub const ID: &str = "postmark";

const NEXT: &str = "Copy the server's API token from its API Tokens tab at account.postmarkapp.com, and connect it again.";
const SIGNATURE: &str =
    "Send as an address of a sender signature or domain confirmed in Postmark (Sender Signatures).";
const APPROVAL: &str = "Postmark's account waits for approval: until then it sends only to its own domains; the account owner asks for approval in Postmark.";

struct Postmark {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Postmark { api })
}

/// The request Postmark's `POST /email` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let mut body = json!({
        "From": message.from.header(),
        "To": message.to.join(","),
        "Subject": message.subject,
        "TextBody": message.text,
        "MessageStream": "outbound",
    });
    if let Some(html) = &message.html {
        body["HtmlBody"] = json!(html);
    }
    if let Some(reply) = &message.reply_to {
        body["ReplyTo"] = json!(reply);
    }
    body
}

impl Adapter for Postmark {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(Method::POST, "/email", &[], Body::Json(body(message)))
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            let code = json["ErrorCode"].as_i64();
            if answer.status.is_success() && code == Some(0) {
                return Ok(Sent {
                    id: json["MessageID"].as_str().map(str::to_string),
                });
            }
            let words = json["Message"].as_str().unwrap_or_default();
            let said = match code {
                Some(code) => format!("ErrorCode {code} {words}"),
                None => words.to_string(),
            };
            let lower = words.to_ascii_lowercase();
            let failure = match code {
                Some(10) => Failure::AuthRefused,
                Some(300) if lower.contains("from") || lower.contains("signature") => {
                    Failure::SenderRefused
                }
                Some(300) | Some(406) => Failure::MailboxRefused,
                Some(412) | Some(413) => Failure::Rejected,
                _ => failure_of(&answer),
            };
            let next = match code {
                Some(412) | Some(413) => APPROVAL,
                _ => next_for(failure, NEXT, SIGNATURE),
            };
            Err(not_sent(&self.api, &answer, failure, &said, next))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s Email API", self.api.name())
    }
}
