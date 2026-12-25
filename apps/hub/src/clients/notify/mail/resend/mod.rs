//! Resend's API, with the key as a bearer token as the catalog entry says. Read from Resend's own
//! pages on 2026-12-23 (https://resend.com/docs/api-reference/emails/send-email,
//! https://resend.com/docs/api-reference/errors, https://resend.com/docs/api-reference/rate-limit,
//! and its OpenAPI file, https://raw.githubusercontent.com/resend/resend-openapi/main/resend.yaml):
//!
//! - `POST /emails` takes `from` (`Name <address>`, on a verified domain), `to` (up to 50),
//!   `subject`, `text`, `html` and `reply_to`, and answers 200 `{id}`; a request needs a
//!   `User-Agent` (the hub's client sends one);
//! - a refusal is `{statusCode, name, message}`: 401 `missing_api_key`, 401 or 400
//!   `validation_error` "API key is invalid", 403 `restricted_api_key` (inactive) and
//!   `suspended_api_key`; 403 `validation_error` when the domain is not verified, or a test
//!   account sends to another address; 400 and 422 `validation_error`, `invalid_parameter` and
//!   `missing_required_field` for a field (the message names it); 429 `rate_limit_exceeded`,
//!   `daily_quota_exceeded`, `monthly_quota_exceeded`, with `retry-after`; 500
//!   `application_error`, 503.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`open`], for `super::service`'s adapters, and the connections' `email_send` through it.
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
pub const ID: &str = "resend";

const NEXT: &str = "Make a key with Sending access at resend.com/api-keys, and connect it again.";
const DOMAIN: &str = "Send as an address on a domain verified at resend.com/domains.";

struct Resend {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Resend { api })
}

/// The request Resend's `POST /emails` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let mut body = json!({
        "from": message.from.header(),
        "to": message.to,
        "subject": message.subject,
    });
    // Resend makes the text from the HTML when none is given.
    if !message.text.trim().is_empty() || message.html.is_none() {
        body["text"] = json!(message.text);
    }
    if let Some(html) = &message.html {
        body["html"] = json!(html);
    }
    if let Some(reply) = &message.reply_to {
        body["reply_to"] = json!(reply);
    }
    body
}

impl Adapter for Resend {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(Method::POST, "/emails", &[], Body::Json(body(message)))
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            if answer.status.is_success()
                && let Some(id) = json["id"].as_str()
            {
                return Ok(Sent {
                    id: Some(id.to_string()),
                });
            }
            let name = json["name"].as_str().unwrap_or_default();
            let words = json["message"].as_str().unwrap_or_default();
            let lower = words.to_ascii_lowercase();
            let status = answer.status.as_u16();
            let failure = match name {
                "missing_api_key" | "restricted_api_key" | "suspended_api_key"
                | "invalid_api_key" | "invalid_permission" => Failure::AuthRefused,
                _ if lower.contains("api key") => Failure::AuthRefused,
                _ if lower.contains("domain") && lower.contains("not verified") => {
                    Failure::SenderRefused
                }
                _ if lower.contains("testing emails") || lower.contains("`from`") => {
                    Failure::SenderRefused
                }
                _ if (400..500).contains(&status) && lower.contains("`to`") => {
                    Failure::MailboxRefused
                }
                "rate_limit_exceeded" | "daily_quota_exceeded" | "monthly_quota_exceeded" => {
                    Failure::RateLimited
                }
                _ if (400..=422).contains(&status) && status != 401 && status != 403 => {
                    Failure::Rejected
                }
                _ => failure_of(&answer),
            };
            let said = format!("{name} {words}");
            Err(not_sent(
                &self.api,
                &answer,
                failure,
                &said,
                next_for(failure, NEXT, DOMAIN),
            ))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s API", self.api.name())
    }
}
